// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/type-canonicalization-fuzztest.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__optional::optional::{__Cr___optional_destruct_base_48189, __Cr_optional_15d95};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_da4d, __tree_iterator_1ae8};
use crate::lib::__utility::pair::{make_pair_string_ref_T_525, pair_const_string_CanonicalTypeIndex, pair_edce};
use crate::lib::__vector::vector::{
    vector_BigO, vector_FieldType, vector_JsType, vector_Module, vector_RecursionGroup, vector_SubType,
    vector_TypeDefinition, vector_ValType, vector_const_SubType_ptr,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, __map_iterator, map_string_CanonicalTypeIndex};
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_2a82;
use crate::lib::variant::{
    __Cr_get_T_1393_53ea5, __Cr_holds_alternative_T_1345_975eb, variant_FunctionType_a37b, variant_GenericKind_u32,
};
use crate::opaque::{SharedFlagTag, __value_type_string_CanonicalTypeIndex};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_d7631, base_kInlineSize_ff5f3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::signature::SignatureBuilder_FunctionSig_ValueType;
use crate::src::common::globals::{kMaxInt, kMaxUInt32_};
use crate::src::utils::ostreams::{PrintIteratorRange, internal_PrintCollection_T_186_4a817};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::function_body_decoder::CheckHardwareSupportsSimd;
use crate::src::wasm::module_decoder::DecodeWasmModule;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, GenericKind, HeapType, ModuleTypeIndex, Nullability, RefTypeKind, TypeIndex, ValueType,
    ValueTypeBase, generic_kind, kAnySubtype, kNoSuperType, kNonNullable, kNullable, kWasmF32, kWasmF64, kWasmI16,
    kWasmI32, kWasmI64, kWasmI8, kWasmS128, ref_type_kind,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::kV8MaxRttSubtypingDepth;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_result::{Result_, WasmError};
use crate::src::wasm::wasm_subtyping::IsHeapSubtypeOf;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::unittests::copies::lib::__ostream::basic_ostream::op_shl_ostringstream_RecursionGroup_0;
use crate::test_::unittests::copies::lib::variant::{
    __Cr_visit_Lambda_ValType_ref_void_Lambda_ref_ValType_ref_1599_17a4f,
    __Cr_visit_Lambda_ValType_ref_void_Lambda_ref_ValType_ref_1599_3742f,
    __Cr_visit_Lambda_ValType_ref_void_Lambda_ref_ValType_ref_1599_937d0, get_ArrayType_6b9b, get_FunctionType_8008,
    get_GenericKind_GenericKind_u32, get_NumType_NumType_RefType, get_StructType_0d4b, get_if_RefType_NumType_RefType,
    get_if_RefType_NumType_RefType_1445, get_if_u32_GenericKind_u32, get_if_u32_GenericKind_u32_1445,
    variant_NumType_RefType, visit_Lambda_19bc, visit_Lambda_44d1, visit_Lambda_5b4b, visit_Lambda_7b50,
    visit_Lambda_8fd1, visit_Lambda_cd1f,
};
use crate::test_::unittests::copies::src::utils::ostreams::{
    op_shl___wrap_iter_const_FieldType_ptr, op_shl___wrap_iter_const_SubType_ptr, op_shl___wrap_iter_const_ValType_ptr,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_GenericKind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGE_u32_usize;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_bool, ConstructorOf_RefType_d3ff, ConstructorOf_SubType_ccc0, ConstructorOf_ValType_789e,
    ConstructorOf_ValType_d1cd, ElementOf_GenericKind_12, ElementOf_Nullability, ElementOf_ValueType, InRange_u32,
    Just_SharedFlag, Just_bool, Just_u32, OneOf_aaa3, OneOf_aafc, OneOf_e146, StructOf_ArrayType_33e4,
    StructOf_FieldType_6cef, StructOf_FunctionType_cc7a, StructOf_Module_456c,
    StructOf_NumType_ElementOfImpl_ValueType, StructOf_RecursionGroup_5901, StructOf_StructType_adc6, VariantOf_2066,
    VariantOf_35d3, VariantOf_91ad, VectorOf_6f17, VectorOf_7f80, VectorOf_Domain_Module, VectorOf_ab0d, VectorOf_b376,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_TestWithPlatform_a22b, GoogleTestFixtureAdapter_TestWithPlatform_a22b_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FieldType_1_661c, AggregateOfImpl_FunctionType_1_8b68,
    AggregateOfImpl_Module_1_7774, AggregateOfImpl_NumType_1_7ad2, AggregateOfImpl_RecursionGroup_1_5817,
    AggregateOfImpl_StructType_1_323a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl_bool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase_3ae1, SequenceContainerOfImpl_6df2, SequenceContainerOfImpl_vector_FieldType_ad7d,
    SequenceContainerOfImpl_vector_Module_Domain_Module, SequenceContainerOfImpl_vector_SubType_db79,
    SequenceContainerOfImpl_vector_ValType_dc8a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase_e3a6;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImpl_SharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_3383, MapImpl_Lambda_4042, MapImpl_Lambda_5faa, MapImpl_Lambda_e38c,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_8399, OneOfImpl_a0e3, OneOfImpl_bebd,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_8c94, VariantOfImpl_fd79,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    GetRegistrationWithFixture, Registration_53ff, Registration_a3a5, internal_DefaultRegistrationBase_47789,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::src::gtest::GetBoolAssertionFailureMessage;
use rt::offset_of;

// Introduce a separate representation for recursion groups to be used by this
// fuzz test.

pub static kAllGenericKinds: rt::Const<__Cr_array_b7f31<u32, 12>> = rt::Const::new(__Cr_array_b7f31::<u32, 12> {
    __elems_: [
        generic_kind::kFunc,
        generic_kind::kNoFunc,
        generic_kind::kAny,
        generic_kind::kEq,
        generic_kind::kI31,
        generic_kind::kStruct,
        generic_kind::kArray,
        generic_kind::kNone,
        generic_kind::kExtern,
        generic_kind::kNoExtern,
        generic_kind::kExn,
        generic_kind::kNoExn,
    ],
});

/// Provide operator<<(std::ostream&, T> for types with T.Print(std::ostream*).
pub unsafe fn op_shl_ArrayType(os: *mut ostream, t: *const ArrayType) -> *mut ostream {
    ArrayType::Print(t, os);
    os
}

pub unsafe fn op_shl_FieldType(os: *mut ostream, t: *const FieldType) -> *mut ostream {
    FieldType::Print(t, os);
    os
}

pub unsafe fn op_shl_FunctionType(os: *mut ostream, t: *const FunctionType) -> *mut ostream {
    FunctionType::Print(t, os);
    os
}

pub unsafe fn op_shl_NumType(os: *mut ostream, t: *const NumType) -> *mut ostream {
    NumType::Print(t, os);
    os
}

pub unsafe fn op_shl_RecursionGroup(os: *mut ostream, t: *const RecursionGroup) -> *mut ostream {
    RecursionGroup::Print(t, os);
    os
}

pub unsafe fn op_shl_RefType(os: *mut ostream, t: *const RefType) -> *mut ostream {
    RefType::Print(t, os);
    os
}

pub unsafe fn op_shl_StructType(os: *mut ostream, t: *const StructType) -> *mut ostream {
    StructType::Print(t, os);
    os
}

pub unsafe fn op_shl_SubType(os: *mut ostream, t: *const SubType) -> *mut ostream {
    SubType::Print(t, os);
    os
}

pub unsafe fn op_shl_ValType(os: *mut ostream, t: *const ValType) -> *mut ostream {
    ValType::Print(t, os);
    os
}

/// Variance for type adaptation when deriving a subtype from a supertype.
pub type Variance = i32;
pub mod variance {
    pub const kInvariant: i32 = 0;
    pub const kCovariant: i32 = 1;
    pub const kContravariant: i32 = 2;
}

/// `reftype` in the spec (`ref null? heaptype`, where `heaptype` is either
/// `absheaptype` or `typeidx`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefType {
    /// For indexed heap types (`uint32_t`), the fuzzer domain initially chooses an
    /// unconstrained index. `FixupRefType` will restrict this index to be within
    /// [0, current_rec_group_end) and will potentially set `index_in_recgroup`.
    /// `CanonicalizeIndexes` will replace the index by a canonical index if it
    /// references a type from an earlier recgroup (i.e. if `index_in_recgroup` is
    /// not set).
    pub heap_type: variant_GenericKind_u32,
    pub shared: StrongAlias<SharedFlagTag, bool>,
    pub nullable: Nullability,
    /// `ref_type_kind` and `index_in_recgroup` will be set by `FixupRefType` for
    /// indexed heap types.
    pub ref_type_kind: RefTypeKind,
    pub index_in_recgroup: __Cr_optional_15d95<u32>,
}

impl RefType {
    /// Construction only passes the first three fields.
    #[inline]
    pub unsafe fn new(
        heap_type: variant_GenericKind_u32,
        shared: StrongAlias<SharedFlagTag, bool>,
        nullable: Nullability,
    ) -> Self {
        Self {
            heap_type,
            shared,
            nullable,
            ref_type_kind: ref_type_kind::kOther,
            index_in_recgroup: __Cr_optional_15d95::<u32>::__Cr_new_dfa05(),
        }
    }

    #[inline]
    pub unsafe fn FixupRefType(this: *mut Self, available_ref_types: *const vector_JsType, recgroup_start: u32) {
        let index = get_if_u32_GenericKind_u32(&raw mut (*this).heap_type);
        if index.is_null() {
            // Abstract heap types never have a `RefTypeKind` or recgroup offset.
            return;
        }
        // Restrict the index to anything until the end of the current rec group.
        *index = rt::rem(*index, checked_cast_u32_CheckOnFailure_usize(vector_JsType::size(available_ref_types)));
        // Populate the ref type kind, which is encoded in the `ValueType` returned
        // by `value_type()`.
        (*this).ref_type_kind = *vector_JsType::op_index_const(available_ref_types, *index as usize);
        if *index >= recgroup_start {
            (*this).index_in_recgroup =
                __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*index).wrapping_sub(recgroup_start));
        } else {
            // `this` may have been copied from a supertype in an earlier recgroup;
            // clear any inherited intra-recgroup offset.
            __Cr___optional_destruct_base_48189::<u32>::reset(
                &raw mut (*this).index_in_recgroup.base.base.base.base.base.base,
            );
        }
    }

    #[inline]
    pub unsafe fn CanonicalizeIndexes(this: *mut Self, canonical_indexes: *const vector_BigO) {
        if (*this).index_in_recgroup.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return;
        }
        let index = get_if_u32_GenericKind_u32(&raw mut (*this).heap_type);
        if !index.is_null() {
            // Update the index to the canonical index from a previous recgroup.
            *index = *vector_BigO::op_index_const(canonical_indexes, *index as usize);
        }
    }

    #[inline]
    pub unsafe fn value_type(this: *const Self) -> ValueType {
        let index = get_if_u32_GenericKind_u32_1445(&raw const (*this).heap_type);
        if !index.is_null() {
            return ValueType::RefMaybeNull_ModuleTypeIndex(
                ModuleTypeIndex { base: TypeIndex { index: *index } },
                (*this).nullable,
                (*this).shared,
                (*this).ref_type_kind,
            );
        }
        ValueType::Generic(
            *get_GenericKind_GenericKind_u32(&raw const (*this).heap_type),
            (*this).nullable,
            (*this).shared,
        )
    }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        if (*this).nullable {
            op_shl_char_traits_i8_i8_ptr(os, c"null ".as_ptr());
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*this).shared) {
            op_shl_char_traits_i8_i8_ptr(os, c"shared ".as_ptr());
        }
        if (*this).index_in_recgroup.base.base.base.base.base.__Cr_has_value_const_bef97() {
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr(os, c"recref ".as_ptr()),
                *__Cr_optional_15d95::<u32>::__Cr_value_const_f94f7(&raw const (*this).index_in_recgroup),
            );
        } else {
            let index = get_if_u32_GenericKind_u32_1445(&raw const (*this).heap_type);
            if !index.is_null() {
                ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"ref ".as_ptr()), *index);
            } else {
                {
                    let mut t_2 = rt::room!(ValueType);
                    rt::temp!(t_1, basic_string<i8>);
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c"ref ".as_ptr()), {
                        ValueTypeBase::generic_heaptype_name(t_1.p(), {
                            t_2 = Self::value_type(this);
                            &raw const t_2.base
                        });
                        t_1.live()
                    });
                }
            }
        }
    }
}

/// `numtype` or `vectype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumType {
    pub type_: ValueType,
}

impl NumType {
    #[inline]
    pub unsafe fn Fixup(this: *mut Self) {
        // Fall back to `i32` if the host CPU does not support SIMD, as the module
        // decoder rejects `v128` without hardware SIMD support.
        if kWasmS128.op_eq((*this).type_) && !CheckHardwareSupportsSimd() {
            (*this).type_ = kWasmI32.to_ValueType();
        }
    }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        {
            rt::temp!(t_1, basic_string<i8>);
            ValueTypeBase::name(t_1.p(), &raw const (*this).type_.base);
            op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn value_type(self) -> ValueType { self.type_ }
}

/// `valtype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValType {
    pub base: variant_NumType_RefType,
}

impl ValType {
    #[inline]
    pub unsafe fn new(v: variant_NumType_RefType) -> Self { Self { base: v } }

    #[inline]
    pub unsafe fn FixupRefType(this: *mut Self, available_ref_types: *const vector_JsType, recgroup_start: u32) {
        let ref_type = get_if_RefType_NumType_RefType(this as *mut variant_NumType_RefType);
        if !ref_type.is_null() {
            RefType::FixupRefType(ref_type, available_ref_types, recgroup_start);
        } else {
            NumType::Fixup(get_NumType_NumType_RefType(this as *mut variant_NumType_RefType));
        }
    }

    #[inline]
    pub unsafe fn AdaptToSupertype(
        this: *mut Self,
        super_val: *const Self,
        variance: Variance,
        available_ref_types: *const vector_JsType,
        previous_types: *const vector_const_SubType_ptr,
    ) {
        let super_ref = get_if_RefType_NumType_RefType_1445(super_val as *const variant_NumType_RefType);
        let sub_ref = get_if_RefType_NumType_RefType(this as *mut variant_NumType_RefType);
        if !super_ref.is_null() && !sub_ref.is_null() && variance != variance::kInvariant {
            RefType::AdaptToSupertype(sub_ref, super_ref, variance, available_ref_types, previous_types);
            return;
        }
        // Numeric types and invariant positions must match the supertype's value
        // type; also fall back to copying if only one of the two is a `RefType`.
        *this = *super_val;
    }

    #[inline]
    pub unsafe fn CanonicalizeIndexes(this: *mut Self, canonical_indexes: *const vector_BigO) {
        let ref_type = get_if_RefType_NumType_RefType(this as *mut variant_NumType_RefType);
        if !ref_type.is_null() {
            RefType::CanonicalizeIndexes(ref_type, canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn value_type(this: *const Self) -> ValueType {
        __Cr_visit_Lambda_ValType_ref_void_Lambda_ref_ValType_ref_1599_937d0(
            &mut ValType_value_type_Lambda { _empty: 0 },
            this,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValType_value_type_Lambda {
    pub _empty: u8,
}

impl ValType_value_type_Lambda {
    #[inline]
    pub unsafe fn call_const_NumType(this: *const Self, t: NumType) -> ValueType { t.value_type() }

    #[inline]
    pub unsafe fn call_const_RefType(this: *const Self, t: *const RefType) -> ValueType { RefType::value_type(t) }
}

impl ValType {
    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        __Cr_visit_Lambda_ValType_ref_void_Lambda_ref_ValType_ref_1599_3742f(&mut ValType_Print_Lambda { os }, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValType_Print_Lambda {
    pub os: *mut ostream,
}

impl ValType_Print_Lambda {
    #[inline]
    pub unsafe fn call_const_NumType(this: *const Self, t: *const NumType) { NumType::Print(t, (*this).os); }

    #[inline]
    pub unsafe fn call_const_RefType(this: *const Self, t: *const RefType) { RefType::Print(t, (*this).os); }
}

/// `fieldtype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldType {
    pub val_type: ValType,
    pub mutability: bool,
}

impl FieldType {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).val_type = (*p1).val_type;
        (*this).mutability = (*p1).mutability;
        this
    }

    #[inline]
    pub unsafe fn FixupRefType(this: *mut Self, available_ref_types: *const vector_JsType, recgroup_start: u32) {
        ValType::FixupRefType(&raw mut (*this).val_type, available_ref_types, recgroup_start);
    }

    #[inline]
    pub unsafe fn AdaptToSupertype(
        this: *mut Self,
        super_field: *const Self,
        available_ref_types: *const vector_JsType,
        previous_types: *const vector_const_SubType_ptr,
    ) {
        (*this).mutability = (*super_field).mutability;
        // Mutable fields are invariant; immutable fields are covariant.
        let variance: Variance = if (*this).mutability { variance::kInvariant } else { variance::kCovariant };
        ValType::AdaptToSupertype(
            &raw mut (*this).val_type,
            &raw const (*super_field).val_type,
            variance,
            available_ref_types,
            previous_types,
        );
    }

    #[inline]
    pub unsafe fn CanonicalizeIndexes(this: *mut Self, canonical_indexes: *const vector_BigO) {
        ValType::CanonicalizeIndexes(&raw mut (*this).val_type, canonical_indexes);
    }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, if (*this).mutability { c"mut ".as_ptr() } else { rt::EMPTY.as_ptr() });
        __Cr_visit_Lambda_ValType_ref_void_Lambda_ref_ValType_ref_1599_17a4f(
            &mut FieldType_Print_Lambda { os },
            &raw const (*this).val_type,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldType_Print_Lambda {
    pub os: *mut ostream,
}

impl FieldType_Print_Lambda {
    #[inline]
    pub unsafe fn call_const_NumType(this: *const Self, t: *const NumType) { op_shl_NumType((*this).os, t); }

    #[inline]
    pub unsafe fn call_const_RefType(this: *const Self, t: *const RefType) { op_shl_RefType((*this).os, t); }
}

/// `structtype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructType {
    pub field_types: vector_FieldType,
}

impl rt::Destroy for StructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut StructType) { StructType::dtor(this) }
}

impl StructType {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { field_types: vector_FieldType::__Cr_new_T_8c437(&raw mut (*p1).field_types) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_FieldType::__Cr_ctor_T_44dc3::<29>(&raw mut (*this).field_types, &raw const (*p1).field_types);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_FieldType::__Cr_op_assign_T_3184f(&raw mut (*this).field_types, &raw mut (*p1).field_types);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_FieldType::__Cr_dtor_6810b(&raw mut (*this).field_types); }

    #[inline]
    pub unsafe fn FixupRefTypes(this: *mut Self, available_ref_types: *const vector_JsType, recgroup_start: u32) {
        for field_type in rt::each(
            vector_FieldType::begin(&raw mut (*this).field_types).__i_,
            vector_FieldType::end(&raw mut (*this).field_types).__i_,
        ) {
            FieldType::FixupRefType(field_type, available_ref_types, recgroup_start);
        }
    }

    #[inline]
    pub unsafe fn AdaptToSupertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const vector_JsType,
        previous_types: *const vector_const_SubType_ptr,
    ) {
        // Struct subtyping allows depth subtyping on existing fields and width
        // subtyping by appending extra fields (which remain at the end of
        // `field_types` if `field_types.size() > supertype.field_types.size()`).
        let generated_fields = vector_FieldType::size(&raw const (*this).field_types)
            .min(vector_FieldType::size(&raw const (*supertype).field_types));
        for i in 0..generated_fields {
            FieldType::AdaptToSupertype(
                vector_FieldType::op_index(&raw mut (*this).field_types, i),
                vector_FieldType::op_index_const(&raw const (*supertype).field_types, i),
                available_ref_types,
                previous_types,
            );
        }
        if vector_FieldType::size(&raw const (*this).field_types)
            < vector_FieldType::size(&raw const (*supertype).field_types)
        {
            vector_FieldType::insert_3083(
                &raw mut (*this).field_types,
                __wrap_iter::<*const FieldType>::new_T_56(vector_FieldType::end(&raw mut (*this).field_types)),
                vector_FieldType::begin_const(&raw const (*supertype).field_types)
                    .__Cr_op_add_isize_const_3e81d(generated_fields as isize),
                vector_FieldType::end_const(&raw const (*supertype).field_types),
            );
        }
    }

    #[inline]
    pub unsafe fn CanonicalizeIndexes(this: *mut Self, canonical_indexes: *const vector_BigO) {
        for field_type in rt::each(
            vector_FieldType::begin(&raw mut (*this).field_types).__i_,
            vector_FieldType::end(&raw mut (*this).field_types).__i_,
        ) {
            FieldType::CanonicalizeIndexes(field_type, canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn ref_type_kind() -> RefTypeKind { ref_type_kind::kStruct }

    #[inline]
    pub unsafe fn BuildType(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        // If this fails, we need to constrain vector sizes in the fuzzer domains.
        let field_count = vector_FieldType::size(&raw const (*this).field_types) as u32;
        // Offsets are not used and never accessed, hence we can pass nullptr.
        let kNoOffsets: *mut u32 = std::ptr::null_mut::<u32>();
        let reps = Zone::internal_AllocateArray_usize_115_76b27::<ValueType>(zone, field_count as usize);
        let mutabilities = Zone::internal_AllocateArray_usize_115_61ec7::<bool>(zone, field_count as usize);
        for i in 0..field_count {
            *reps.offset(i as isize) = ValType::value_type(
                &raw const (*vector_FieldType::op_index_const(&raw const (*this).field_types, i as usize)).val_type,
            );
            *mutabilities.offset(i as isize) =
                (*vector_FieldType::op_index_const(&raw const (*this).field_types, i as usize)).mutability;
        }
        let is_descriptor = false; // TODO(403372470): Add support.
        // TODO(42204563): Add support for SharedFlag{true}.
        WasmModuleBuilder::AddStructType(
            builder,
            Zone::internal_New_T_102_41a51::<crate::src::wasm::struct_types::StructType>(
                zone,
                crate::src::wasm::struct_types::StructType::new(
                    field_count,
                    kNoOffsets,
                    reps,
                    mutabilities,
                    is_descriptor,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ),
            ),
            is_final,
            supertype,
        );
    }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl___wrap_iter_const_FieldType_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"struct(".as_ptr()),
                PrintIteratorRange::<__wrap_iter<*const FieldType>>::WithoutBrackets(
                    &mut internal_PrintCollection_T_186_4a817::<FieldType>(&raw const (*this).field_types),
                ),
            ),
            c")".as_ptr(),
        );
    }
}

/// `arraytype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayType {
    pub field_type: FieldType,
}

impl ArrayType {
    #[inline]
    pub unsafe fn ref_type_kind() -> RefTypeKind { ref_type_kind::kArray }

    #[inline]
    pub unsafe fn FixupRefTypes(this: *mut Self, available_ref_types: *const vector_JsType, recgroup_start: u32) {
        ValType::FixupRefType(&raw mut (*this).field_type.val_type, available_ref_types, recgroup_start);
    }

    #[inline]
    pub unsafe fn AdaptToSupertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const vector_JsType,
        previous_types: *const vector_const_SubType_ptr,
    ) {
        FieldType::AdaptToSupertype(
            &raw mut (*this).field_type,
            &raw const (*supertype).field_type,
            available_ref_types,
            previous_types,
        );
    }

    #[inline]
    pub unsafe fn CanonicalizeIndexes(this: *mut Self, canonical_indexes: *const vector_BigO) {
        ValType::CanonicalizeIndexes(&raw mut (*this).field_type.val_type, canonical_indexes);
    }

    #[inline]
    pub unsafe fn BuildType(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        WasmModuleBuilder::AddArrayType(
            builder,
            Zone::internal_New_T_102_41a51::<crate::src::wasm::struct_types::ArrayType>(
                zone,
                crate::src::wasm::struct_types::ArrayType::new(
                    ValType::value_type(&raw const (*this).field_type.val_type),
                    (*this).field_type.mutability,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ),
            ),
            is_final,
            supertype,
        );
    }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_FieldType(op_shl_char_traits_i8_i8_ptr(os, c"array(".as_ptr()), &raw const (*this).field_type),
            c")".as_ptr(),
        );
    }
}

/// `functype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionType {
    pub params: vector_ValType,
    pub returns: vector_ValType,
}

impl rt::Destroy for FunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionType) { FunctionType::dtor(this) }
}

impl FunctionType {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            params: vector_ValType::__Cr_new_T_8c437(&raw mut (*p1).params),
            returns: vector_ValType::__Cr_new_T_8c437(&raw mut (*p1).returns),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_ValType::__Cr_ctor_T_b7b0f(&raw mut (*this).params, &raw const (*p1).params);
        vector_ValType::__Cr_ctor_T_b7b0f(&raw mut (*this).returns, &raw const (*p1).returns);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_ValType::__Cr_op_assign_T_3184f(&raw mut (*this).params, &raw mut (*p1).params);
        vector_ValType::__Cr_op_assign_T_3184f(&raw mut (*this).returns, &raw mut (*p1).returns);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ValType::__Cr_dtor_6810b(&raw mut (*this).returns);
        vector_ValType::__Cr_dtor_6810b(&raw mut (*this).params);
    }

    #[inline]
    pub unsafe fn ref_type_kind() -> RefTypeKind { ref_type_kind::kFunction }

    #[inline]
    pub unsafe fn FixupRefTypes(this: *mut Self, available_ref_types: *const vector_JsType, recgroup_start: u32) {
        for t in rt::each(
            vector_ValType::begin(&raw mut (*this).params).__i_,
            vector_ValType::end(&raw mut (*this).params).__i_,
        ) {
            ValType::FixupRefType(t, available_ref_types, recgroup_start);
        }
        for t in rt::each(
            vector_ValType::begin(&raw mut (*this).returns).__i_,
            vector_ValType::end(&raw mut (*this).returns).__i_,
        ) {
            ValType::FixupRefType(t, available_ref_types, recgroup_start);
        }
    }

    #[inline]
    pub unsafe fn AdaptToSupertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const vector_JsType,
        previous_types: *const vector_const_SubType_ptr,
    ) {
        // Function subtyping is contravariant in parameters and covariant in
        // returns, with matching arities.
        Self::AdaptVector(
            &raw mut (*this).params,
            &raw const (*supertype).params,
            variance::kContravariant,
            available_ref_types,
            previous_types,
        );
        Self::AdaptVector(
            &raw mut (*this).returns,
            &raw const (*supertype).returns,
            variance::kCovariant,
            available_ref_types,
            previous_types,
        );
    }

    #[inline]
    pub unsafe fn AdaptVector(
        sub_vec: *mut vector_ValType,
        super_vec: *const vector_ValType,
        variance: Variance,
        available_ref_types: *const vector_JsType,
        previous_types: *const vector_const_SubType_ptr,
    ) {
        // Adapt the overlapping prefix and resize to match the supertype's arity.
        let generated = vector_ValType::size(sub_vec).min(vector_ValType::size(super_vec));
        for i in 0..generated {
            ValType::AdaptToSupertype(
                vector_ValType::op_index(sub_vec, i),
                vector_ValType::op_index_const(super_vec, i),
                variance,
                available_ref_types,
                previous_types,
            );
        }
        if vector_ValType::size(sub_vec) > vector_ValType::size(super_vec) {
            vector_ValType::__Cr_erase_T_T_dadc1(
                sub_vec,
                __wrap_iter::<*const ValType>::new_T_56(
                    vector_ValType::begin(sub_vec)
                        .__Cr_op_add_isize_const_972f5(vector_ValType::size(super_vec) as isize),
                ),
                __wrap_iter::<*const ValType>::new_T_56(vector_ValType::end(sub_vec)),
            );
        } else if vector_ValType::size(sub_vec) < vector_ValType::size(super_vec) {
            vector_ValType::insert___wrap_iter_const_ValType_ptr_0(
                sub_vec,
                __wrap_iter::<*const ValType>::new_T_56(vector_ValType::end(sub_vec)),
                vector_ValType::begin_const(super_vec).__Cr_op_add_isize_const_3e81d(generated as isize),
                vector_ValType::end_const(super_vec),
            );
        }
    }

    #[inline]
    pub unsafe fn CanonicalizeIndexes(this: *mut Self, canonical_indexes: *const vector_BigO) {
        for t in rt::each(
            vector_ValType::begin(&raw mut (*this).params).__i_,
            vector_ValType::end(&raw mut (*this).params).__i_,
        ) {
            ValType::CanonicalizeIndexes(t, canonical_indexes);
        }
        for t in rt::each(
            vector_ValType::begin(&raw mut (*this).returns).__i_,
            vector_ValType::end(&raw mut (*this).returns).__i_,
        ) {
            ValType::CanonicalizeIndexes(t, canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn BuildType(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        let mut sig_builder = SignatureBuilder_FunctionSig_ValueType::new(
            zone,
            vector_ValType::size(&raw const (*this).returns),
            vector_ValType::size(&raw const (*this).params),
        );
        for param in rt::values(
            vector_ValType::begin_const(&raw const (*this).params).__i_,
            vector_ValType::end_const(&raw const (*this).params).__i_,
        ) {
            SignatureBuilder_FunctionSig_ValueType::AddParam(
                &raw mut sig_builder,
                ValType::value_type(&raw const param),
            );
        }
        for ret_ in rt::values(
            vector_ValType::begin_const(&raw const (*this).returns).__i_,
            vector_ValType::end_const(&raw const (*this).returns).__i_,
        ) {
            SignatureBuilder_FunctionSig_ValueType::AddReturn(
                &raw mut sig_builder,
                ValType::value_type(&raw const ret_),
            );
        }
        let sig = SignatureBuilder_FunctionSig_ValueType::Get(&raw const sig_builder);
        WasmModuleBuilder::ForceAddSignature(builder, sig, is_final, supertype);
    }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl___wrap_iter_const_ValType_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl___wrap_iter_const_ValType_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, c"func params (".as_ptr()),
                        PrintIteratorRange::<__wrap_iter<*const ValType>>::WithoutBrackets(
                            &mut internal_PrintCollection_T_186_4a817::<ValType>(&raw const (*this).params),
                        ),
                    ),
                    c") returns (".as_ptr(),
                ),
                PrintIteratorRange::<__wrap_iter<*const ValType>>::WithoutBrackets(
                    &mut internal_PrintCollection_T_186_4a817::<ValType>(&raw const (*this).returns),
                ),
            ),
            c")".as_ptr(),
        );
    }
}

pub unsafe fn op_shl_variant_FunctionType_a37b_ref(
    os: *mut ostream,
    type_: *const variant_FunctionType_a37b,
) -> *mut ostream {
    // Call operator<< on the contained type.
    visit_Lambda_19bc(&mut op_shl_Lambda { os }, type_);
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct op_shl_Lambda {
    pub os: *mut ostream,
}

impl op_shl_Lambda {
    #[inline]
    pub unsafe fn call_const_ArrayType(this: *const Self, t: *const ArrayType) { op_shl_ArrayType((*this).os, t); }

    #[inline]
    pub unsafe fn call_const_FunctionType(this: *const Self, t: *const FunctionType) {
        op_shl_FunctionType((*this).os, t);
    }

    #[inline]
    pub unsafe fn call_const_StructType(this: *const Self, t: *const StructType) { op_shl_StructType((*this).os, t); }
}

/// `subtype` in the spec (`sub final? typeidx* comptype`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubType {
    pub type_: variant_FunctionType_a37b,
    pub is_final: bool,
    /// The fuzzer domain initially chooses either `kNoSuperType.index` or an
    /// unconstrained non-negative index.
    /// `Fixup` will restrict this index to a valid earlier supertype index (or
    /// reset it to `kNoSuperType.index` if none exists) and will potentially set
    /// `supertype_in_recgroup`.
    /// `CanonicalizeIndexes` will replace `supertype` by a canonical index if it
    /// references a type from an earlier recgroup (i.e. if `supertype_in_recgroup`
    /// is not set).
    pub supertype: u32,
    /// `supertype_in_recgroup` and `subtyping_depth` will be set by `Fixup`.
    pub supertype_in_recgroup: __Cr_optional_15d95<u32>,
    pub subtyping_depth: u32,
}

impl rt::Destroy for SubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubType) { SubType::dtor(this) }
}

impl SubType {
    #[inline]
    pub unsafe fn test_ctor_SubType_ref_aeda5(this: *mut Self, p1: *const Self) {
        variant_FunctionType_a37b::__Cr_ctor_variant_FunctionType_a37b_ref_57f9c(
            &raw mut (*this).type_,
            &raw const (*p1).type_,
        );
        (*this).is_final = (*p1).is_final;
        (*this).supertype = (*p1).supertype;
        (*this).supertype_in_recgroup = (*p1).supertype_in_recgroup;
        (*this).subtyping_depth = (*p1).subtyping_depth;
    }

    #[inline]
    pub unsafe fn test_ctor_SubType_ref_499f6(this: *mut Self, p1: *mut Self) {
        variant_FunctionType_a37b::__Cr_ctor_variant_FunctionType_a37b_ref_efe21(
            &raw mut (*this).type_,
            &raw mut (*p1).type_,
        );
        (*this).is_final = (*p1).is_final;
        (*this).supertype = (*p1).supertype;
        (*this).supertype_in_recgroup = (*p1).supertype_in_recgroup;
        (*this).subtyping_depth = (*p1).subtyping_depth;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        variant_FunctionType_a37b::op_assign(&raw mut (*this).type_, &raw mut (*p1).type_);
        (*this).is_final = (*p1).is_final;
        (*this).supertype = (*p1).supertype;
        (*this).supertype_in_recgroup = (*p1).supertype_in_recgroup;
        (*this).subtyping_depth = (*p1).subtyping_depth;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { variant_FunctionType_a37b::__Cr_dtor_a87dc(&raw mut (*this).type_); }

    /// Construction only passes the first three fields.
    #[inline]
    pub unsafe fn ctor_variant_FunctionType_a37b(
        this: *mut Self,
        type_: *mut variant_FunctionType_a37b,
        is_final: bool,
        supertype: u32,
    ) {
        variant_FunctionType_a37b::__Cr_ctor_variant_FunctionType_a37b_ref_efe21(&raw mut (*this).type_, type_);
        (*this).is_final = is_final;
        (*this).supertype = supertype;
        (*this).supertype_in_recgroup = __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
        (*this).subtyping_depth = 0;
    }

    #[inline]
    pub unsafe fn ref_type_kind(this: *const Self) -> RefTypeKind {
        visit_Lambda_7b50(&mut SubType_ref_type_kind_Lambda { _empty: 0 }, &raw const (*this).type_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubType_ref_type_kind_Lambda {
    pub _empty: u8,
}

impl SubType_ref_type_kind_Lambda {
    #[inline]
    pub unsafe fn call_ArrayType(this: *const Self, t: *const ArrayType) -> RefTypeKind { ArrayType::ref_type_kind() }

    #[inline]
    pub unsafe fn call_FunctionType(this: *const Self, t: *const FunctionType) -> RefTypeKind {
        FunctionType::ref_type_kind()
    }

    #[inline]
    pub unsafe fn call_StructType(this: *const Self, t: *const StructType) -> RefTypeKind {
        StructType::ref_type_kind()
    }
}

impl SubType {
    #[inline]
    pub unsafe fn Fixup(
        this: *mut Self,
        available_ref_types: *const vector_JsType,
        previous_types: *const vector_const_SubType_ptr,
        mut recgroup_start: u32,
    ) {
        if (*this).supertype != kNoSuperType.base.index {
            // Collect all valid non-final earlier types of the same kind and within
            // the maximum subtyping depth.
            let kind = Self::ref_type_kind(this);
            rt::local!(candidates, base_SmallVector_fb147<u32, 16>);
            <base_SmallVector_fb147<u32, 16>>::ctor::<{ base_kInlineSize_d7631 }>(candidates);
            let _candidates = rt::guard(candidates);
            let mut i: u32 = 0;
            while (i as usize) < vector_const_SubType_ptr::size(previous_types) {
                let cand = *vector_const_SubType_ptr::op_index_const(previous_types, i as usize);
                if !(*cand).is_final
                    && (*cand).subtyping_depth < kV8MaxRttSubtypingDepth
                    && Self::ref_type_kind(cand) == kind
                {
                    <base_SmallVector_fb147<u32, 16>>::base_push_back_T_935c9(candidates, i);
                }
                i = i.wrapping_add(1);
            }
            if <base_SmallVector_fb147<u32, 16>>::empty(candidates) {
                (*this).supertype = kNoSuperType.base.index;
            } else {
                (*this).supertype = *<base_SmallVector_fb147<u32, 16>>::op_index(
                    candidates,
                    rt::rem((*this).supertype as usize, <base_SmallVector_fb147<u32, 16>>::size(candidates)),
                );
                let mut super_ = *vector_const_SubType_ptr::op_index_const(previous_types, (*this).supertype as usize);
                (*this).subtyping_depth = (*super_).subtyping_depth.wrapping_add(1);
                if (*this).supertype >= recgroup_start {
                    (*this).supertype_in_recgroup = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(
                        (*this).supertype.wrapping_sub(recgroup_start),
                    );
                }
                // Adapt to the supertype before fixing up reference types so that any
                // fields/parameters/returns added by subtyping are also fixed up.
                visit_Lambda_cd1f(
                    &mut SubType_Fixup_Lambda_447 { super_: &raw mut super_, available_ref_types, previous_types },
                    &raw mut (*this).type_,
                );
            }
        }
        visit_Lambda_8fd1(
            &mut SubType_Fixup_Lambda_456 { available_ref_types, recgroup_start: &raw mut recgroup_start },
            &raw mut (*this).type_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubType_Fixup_Lambda_447 {
    pub super_: *mut *const SubType,
    pub available_ref_types: *const vector_JsType,
    pub previous_types: *const vector_const_SubType_ptr,
}

impl SubType_Fixup_Lambda_447 {
    #[inline]
    pub unsafe fn call_ArrayType(this: *const Self, t: *mut ArrayType) {
        ArrayType::AdaptToSupertype(
            t,
            get_ArrayType_6b9b(&raw const (**(*this).super_).type_),
            (*this).available_ref_types,
            (*this).previous_types,
        );
    }

    #[inline]
    pub unsafe fn call_FunctionType(this: *const Self, t: *mut FunctionType) {
        FunctionType::AdaptToSupertype(
            t,
            get_FunctionType_8008(&raw const (**(*this).super_).type_),
            (*this).available_ref_types,
            (*this).previous_types,
        );
    }

    #[inline]
    pub unsafe fn call_StructType(this: *const Self, t: *mut StructType) {
        StructType::AdaptToSupertype(
            t,
            get_StructType_0d4b(&raw const (**(*this).super_).type_),
            (*this).available_ref_types,
            (*this).previous_types,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubType_Fixup_Lambda_456 {
    pub available_ref_types: *const vector_JsType,
    pub recgroup_start: *mut u32,
}

impl SubType_Fixup_Lambda_456 {
    #[inline]
    pub unsafe fn call_ArrayType(this: *const Self, t: *mut ArrayType) {
        ArrayType::FixupRefTypes(t, (*this).available_ref_types, *(*this).recgroup_start);
    }

    #[inline]
    pub unsafe fn call_FunctionType(this: *const Self, t: *mut FunctionType) {
        FunctionType::FixupRefTypes(t, (*this).available_ref_types, *(*this).recgroup_start);
    }

    #[inline]
    pub unsafe fn call_StructType(this: *const Self, t: *mut StructType) {
        StructType::FixupRefTypes(t, (*this).available_ref_types, *(*this).recgroup_start);
    }
}

impl SubType {
    #[inline]
    pub unsafe fn CanonicalizeIndexes(this: *mut Self, canonical_indexes: *const vector_BigO) {
        if (*this).supertype != kNoSuperType.base.index
            && !(*this).supertype_in_recgroup.base.base.base.base.base.__Cr_has_value_const_bef97()
        {
            // Update the supertype index to the canonical index from an earlier
            // recgroup.
            (*this).supertype = *vector_BigO::op_index_const(canonical_indexes, (*this).supertype as usize);
        }
        visit_Lambda_44d1(&mut SubType_CanonicalizeIndexes_Lambda { canonical_indexes }, &raw mut (*this).type_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubType_CanonicalizeIndexes_Lambda {
    pub canonical_indexes: *const vector_BigO,
}

impl SubType_CanonicalizeIndexes_Lambda {
    #[inline]
    pub unsafe fn call_ArrayType(this: *const Self, t: *mut ArrayType) {
        ArrayType::CanonicalizeIndexes(t, (*this).canonical_indexes);
    }

    #[inline]
    pub unsafe fn call_FunctionType(this: *const Self, t: *mut FunctionType) {
        FunctionType::CanonicalizeIndexes(t, (*this).canonical_indexes);
    }

    #[inline]
    pub unsafe fn call_StructType(this: *const Self, t: *mut StructType) {
        StructType::CanonicalizeIndexes(t, (*this).canonical_indexes);
    }
}

impl SubType {
    #[inline]
    pub unsafe fn BuildType(this: *const Self, mut zone: *mut Zone, mut builder: *mut WasmModuleBuilder) {
        visit_Lambda_5b4b(
            &mut SubType_BuildType_Lambda { this_: this, zone: &raw mut zone, builder: &raw mut builder },
            &raw const (*this).type_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubType_BuildType_Lambda {
    pub this_: *const SubType,
    pub zone: *mut *mut Zone,
    pub builder: *mut *mut WasmModuleBuilder,
}

impl SubType_BuildType_Lambda {
    #[inline]
    pub unsafe fn call_ArrayType(this: *const Self, t: *const ArrayType) {
        ArrayType::BuildType(
            t,
            *(*this).zone,
            *(*this).builder,
            (*(*this).this_).is_final,
            ModuleTypeIndex { base: TypeIndex { index: (*(*this).this_).supertype } },
        );
    }

    #[inline]
    pub unsafe fn call_FunctionType(this: *const Self, t: *const FunctionType) {
        FunctionType::BuildType(
            t,
            *(*this).zone,
            *(*this).builder,
            (*(*this).this_).is_final,
            ModuleTypeIndex { base: TypeIndex { index: (*(*this).this_).supertype } },
        );
    }

    #[inline]
    pub unsafe fn call_StructType(this: *const Self, t: *const StructType) {
        StructType::BuildType(
            t,
            *(*this).zone,
            *(*this).builder,
            (*(*this).this_).is_final,
            ModuleTypeIndex { base: TypeIndex { index: (*(*this).this_).supertype } },
        );
    }
}

impl SubType {
    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        if (*this).is_final {
            op_shl_char_traits_i8_i8_ptr(os, c"final ".as_ptr());
        }
        if (*this).supertype_in_recgroup.base.base.base.base.base.__Cr_has_value_const_bef97() {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(os, c"sub rec ".as_ptr()),
                    *__Cr_optional_15d95::<u32>::__Cr_value_const_f94f7(&raw const (*this).supertype_in_recgroup),
                ),
                c" ".as_ptr(),
            );
        } else if (*this).supertype != kNoSuperType.base.index {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"sub ".as_ptr()), (*this).supertype),
                c" ".as_ptr(),
            );
        }
        op_shl_variant_FunctionType_a37b_ref(os, &raw const (*this).type_);
    }
}

impl RefType {
    pub unsafe fn AdaptToSupertype(
        this: *mut Self,
        super_ref: *const Self,
        variance: Variance,
        available_ref_types: *const vector_JsType,
        previous_types: *const vector_const_SubType_ptr,
    ) {
        (*this).shared = (*super_ref).shared;
        // Non-nullable covariant references must remain non-nullable; nullable
        // contravariant references must remain nullable.
        if variance == variance::kCovariant && (*super_ref).nullable == kNonNullable {
            (*this).nullable = kNonNullable;
        } else if variance == variance::kContravariant && (*super_ref).nullable == kNullable {
            (*this).nullable = kNullable;
        }
        let super_heap = Self::value_type(super_ref).heap_type();
        let sub_idx = get_if_u32_GenericKind_u32(&raw mut (*this).heap_type);
        if !sub_idx.is_null() {
            rt::local!(candidates, base_SmallVector_fb147<u32, 8>);
            <base_SmallVector_fb147<u32, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(candidates);
            let _candidates = rt::guard(candidates);
            let super_idx = get_if_u32_GenericKind_u32_1445(&raw const (*super_ref).heap_type);
            if !super_idx.is_null() {
                <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(candidates, *super_idx);
                if variance == variance::kCovariant {
                    // Collect all earlier types that transitively have `*super_idx` as a
                    // supertype.
                    let mut i = (*super_idx).wrapping_add(1);
                    while (i as usize) < vector_const_SubType_ptr::size(previous_types) {
                        let mut cur =
                            (**vector_const_SubType_ptr::op_index_const(previous_types, i as usize)).supertype;
                        while cur != kNoSuperType.base.index {
                            if cur == *super_idx {
                                <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(candidates, i);
                                break;
                            }
                            cur = (**vector_const_SubType_ptr::op_index_const(previous_types, cur as usize)).supertype;
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    // If `*super_idx` is not a forward reference within the supertype's
                    // recgroup, collect all of its transitive supertypes.
                    if (*super_idx as usize) < vector_const_SubType_ptr::size(previous_types) {
                        let mut cur =
                            (**vector_const_SubType_ptr::op_index_const(previous_types, *super_idx as usize)).supertype;
                        while cur != kNoSuperType.base.index {
                            <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(candidates, cur);
                            cur = (**vector_const_SubType_ptr::op_index_const(previous_types, cur as usize)).supertype;
                        }
                    }
                }
            } else {
                // `super_ref` has an abstract heap type; check which indexed types up to
                // the end of the current recgroup are valid subtypes/supertypes (e.g. a
                // struct/array/func type refining `any`, `eq`, `struct`, `array`, or
                // `func`).
                let mut i: u32 = 0;
                while (i as usize) < vector_JsType::size(available_ref_types) {
                    let cand_heap = HeapType::Index(
                        ModuleTypeIndex { base: TypeIndex { index: i } },
                        (*this).shared,
                        *vector_JsType::op_index_const(available_ref_types, i as usize),
                        kAnySubtype,
                    );
                    let match_: bool = if variance == variance::kCovariant {
                        IsHeapSubtypeOf(cand_heap, super_heap, std::ptr::null::<WasmModule>())
                    } else {
                        IsHeapSubtypeOf(super_heap, cand_heap, std::ptr::null::<WasmModule>())
                    };
                    if match_ {
                        <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(candidates, i);
                    }
                    i = i.wrapping_add(1);
                }
            }
            if !<base_SmallVector_fb147<u32, 8>>::empty(candidates) {
                *sub_idx = *<base_SmallVector_fb147<u32, 8>>::op_index(
                    candidates,
                    rt::rem(*sub_idx as usize, <base_SmallVector_fb147<u32, 8>>::size(candidates)),
                );
                return;
            }
        }
        // Either `this` was generated as an abstract heap type, or no indexed type
        // matched (e.g. `super_ref` is `i31`, `none`, `extern`, or contravariant from
        // an abstract supertype). Pick a matching abstract heap type using a
        // deterministic seed derived from `this`.
        let seed: u32 = if __Cr_holds_alternative_T_1345_975eb::<GenericKind, u32, 1>((*this).heap_type) {
            *__Cr_get_T_1393_53ea5::<GenericKind, u32>(&raw mut (*this).heap_type)
        } else {
            Self::value_type(this).base.standard_type() as u32
        };
        rt::local!(generic_candidates, base_SmallVector_fb147<u32, 8>);
        <base_SmallVector_fb147<u32, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(generic_candidates);
        let _generic_candidates = rt::guard(generic_candidates);
        for cand in rt::values(
            __Cr_array_b7f31::<u32, 12>::begin_const(kAllGenericKinds.p()).__i_,
            __Cr_array_b7f31::<u32, 12>::end_const(kAllGenericKinds.p()).__i_,
        ) {
            let cand_heap = HeapType::Generic(cand, (*this).shared);
            let match_: bool = if variance == variance::kCovariant {
                IsHeapSubtypeOf(cand_heap, super_heap, std::ptr::null::<WasmModule>())
            } else {
                IsHeapSubtypeOf(super_heap, cand_heap, std::ptr::null::<WasmModule>())
            };
            if match_ {
                <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(generic_candidates, cand);
            }
        }
        variant_GenericKind_u32::op_assign(
            &raw mut (*this).heap_type,
            <base_SmallVector_fb147<u32, 8>>::op_index(
                generic_candidates,
                rt::rem(seed as usize, <base_SmallVector_fb147<u32, 8>>::size(generic_candidates)),
            ),
        );
    }
}

/// `rectype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursionGroup {
    pub types: vector_SubType,
    /// If {single_type} is false, this type will be outside any recursion group.
    /// This is only allowed if {types.size() == 1}.
    pub single_type: bool,
}

impl rt::Destroy for RecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursionGroup) { RecursionGroup::dtor(this) }
}

impl RecursionGroup {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { types: vector_SubType::__Cr_new_T_8c437(&raw mut (*p1).types), single_type: (*p1).single_type }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_SubType::ctor_vector_SubType_ref(&raw mut (*this).types, &raw const (*p1).types);
        (*this).single_type = (*p1).single_type;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_SubType::op_assign_vector_SubType_ref(&raw mut (*this).types, &raw mut (*p1).types);
        (*this).single_type = (*p1).single_type;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_SubType::__Cr_dtor_52a82(&raw mut (*this).types); }

    #[inline]
    pub unsafe fn UpdateAvailableTypesAndFixup(
        this: *mut Self,
        available_ref_types: *mut vector_JsType,
        previous_types: *mut vector_const_SubType_ptr,
    ) {
        let recgroup_start = checked_cast_u32_CheckOnFailure_usize(vector_JsType::size(available_ref_types));
        for type_ in rt::each(
            vector_SubType::begin(&raw mut (*this).types).__i_,
            vector_SubType::end(&raw mut (*this).types).__i_,
        ) {
            vector_JsType::__Cr_push_back_T_65ae3(available_ref_types, SubType::ref_type_kind(type_));
        }
        for type_ in rt::each(
            vector_SubType::begin(&raw mut (*this).types).__i_,
            vector_SubType::end(&raw mut (*this).types).__i_,
        ) {
            SubType::Fixup(type_, available_ref_types, previous_types, recgroup_start);
            vector_const_SubType_ptr::__Cr_push_back_T_780bf(previous_types, type_);
        }
    }

    #[inline]
    pub unsafe fn CanonicalizeIndexes(this: *mut Self, canonical_indexes: *const vector_BigO) {
        for type_ in rt::each(
            vector_SubType::begin(&raw mut (*this).types).__i_,
            vector_SubType::end(&raw mut (*this).types).__i_,
        ) {
            SubType::CanonicalizeIndexes(type_, canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn BuildTypes(this: *const Self, zone: *mut Zone, builder: *mut WasmModuleBuilder) {
        if (*this).single_type {
            SubType::BuildType(vector_SubType::op_index_const(&raw const (*this).types, 0), zone, builder);
        } else {
            WasmModuleBuilder::StartRecursiveTypeGroup(builder);
            for type_ in rt::each(
                vector_SubType::begin_const(&raw const (*this).types).__i_,
                vector_SubType::end_const(&raw const (*this).types).__i_,
            ) {
                SubType::BuildType(type_, zone, builder);
            }
            WasmModuleBuilder::EndRecursiveTypeGroup(builder);
        }
    }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        // Note: {single_type} is not included here because it makes no difference
        // for canonicalization.
        op_shl_char_traits_i8_i8_ptr(
            op_shl___wrap_iter_const_SubType_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"recgroup(".as_ptr()),
                PrintIteratorRange::<__wrap_iter<*const SubType>>::WithoutBrackets(
                    &mut internal_PrintCollection_T_186_4a817::<SubType>(&raw const (*this).types),
                ),
            ),
            c")".as_ptr(),
        );
    }
}

/// A module with a number of types organized in recursion groups.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub rec_groups: vector_RecursionGroup,
}

impl rt::Destroy for Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut Module) { Module::dtor(this) }
}

impl Module {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { rec_groups: vector_RecursionGroup::__Cr_new_T_8c437(&raw mut (*p1).rec_groups) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_RecursionGroup::ctor_vector_RecursionGroup_ref(&raw mut (*this).rec_groups, &raw const (*p1).rec_groups);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_RecursionGroup::op_assign_vector_RecursionGroup_ref(
            &raw mut (*this).rec_groups,
            &raw mut (*p1).rec_groups,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_RecursionGroup::__Cr_dtor_94404(&raw mut (*this).rec_groups); }

    #[inline]
    pub unsafe fn Fixup(this: *mut Self) {
        let mut available_ref_types = vector_JsType::new();
        let _available_ref_types = rt::guard(&raw mut available_ref_types);
        let mut previous_types = vector_const_SubType_ptr::new();
        let _previous_types = rt::guard(&raw mut previous_types);
        for rec_group in rt::each(
            vector_RecursionGroup::begin(&raw mut (*this).rec_groups).__i_,
            vector_RecursionGroup::end(&raw mut (*this).rec_groups).__i_,
        ) {
            RecursionGroup::UpdateAvailableTypesAndFixup(
                rec_group,
                &raw mut available_ref_types,
                &raw mut previous_types,
            );
        }
    }

    #[inline]
    pub unsafe fn BuildTypes(this: *const Self, zone: *mut Zone, builder: *mut WasmModuleBuilder) {
        for rec_group in rt::each(
            vector_RecursionGroup::begin_const(&raw const (*this).rec_groups).__i_,
            vector_RecursionGroup::end_const(&raw const (*this).rec_groups).__i_,
        ) {
            RecursionGroup::BuildTypes(rec_group, zone, builder);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintRecgroupsWithSameId {
    pub canonical_types: *const map_string_CanonicalTypeIndex,
    pub index: CanonicalTypeIndex,
}

pub unsafe fn op_shl(os: *mut ostream, p: *const PrintRecgroupsWithSameId) -> *mut ostream {
    let mut begin_1 = map_string_CanonicalTypeIndex::begin_const::<
        __Cr___tree_node_c55ed<__value_type_string_CanonicalTypeIndex, pair_const_string_CanonicalTypeIndex>,
    >((*p).canonical_types);
    let end_1 = map_string_CanonicalTypeIndex::end_const::<
        __Cr___tree_node_c55ed<__value_type_string_CanonicalTypeIndex, pair_const_string_CanonicalTypeIndex>,
    >((*p).canonical_types);
    while __Cr_op_ne_T_T_02a41::<
        basic_string<i8>,
        CanonicalTypeIndex,
        __Cr___tree_node_c55ed<__value_type_string_CanonicalTypeIndex, pair_const_string_CanonicalTypeIndex>,
    >(begin_1, end_1)
    {
        let parts = __map_const_iterator::<__tree_const_iterator_da4d>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
        let str_ = &raw const (*parts).first;
        let id = &raw const (*parts).second;
        if (*id).op_eq((*p).index) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c"- ".as_ptr()), str_),
                c"\n".as_ptr(),
            );
        }
        __map_const_iterator::<__tree_const_iterator_da4d>::op_inc(&raw mut begin_1);
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizerTest {
    pub base_TestWithPlatform: WithDefaultPlatformMixin<Test>,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
    pub enabled_features_: WasmEnabledFeatures,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizerTest_vtable {
    pub destroy: unsafe fn(*mut TypeCanonicalizerTest),
    pub delete: unsafe fn(*mut TypeCanonicalizerTest),
    pub SetUp: unsafe fn(*mut TypeCanonicalizerTest),
    pub TearDown: unsafe fn(*mut TypeCanonicalizerTest),
    pub TestBody: unsafe fn(*mut TypeCanonicalizerTest),
    pub Setup: unsafe fn(*mut TypeCanonicalizerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypeCanonicalizerTest_VTABLE: rt::Const<(
    rt::VTableOf<TypeCanonicalizerTest_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(TypeCanonicalizerTest, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypeCanonicalizerTest_vtable {
            destroy: TypeCanonicalizerTest::dtor,
            delete: |p0| unsafe {
                TypeCanonicalizerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUp(
                    p0 as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDown(
                    p0 as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b,
                )
            },
            TestBody: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::TestBody(
                    p0 as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b,
                )
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(TypeCanonicalizerTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(TypeCanonicalizerTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(TypeCanonicalizerTest, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(TypeCanonicalizerTest, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                TypeCanonicalizerTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(TypeCanonicalizerTest, base_PerFuzzTestFixture))
                        as *mut TypeCanonicalizerTest,
                )
            },
            delete: |p0| unsafe {
                TypeCanonicalizerTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(TypeCanonicalizerTest, base_PerFuzzTestFixture))
                        as *mut TypeCanonicalizerTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TypeCanonicalizerTest, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUp(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDown(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
                )
            },
        },
    },
));

static TypeCanonicalizerTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithPlatform_a22b_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [128],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_TestWithPlatform_a22b_vtable {
            destroy: GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUp,
            TearDown: GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDown,
            TestBody: GoogleTestFixtureAdapter_TestWithPlatform_a22b::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [-128, -128, -128],
        offset_to_top: -128,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
                );
                rt::operator_delete((p0 as *mut u8).sub(128) as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::SetUp(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithPlatform_a22b::TearDown(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b
                )
            },
        },
    },
));
pub static TypeCanonicalizerTest_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const TypeCanonicalizerTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const TypeCanonicalizerTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const TypeCanonicalizerTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const TypeCanonicalizerTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl TypeCanonicalizerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::ctor_base(this, TypeCanonicalizerTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_TestWithPlatform_a22b::ctor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b,
            vtt.add(1),
        );
        (*this).base_TestWithPlatform.base.vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"TypeCanonicalizerTest".as_ptr());
        (*this).enabled_features_ = WasmEnabledFeatures::FromFlags();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, TypeCanonicalizerTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).base_TestWithPlatform.base.vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        GoogleTestFixtureAdapter_TestWithPlatform_a22b::dtor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithPlatform_a22b,
            vtt.add(1),
        );
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        TypeCanonicalizer::EmptyStorageForTesting(GetTypeCanonicalizer());
        Zone::Reset(&raw mut (*this).zone_);
    }
}

// FuzzTest domain construction.

pub unsafe fn ArbitraryModule(ret: *mut Domain<Module>) {
    // absheaptype
    rt::local!(abs_heap_type_domain, ElementOfImpl_GenericKind);
    ElementOf_GenericKind_12(abs_heap_type_domain, *kAllGenericKinds.p());
    let _abs_heap_type_domain = rt::guard(abs_heap_type_domain);
    // heaptype ::= absheaptype | typeidx
    rt::local!(heap_type_domain, VariantOfImpl_53a7);
    {
        rt::temp!(t_1, ElementOfImpl_GenericKind);
        rt::temp!(t_2, InRangeImpl<u32>);
        ElementOfImpl_GenericKind::ctor_ElementOfImpl_GenericKind_ref(t_1.p(), abs_heap_type_domain);
        VariantOf_91ad(heap_type_domain, t_1.live(), {
            InRange_u32(t_2.p(), 0, kMaxInt as u32);
            t_2.live()
        });
    }
    let _heap_type_domain = rt::guard(heap_type_domain);
    // reftype ::= ref null? heaptype
    // TODO(clemensb): Support shared types; the bit currently gets lost in
    // the module builder.
    // shared
    // nullability
    rt::local!(ref_type_domain, MapImpl_Lambda_3383);
    {
        rt::temp!(t_3, VariantOfImpl_53a7);
        rt::temp!(t_4, ElementOfImpl_SharedFlag);
        let mut t_6 = rt::room!([Nullability; 2]);
        rt::temp!(t_5, ElementOfImpl<Nullability>);
        VariantOfImpl_53a7::internal_ctor_VariantOfImpl_53a7_ref_21026(t_3.p(), heap_type_domain);
        ConstructorOf_RefType_d3ff(
            ref_type_domain,
            t_3.live(),
            /* fuzztest::Arbitrary<bool>(), */
            {
                Just_SharedFlag(t_4.p(), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                t_4.live()
            },
            {
                ElementOf_Nullability(
                    t_5.p(),
                    initializer_list::<bool> {
                        __begin_: {
                            t_6 = [kNullable, kNonNullable];
                            &raw const t_6
                        } as *const Nullability,
                        __size_: 2,
                    },
                );
                t_5.live()
            },
        );
    }
    let _ref_type_domain = rt::guard(ref_type_domain);
    // numtype ::= i32 | i64 | f32 | f64
    // vectype ::= v128
    rt::local!(num_type_domain, AggregateOfImpl_NumType_1_7ad2);
    {
        let mut t_8 = rt::room!([ValueType; 5]);
        rt::temp!(t_7, ElementOfImpl<ValueType>);
        ElementOf_ValueType(
            t_7.p(),
            initializer_list::<ValueType> {
                __begin_: {
                    t_8 = [
                        kWasmI32.to_ValueType(),
                        kWasmI64.to_ValueType(),
                        kWasmF32.to_ValueType(),
                        kWasmF64.to_ValueType(),
                        kWasmS128.to_ValueType(),
                    ];
                    &raw const t_8
                } as *const ValueType,
                __size_: 5,
            },
        );
        StructOf_NumType_ElementOfImpl_ValueType(num_type_domain, t_7.live());
    }
    let _num_type_domain = rt::guard(num_type_domain);
    // valtype ::= numtype | vectype | reftype
    rt::local!(val_type_domain, MapImpl_Lambda_5faa);
    {
        rt::temp!(t_10, AggregateOfImpl_NumType_1_7ad2);
        rt::temp!(t_11, MapImpl_Lambda_3383);
        rt::temp!(t_9, VariantOfImpl_8c94);
        VariantOf_35d3(
            t_9.p(),
            {
                AggregateOfImpl_NumType_1_7ad2::internal_ctor_AggregateOfImpl_NumType_1_7ad2_ref_118f1(
                    t_10.p(),
                    num_type_domain,
                );
                t_10.live()
            },
            {
                MapImpl_Lambda_3383::internal_ctor_MapImpl_Lambda_3383_ref_50ce6(t_11.p(), ref_type_domain);
                t_11.live()
            },
        );
        ConstructorOf_ValType_d1cd(val_type_domain, t_9.live());
    }
    let _val_type_domain = rt::guard(val_type_domain);
    // resulttype ::= [vec(valtype)]
    rt::local!(result_type_domain, SequenceContainerOfImpl_vector_ValType_dc8a);
    {
        rt::temp!(t_12, MapImpl_Lambda_5faa);
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_aae81(t_12.p(), val_type_domain);
        VectorOf_b376(result_type_domain, t_12.live());
    }
    let _result_type_domain = rt::guard(result_type_domain);
    // packedtype ::= i8 | i16
    rt::local!(packed_type_domain, MapImpl_Lambda_e38c);
    {
        let mut t_15 = rt::room!([ValueType; 2]);
        rt::temp!(t_14, ElementOfImpl<ValueType>);
        rt::temp!(t_13, AggregateOfImpl_NumType_1_7ad2);
        StructOf_NumType_ElementOfImpl_ValueType(t_13.p(), {
            ElementOf_ValueType(
                t_14.p(),
                initializer_list::<ValueType> {
                    __begin_: {
                        t_15 = [kWasmI8.to_ValueType(), kWasmI16.to_ValueType()];
                        &raw const t_15
                    } as *const ValueType,
                    __size_: 2,
                },
            );
            t_14.live()
        });
        ConstructorOf_ValType_789e(packed_type_domain, t_13.live());
    }
    let _packed_type_domain = rt::guard(packed_type_domain);
    // storagetype ::= valtype | packedtype
    rt::local!(storage_type_domain, OneOfImpl_a0e3);
    {
        rt::temp!(t_16, MapImpl_Lambda_5faa);
        rt::temp!(t_17, MapImpl_Lambda_e38c);
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_aae81(t_16.p(), val_type_domain);
        OneOf_aafc(storage_type_domain, t_16.live(), {
            MapImpl_Lambda_e38c::internal_ctor_MapImpl_Lambda_e38c_ref_13540(t_17.p(), packed_type_domain);
            t_17.live()
        });
    }
    let _storage_type_domain = rt::guard(storage_type_domain);
    // fieldtype ::= mut storagetype
    rt::local!(field_type_domain, AggregateOfImpl_FieldType_1_661c);
    {
        rt::temp!(t_18, OneOfImpl_a0e3);
        rt::temp!(t_19, ArbitraryImpl_bool);
        OneOfImpl_a0e3::internal_ctor_OneOfImpl_a0e3_ref_a0537(t_18.p(), storage_type_domain);
        StructOf_FieldType_6cef(field_type_domain, t_18.live(), /* mutability */ {
            Arbitrary_bool(t_19.p());
            t_19.live()
        });
    }
    let _field_type_domain = rt::guard(field_type_domain);
    // structtype ::= fieldtype*
    rt::local!(struct_type_domain, AggregateOfImpl_StructType_1_323a);
    {
        rt::temp!(t_21, AggregateOfImpl_FieldType_1_661c);
        rt::temp!(t_20, SequenceContainerOfImpl_vector_FieldType_ad7d);
        VectorOf_6f17(t_20.p(), {
            AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_7b8e5(
                t_21.p(),
                field_type_domain,
            );
            t_21.live()
        });
        StructOf_StructType_adc6(struct_type_domain, t_20.live());
    }
    let _struct_type_domain = rt::guard(struct_type_domain);
    // arraytype ::= fieldtype
    rt::local!(array_type_domain, AggregateOfImpl_ArrayType_1_e6c3);
    {
        rt::temp!(t_22, AggregateOfImpl_FieldType_1_661c);
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_7b8e5(
            t_22.p(),
            field_type_domain,
        );
        StructOf_ArrayType_33e4(array_type_domain, t_22.live());
    }
    let _array_type_domain = rt::guard(array_type_domain);
    // functype ::= resulttype -> resulttype
    rt::local!(function_type_domain, AggregateOfImpl_FunctionType_1_8b68);
    {
        rt::temp!(t_23, SequenceContainerOfImpl_vector_ValType_dc8a);
        rt::temp!(t_24, SequenceContainerOfImpl_vector_ValType_dc8a);
        SequenceContainerOfImpl_vector_ValType_dc8a::internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_47469(t_23.p(), result_type_domain);
        StructOf_FunctionType_cc7a(function_type_domain, t_23.live(), {
            SequenceContainerOfImpl_vector_ValType_dc8a::internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_47469(t_24.p(), result_type_domain);
            t_24.live()
        });
    }
    let _function_type_domain = rt::guard(function_type_domain);
    // comptype ::= func functype | struct structtype | array arraytype
    rt::local!(comptype_domain, VariantOfImpl_fd79);
    {
        rt::temp!(t_25, AggregateOfImpl_FunctionType_1_8b68);
        rt::temp!(t_26, AggregateOfImpl_StructType_1_323a);
        rt::temp!(t_27, AggregateOfImpl_ArrayType_1_e6c3);
        AggregateOfImpl_FunctionType_1_8b68::internal_ctor_AggregateOfImpl_FunctionType_1_8b68_ref_f2847(
            t_25.p(),
            function_type_domain,
        );
        VariantOf_2066(
            comptype_domain,
            t_25.live(),
            {
                AggregateOfImpl_StructType_1_323a::internal_ctor_AggregateOfImpl_StructType_1_323a_ref_b9ba8(
                    t_26.p(),
                    struct_type_domain,
                );
                t_26.live()
            },
            {
                AggregateOfImpl_ArrayType_1_e6c3::internal_ctor_AggregateOfImpl_ArrayType_1_e6c3_ref_b78bc(
                    t_27.p(),
                    array_type_domain,
                );
                t_27.live()
            },
        );
    }
    let _comptype_domain = rt::guard(comptype_domain);
    // subtype ::= sub final? typeidx* comptype
    // supertype
    rt::local!(subtype_domain, MapImpl_Lambda_4042);
    {
        rt::temp!(t_28, VariantOfImpl_fd79);
        rt::temp!(t_29, ArbitraryImpl_bool);
        rt::temp!(t_31, ElementOfImpl<u32, vector_BigO>);
        rt::temp!(t_32, InRangeImpl<u32>);
        rt::temp!(t_30, OneOfImpl_bebd);
        VariantOfImpl_fd79::internal_ctor_VariantOfImpl_fd79_ref_83479(t_28.p(), comptype_domain);
        ConstructorOf_SubType_ccc0(
            subtype_domain,
            t_28.live(),
            /* is_final */ {
                Arbitrary_bool(t_29.p());
                t_29.live()
            },
            {
                OneOf_e146(
                    t_30.p(),
                    {
                        Just_u32(t_31.p(), kNoSuperType.base.index);
                        t_31.live()
                    },
                    {
                        InRange_u32(t_32.p(), 0, kMaxInt as u32);
                        t_32.live()
                    },
                );
                t_30.live()
            },
        );
    }
    let _subtype_domain = rt::guard(subtype_domain);
    // rectype ::= rec subtype*
    // A single type declared outside any recursion group.
    // An actual recursion group of arbitrary size.
    rt::local!(recgroup_domain, OneOfImpl_8399);
    {
        rt::temp!(t_36, MapImpl_Lambda_4042);
        rt::temp!(t_35, SequenceContainerOfImpl_vector_SubType_db79);
        rt::temp!(t_34, SequenceContainerOfImpl_vector_SubType_db79);
        rt::temp!(t_37, ElementOfImpl<bool, vector_bool>);
        rt::temp!(t_33, AggregateOfImpl_RecursionGroup_1_5817);
        rt::temp!(t_40, MapImpl_Lambda_4042);
        rt::temp!(t_39, SequenceContainerOfImpl_vector_SubType_db79);
        rt::temp!(t_41, ElementOfImpl<bool, vector_bool>);
        rt::temp!(t_38, AggregateOfImpl_RecursionGroup_1_5817);
        StructOf_RecursionGroup_5901(
            t_33.p(),
            {
                SequenceContainerOfImpl_vector_SubType_db79::internal_ctor_SequenceContainerOfImpl_vector_SubType_db79_ref_548e4(t_34.p(), ContainerOfImplBase_3ae1::WithSize({
                VectorOf_7f80(t_35.p(), {
                    MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_ca384(t_36.p(), subtype_domain);
                    t_36.live()
                });
                t_35.live()
            } as *mut ContainerOfImplBase_3ae1, 1));
                t_34.live()
            },
            {
                Just_bool(t_37.p(), true);
                t_37.live()
            },
        );
        OneOf_aaa3(recgroup_domain, t_33.live(), {
            StructOf_RecursionGroup_5901(
                t_38.p(),
                {
                    VectorOf_7f80(t_39.p(), {
                        MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_ca384(t_40.p(), subtype_domain);
                        t_40.live()
                    });
                    t_39.live()
                },
                {
                    Just_bool(t_41.p(), false);
                    t_41.live()
                },
            );
            t_38.live()
        });
    }
    let _recgroup_domain = rt::guard(recgroup_domain);
    rt::local!(module_domain, AggregateOfImpl_Module_1_7774);
    {
        rt::temp!(t_43, OneOfImpl_8399);
        rt::temp!(t_42, SequenceContainerOfImpl_6df2);
        VectorOf_ab0d(t_42.p(), {
            OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_e181f(t_43.p(), recgroup_domain);
            t_43.live()
        });
        StructOf_Module_456c(module_domain, t_42.live());
    }
    let _module_domain = rt::guard(module_domain);
    *ret = Domain::<Module>::new_9012(module_domain as *mut DomainBase_e3a6);
}

impl TypeCanonicalizerTest {
    // Fuzz tests.

    pub unsafe fn TestCanonicalization(this: *mut Self, test_modules: *const vector_Module) {
        // For each test, reset the type canonicalizer such that individual inputs are
        // independent of each other.
        Self::Reset(this);
        // Keep a map of all recgroups in all modules to check that canonicalization
        // works as expected. The key is a text representation of the respective type
        // or recursion group; we expect same text to mean identical group.
        rt::local!(canonical_types, map_string_CanonicalTypeIndex);
        map_string_CanonicalTypeIndex::ctor(canonical_types);
        let _canonical_types = rt::guard(canonical_types);
        // Also remember all seen canonical type IDs so we can check that we don't
        // accidentally canonicalize different types to the same index.
        let mut seen_canonical_indexes = unordered_set_2a82::new();
        let _seen_canonical_indexes = rt::guard(&raw mut seen_canonical_indexes);
        // Note: We make a copy of the module here intentionally. We need to modify
        // the internal representation to fix up ref type indexes but Fuzztest is
        // handing us a const reference only.
        let mut begin_1 = vector_Module::begin_const(test_modules);
        let end_1 = vector_Module::end_const(test_modules);
        while !__Cr_op_eq_T_T_1f82b::<Module>(begin_1, end_1) {
            {
                rt::local!(test_module, Module);
                Module::ctor(test_module, begin_1.op_deref());
                let _test_module = rt::guard(test_module);
                // The `canonical_indexes` vector will be populated when processing the
                // individual rec groups. It contains the canonical IDs of all previously
                // processed types.
                // Note: This vector is pretty identical to
                // `WasmModule::isorecursive_canonical_type_ids`, but
                // 1) it's filled rec-group by rec-group, and
                // 2) we want to avoid relying on `WasmModule` internals.
                let mut canonical_indexes = vector_BigO::new();
                let _canonical_indexes = rt::guard(&raw mut canonical_indexes);
                // After module generation by the fuzzer, fix up ref types and supertypes
                // to restrict indexes to the valid index space and ensure valid subtyping.
                Module::Fixup(test_module);
                rt::local!(builder, WasmModuleBuilder);
                WasmModuleBuilder::ctor(builder, &raw mut (*this).zone_);
                let _builder = rt::guard(builder);
                Module::BuildTypes(test_module, &raw mut (*this).zone_, builder);
                let mut buffer = ZoneBuffer::new(&raw mut (*this).zone_, ZoneBuffer::kInitialSize);
                WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
                let mut detected_features = WasmDetectedFeatures::new();
                let kValidateModule = true;
                rt::local!(result, Result_<shared_ptr<WasmModule>>);
                DecodeWasmModule(
                    result,
                    (*this).enabled_features_,
                    VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
                    kValidateModule,
                    &raw mut detected_features,
                );
                let _result = rt::guard(result);
                // If this fails due to too many types, we need to constrain vector sizes in
                // the fuzzer domains.
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(result)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = Message::op_shl_string(
                                t_1.live(),
                                WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(result)),
                            ) as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                    __size_: 59,
                                    _of: std::marker::PhantomData,
                                },
                                801,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result.ok()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                        return;
                    }
                }
                let mut module =
                    <shared_ptr<WasmModule>>::__Cr_new_T_8c1f9(Result_::<shared_ptr<WasmModule>>::value(result));
                let _module = rt::guard(&raw mut module);
                let mut total_types: usize = 0;
                for rec_group in rt::each(
                    vector_RecursionGroup::begin(&raw mut (*test_module).rec_groups).__i_,
                    vector_RecursionGroup::end(&raw mut (*test_module).rec_groups).__i_,
                ) {
                    total_types = total_types.wrapping_add(vector_SubType::size(&raw const (*rec_group).types));
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"module->types.size()".as_ptr(),
                        c"total_types".as_ptr(),
                        &vector_TypeDefinition::size(&raw const (*module.op_arrow()).types),
                        &raw const total_types,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor(
                                t_7.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                807,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                        return;
                    }
                }
                let mut num_previous_types: usize = 0;
                for rec_group in rt::each(
                    vector_RecursionGroup::begin(&raw mut (*test_module).rec_groups).__i_,
                    vector_RecursionGroup::end(&raw mut (*test_module).rec_groups).__i_,
                ) {
                    // Skip empty recursion groups; they do not get a canonical ID assigned,
                    // so we cannot check anything for them (except that they do not confuse
                    // canonicalization of surrounding types or groups).
                    if vector_SubType::empty(&raw const (*rec_group).types) {
                        continue;
                    }
                    RecursionGroup::CanonicalizeIndexes(rec_group, &raw const canonical_indexes);
                    // The total number of types must be within kV8MaxWasmTypes.
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        CmpHelperGE_u32_usize(
                            &raw mut gtest_ar,
                            c"kMaxUInt32".as_ptr(),
                            c"num_previous_types".as_ptr(),
                            kMaxUInt32_.p(),
                            &raw const num_previous_types,
                        );
                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_8, Message);
                                rt::temp!(t_10, AssertHelper);
                                Message::ctor(t_8.p());
                                let a_9 = t_8.live() as *const Message;
                                AssertHelper::ctor(
                                    t_10.p(),
                                    TestPartResult::kFatalFailure,
                                    c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                    821,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_10.live(), a_9);
                            }
                            return;
                        }
                    }
                    let first_type_id = ModuleTypeIndex {
                        base: TypeIndex { index: checked_cast_u32_CheckOnFailure_usize(num_previous_types) },
                    };
                    num_previous_types =
                        num_previous_types.wrapping_add(vector_SubType::size(&raw const (*rec_group).types));
                    let mut first_canonical_id = WasmModule::canonical_type_id(module.op_arrow(), first_type_id);
                    let mut i: u32 = 1;
                    while (i as usize) < vector_SubType::size(&raw const (*rec_group).types) {
                        // Canonical IDs are consecutive within the recursion group.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_d429(
                                &raw mut gtest_ar,
                                c"CanonicalTypeIndex{first_canonical_id.index + i}".as_ptr(),
                                c"module->canonical_type_id( ModuleTypeIndex{first_type_id.index + i})".as_ptr(),
                                &CanonicalTypeIndex {
                                    base: TypeIndex { index: first_canonical_id.base.index.wrapping_add(i) },
                                },
                                &WasmModule::canonical_type_id(
                                    module.op_arrow(),
                                    ModuleTypeIndex {
                                        base: TypeIndex { index: first_type_id.base.index.wrapping_add(i) },
                                    },
                                ),
                            );
                            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_11, Message);
                                    rt::temp!(t_13, AssertHelper);
                                    Message::ctor(t_11.p());
                                    let a_12 = t_11.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_13.p(),
                                        TestPartResult::kFatalFailure,
                                        c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                        832,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_13.live(), a_12);
                                }
                                return;
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    let mut i: u32 = 0;
                    while (i as usize) < vector_SubType::size(&raw const (*rec_group).types) {
                        let canonical_id = CanonicalTypeIndex {
                            base: TypeIndex { index: first_canonical_id.base.index.wrapping_add(i) },
                        };
                        // This canonical ID can be used by successive recgroups.
                        vector_BigO::__Cr_push_back_T_7444b(&raw mut canonical_indexes, canonical_id.base.index);
                        // Verify that the canonicalized subtype is recognized as a heap subtype
                        // of its canonical supertype (and not vice versa).
                        let subtype =
                            vector_SubType::op_index(&raw mut (*rec_group).types, i as usize) as *const SubType;
                        if (*subtype).supertype != kNoSuperType.base.index {
                            let canonical_supertype = CanonicalTypeIndex {
                                base: TypeIndex {
                                    index: if (*subtype)
                                        .supertype_in_recgroup
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .__Cr_has_value_const_bef97()
                                    {
                                        first_canonical_id.base.index.wrapping_add(
                                            *__Cr_optional_15d95::<u32>::__Cr_value_const_f94f7(
                                                &raw const (*subtype).supertype_in_recgroup,
                                            ),
                                        )
                                    } else {
                                        (*subtype).supertype
                                    },
                                },
                            };
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(TypeCanonicalizer::IsHeapSubtype(
                                        GetTypeCanonicalizer(),
                                        canonical_id,
                                        canonical_supertype,
                                    )),
                                    expected_result: true,
                                };
                                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_14, Message);
                                        rt::temp!(t_17, basic_string<i8>);
                                        rt::temp!(t_16, AssertHelper);
                                        Message::ctor(t_14.p());
                                        let a_15 = t_14.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_16.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc"
                                                    .as_ptr(),
                                                __size_: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            849,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(t_17.p(), &raw const gtest_are_.assertion_result, c"GetTypeCanonicalizer()->IsHeapSubtype( canonical_id, canonical_supertype)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                t_17.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_16.live(), a_15);
                                    }
                                    return;
                                }
                            }
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(TypeCanonicalizer::IsHeapSubtype(
                                        GetTypeCanonicalizer(),
                                        canonical_supertype,
                                        canonical_id,
                                    )),
                                    expected_result: false,
                                };
                                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_18, Message);
                                        rt::temp!(t_21, basic_string<i8>);
                                        rt::temp!(t_20, AssertHelper);
                                        Message::ctor(t_18.p());
                                        let a_19 = t_18.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_20.p(),
                                            TestPartResult::kFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc"
                                                    .as_ptr(),
                                                __size_: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            851,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(t_21.p(), &raw const gtest_are_.assertion_result, c"GetTypeCanonicalizer()->IsHeapSubtype( canonical_supertype, canonical_id)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                t_21.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_20.live(), a_19);
                                    }
                                    return;
                                }
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    let mut recgroup_str = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t_22, ostringstream);
                        ostringstream::ctor(t_22.p());
                        ostringstream::str_(
                            &raw mut recgroup_str,
                            op_shl_ostringstream_RecursionGroup_0(t_22.live(), rec_group),
                        );
                    }
                    let _recgroup_str = rt::guard(&raw mut recgroup_str);
                    let pair_edce { first: it, second: added } = {
                        rt::temp!(t_23, pair_const_string_CanonicalTypeIndex);
                        make_pair_string_ref_T_525::<CanonicalTypeIndex>(
                            t_23.p(),
                            &raw mut recgroup_str,
                            &raw mut first_canonical_id,
                        );
                        map_string_CanonicalTypeIndex::__Cr_insert_T_1195_a394b(canonical_types, t_23.live())
                    };
                    if added {
                        // If this is a new recgroup, check that it gets a unique canonical ID
                        // (we do not accidentally canonicalize different types).
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(
                                    unordered_set_2a82::insert_CanonicalTypeIndex_ref(
                                        &raw mut seen_canonical_indexes,
                                        &raw const first_canonical_id,
                                    )
                                    .second,
                                ),
                                expected_result: true,
                            };
                            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_25, Message);
                                    let mut t_29 = rt::room!(PrintRecgroupsWithSameId);
                                    rt::temp!(t_28, basic_string<i8>);
                                    rt::temp!(t_27, AssertHelper);
                                    Message::ctor(t_25.p());
                                    let a_26 = Message::op_shl_PrintRecgroupsWithSameId(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_CanonicalTypeIndex(
                                                Message::op_shl_i8_array_ref::<29>(
                                                    Message::op_shl_i8_array_ref::<52>(
                                                        t_25.live(),
                                                        rt::literal(
                                                            b"A new type should get a new canonical ID assigned.\n\0",
                                                        ),
                                                    ),
                                                    rt::literal(b"Recgroups with the same ID (\0"),
                                                ),
                                                first_canonical_id,
                                            ),
                                            rt::literal(b"):\n\0"),
                                        ),
                                        {
                                            t_29 = PrintRecgroupsWithSameId {
                                                canonical_types: canonical_types,
                                                index: first_canonical_id,
                                            };
                                            &raw const t_29
                                        },
                                    ) as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_27.p(),
                                        TestPartResult::kFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc"
                                                .as_ptr(),
                                            __size_: 59,
                                            _of: std::marker::PhantomData,
                                        },
                                        860,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_28.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"seen_canonical_indexes.insert(first_canonical_id).second".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_28.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_27.live(), a_26);
                                }
                                return;
                            }
                        }
                    } else {
                        // If this recgroup equals an existing one, we should get the same
                        // canonical ID.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_d429(
                                &raw mut gtest_ar,
                                c"it->second".as_ptr(),
                                c"first_canonical_id".as_ptr(),
                                &raw const (*__map_iterator::<__tree_iterator_1ae8>::__Cr_op_arrow_const_f7497(
                                    &raw const it,
                                ))
                                .second,
                                &raw const first_canonical_id,
                            );
                            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_30, Message);
                                    rt::temp!(t_32, AssertHelper);
                                    Message::ctor(t_30.p());
                                    let a_31 = Message::op_shl_string(
                                        Message::op_shl_i8_array_ref::<47>(
                                            t_30.live(),
                                            rt::literal(b"Identical recgroups should get canonicalized:\n\0"),
                                        ),
                                        &raw const recgroup_str,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_32.p(),
                                        TestPartResult::kFatalFailure,
                                        c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                        868,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_32.live(), a_31);
                                }
                                return;
                            }
                        }
                    }
                }
            }
            __wrap_iter::<*const Module>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
    }
}

pub static fuzztest_reg___TypeCanonicalizerTest___TestCanonicalization: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___TypeCanonicalizerTest___TestCanonicalization() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_a3a5);
        rt::temp!(t_7, Domain<Module>);
        rt::temp!(t_6, SequenceContainerOfImpl_vector_Module_Domain_Module);
        rt::temp!(t_1, Registration_53ff);
        *RegistrationToken::op_assign_c24b(&mut RegistrationToken { _empty: 0 }, {
            Registration_a3a5::WithDomains_6e39(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<
                        TypeCanonicalizerTest,
                        internal_DefaultRegistrationBase_47789<vector_Module>,
                    >(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"TypeCanonicalizerTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"TestCanonicalization".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        876,
                        rt::MemberFn::new(
                            TypeCanonicalizerTest::TestCanonicalization
                                as unsafe fn(*mut TypeCanonicalizerTest, *const vector_Module),
                        ),
                    );
                    t_2.live()
                },
                {
                    VectorOf_Domain_Module(t_6.p(), {
                        ArbitraryModule(t_7.p());
                        t_7.live()
                    });
                    t_6.live()
                },
            );
            t_1.live()
        })
    };
}
