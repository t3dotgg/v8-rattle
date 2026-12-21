// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/type-canonicalization-fuzztest.cc

use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::list::list;
use crate::lib::map::{MapCanonicalTypeIndex, ne_tree_const_iterator};
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str, print_string, shl_4};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleAggregateOfImpl, TupleElementOfImplCorpusTypeVariantList, TupleList, TupleVector};
use crate::lib::type_traits::{
    CallWithArrayType, CallWithArrayTypeMut, CallWithArrayTypeMut_2, CallWithArrayTypeMut_3, CallWithNumType,
    CallWithNumType_2,
};
use crate::lib::unordered_set::UnorderedSetCanonicalTypeIndex;
use crate::lib::utility::{make_pair_2, pair};
use crate::lib::variant::{
    CopyAssignmentArrayType, UnionGenericKind, VariantNumType, VariantVariant, __traits_2, get_3, get_if_2,
    get_if_mut_2, get_mut_2, holds_alternative, variant_2, variant_3, visit, visit_print_closure,
};
use crate::lib::vector::vector;
use crate::src::base::string_format;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::signature::{FunctionSig, SignatureBuilder};
use crate::src::common::globals::{MAX_INT, MAX_UINT32_STATIC};
use crate::src::compiler::operator;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::utils::ostreams::print_collection;
use crate::src::wasm::{struct_types, value_type};
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::function_body_decoder::check_hardware_supports_simd;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, Exactness, GenericKind, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, Nullability, TypeIndex,
    ValueType, WASM_F32, WASM_F64, WASM_I16, WASM_I32, WASM_I64, WASM_I8, WASM_S128, generic_kind,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::V8_MAX_RTT_SUBTYPING_DEPTH;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_result::Result;
use crate::src::wasm::wasm_subtyping::is_heap_subtype_of;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::tuple::{
    TupleConstructorOfClosureOneOfImpl, TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariantVariant,
    TupleModule, TupleSubTypeSequenceContainerOfImpl, TupleVariant,
};
use crate::test_::unittests::copies::lib::variant::{
    get_if_mut_u32, get_if_u32, visit_ref_type_kind_closure, visit_value_type_closure,
};
use crate::test_::unittests::copies::src::utils::ostreams;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplGenericKind;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplRecursionGroup, OneOfImplU32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_u32_usize;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary_bool, constructor_of, constructor_of_ref_type, constructor_of_sub_type, element_of,
    element_of_array_generic_kind, in_range, just, just_bool, one_of_constructor_of_closure, one_of_recursion_group,
    one_of_u32, struct_of, struct_of_2, struct_of_function_type, struct_of_num_type, variant_of_function_type,
    variant_of_generic_kind_2, variant_of_num_type_2, vector_of,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplFieldType, AggregateOfImplRecursionGroup,
    AggregateOfImplSubType, AggregateOfImplValType, AggregateOfImplYes, AggregateOfImpl_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImplBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseSubType, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplBoolArbitraryImpl, MapImplNumType, MapImplNumTypeVariant, MapImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase1, Registration, RegistrationModule, RegistrationWithDomainsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestSetupShouldBeSpelledSetUp, assert_eq, assert_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// Introduce a separate representation for recursion groups to be used by this
// fuzz test.

pub static ALL_GENERIC_KINDS: rt::Const<array<u32, 12>> = rt::Const::new(array::<u32, 12> {
    __elems: [
        generic_kind::FUNC,
        generic_kind::NO_FUNC,
        generic_kind::ANY,
        generic_kind::EQ,
        generic_kind::I31,
        generic_kind::STRUCT,
        generic_kind::ARRAY,
        generic_kind::NONE,
        generic_kind::EXTERN,
        generic_kind::NO_EXTERN,
        generic_kind::EXN,
        generic_kind::NO_EXN,
    ],
});

/// Provide operator<<(std::ostream&, T> for types with T.Print(std::ostream*).
pub unsafe fn print_array_type(os: Ptr<ostream>, t: Ptr<ArrayType>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn print_field_type(os: Ptr<ostream>, t: Ptr<FieldType>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn print_function_type(os: Ptr<ostream>, t: Ptr<FunctionType>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn print_num_type(os: Ptr<ostream>, t: Ptr<NumType>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn print_recursion_group(os: Ptr<ostream>, t: Ptr<RecursionGroup>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn print_ref_type(os: Ptr<ostream>, t: Ptr<RefType>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn print_struct_type(os: Ptr<ostream>, t: Ptr<StructType>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn print_sub_type(os: Ptr<ostream>, t: Ptr<SubType>) -> Ptr<ostream> {
    t.print(os);
    os
}

pub unsafe fn print_val_type(os: Ptr<ostream>, t: Ptr<ValType>) -> Ptr<ostream> {
    t.print(os);
    os
}

rt::forward!(Ptr<ostream> as OpShl<ArrayType>: op_shl(os: Self, t: Ptr<ArrayType>) -> Self = print_array_type);
rt::forward!(Ptr<ostream> as OpShl<FunctionType>: op_shl(os: Self, t: Ptr<FunctionType>) -> Self = print_function_type);
rt::forward!(Ptr<ostream> as OpShlNumType<NumType>: op_shl(os: Self, t: Ptr<NumType>) -> Self = print_num_type);
rt::forward!(Ptr<ostream> as string_format::OpShl<Ptr<RecursionGroup>, RecursionGroup>: op_shl(os: Self, t: Ptr<RecursionGroup>) -> Self = print_recursion_group);
rt::forward!(Ptr<ostream> as OpShlNumType<RefType>: op_shl(os: Self, t: Ptr<RefType>) -> Self = print_ref_type);
rt::forward!(Ptr<ostream> as OpShl<StructType>: op_shl(os: Self, t: Ptr<StructType>) -> Self = print_struct_type);

/// Variance for type adaptation when deriving a subtype from a supertype.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variance {
    Invariant,
    Covariant,
    Contravariant,
}

/// `reftype` in the spec (`ref null? heaptype`, where `heaptype` is either
/// `absheaptype` or `typeidx`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefType {
    /// For indexed heap types (`uint32_t`), the fuzzer domain initially chooses an
    /// unconstrained index. `fixup_ref_type` will restrict this index to be within
    /// [0, current_rec_group_end) and will potentially set `index_in_recgroup`.
    /// `canonicalize_indexes` will replace the index by a canonical index if it
    /// references a type from an earlier recgroup (i.e. if `index_in_recgroup` is
    /// not set).
    pub heap_type: variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>,
    pub shared: SharedFlag,
    pub nullable: Nullability,
    /// `ref_type_kind` and `index_in_recgroup` will be set by `fixup_ref_type` for
    /// indexed heap types.
    pub ref_type_kind: value_type::RefTypeKind,
    pub index_in_recgroup: optional_2<u32>,
}

impl RefType {
    /// Construction only passes the first three fields.
    #[inline]
    pub unsafe fn new(
        heap_type: variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>,
        shared: SharedFlag,
        nullable: Nullability,
    ) -> Self {
        Self {
            heap_type,
            shared,
            nullable,
            ref_type_kind: value_type::RefTypeKind::Other,
            index_in_recgroup: optional_2::new(),
        }
    }

    #[inline]
    pub unsafe fn fixup_ref_type(
        &self,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        recgroup_start: u32,
    ) {
        let index = get_if_mut_u32(self.heap_type.p());
        if index.is_null() {
            // Abstract heap types never have a `RefTypeKind` or recgroup offset.
            rt::dcheck!(matches!(self.ref_type_kind, value_type::RefTypeKind::Other));
            // DCHECK(!index_in_recgroup.has_value());
            return;
        }
        // DCHECK(!available_ref_types.empty());
        // Restrict the index to anything until the end of the current rec group.
        *index.m() = rt::rem(*index, checked_cast_u32_usize(available_ref_types.size()));
        // Populate the ref type kind, which is encoded in the `ValueType` returned
        // by `value_type()`.
        self.m().ref_type_kind = *available_ref_types.index(*index as usize);
        rt::dcheck!(matches!(
            self.ref_type_kind,
            value_type::RefTypeKind::Function | value_type::RefTypeKind::Struct | value_type::RefTypeKind::Array
        ));
        if *index >= recgroup_start {
            self.m().index_in_recgroup = optional_2::from_value((*index).wrapping_sub(recgroup_start));
        } else {
            // `this` may have been copied from a supertype in an earlier recgroup;
            // clear any inherited intra-recgroup offset.
            self.index_in_recgroup.reset();
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(&self, canonical_indexes: Ptr<vector<u32, allocator<u32>>>) {
        if self.index_in_recgroup.has_value() {
            return;
        }
        let index = get_if_mut_u32(self.heap_type.p());
        if !index.is_null() {
            // Update the index to the canonical index from a previous recgroup.
            // DCHECK_LT(*index, canonical_indexes.size());
            *index.m() = *canonical_indexes.index(*index as usize);
        }
    }

    #[inline]
    pub unsafe fn value_type(&self) -> ValueType {
        let index = get_if_u32(self.heap_type.p());
        if !index.is_null() {
            return ValueType::ref_maybe_null_module_type_index(
                ModuleTypeIndex { base: TypeIndex { index: *index } },
                self.nullable,
                self.shared,
                self.ref_type_kind,
            );
        }
        ValueType::generic(*get_3::<GenericKind, _, 0, ()>(self.heap_type.p()), self.nullable, self.shared)
    }

    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        if !matches!(self.nullable, Nullability::NonNullable) {
            print_str(os, c"null ".p());
        }
        if *self.shared.to_ref() {
            print_str(os, c"shared ".p());
        }
        if self.index_in_recgroup.has_value() {
            print_str(os, c"recref ".p()).shl_u32(*self.index_in_recgroup.value());
        } else {
            let index = get_if_u32(self.heap_type.p());
            if !index.is_null() {
                print_str(os, c"ref ".p()).shl_u32(*index);
            } else {
                let a = print_str(os, c"ref ".p());
                rt::object!(string, t = self.value_type().generic_heaptype_name());
                print_string(a, t);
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
    pub unsafe fn fixup(&self) {
        // Fall back to `i32` if the host CPU does not support SIMD, as the module
        // decoder rejects `v128` without hardware SIMD support.
        if WASM_S128.eq(self.type_) && !check_hardware_supports_simd() {
            self.m().type_ = WASM_I32.to_value_type();
        }
    }

    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        rt::object!(string, t = self.type_.name());
        print_string(os, t);
    }

    #[inline]
    // DCHECK(type.is_numeric());
    pub unsafe fn value_type(self) -> ValueType { self.type_ }
}

/// `valtype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValType {
    pub base: VariantNumType,
}

rt::derives!(ValType, base: VariantNumType);

impl ValType {
    #[inline]
    pub unsafe fn new(v: VariantNumType) -> Self { Self { base: v } }

    #[inline]
    pub unsafe fn fixup_ref_type(
        &self,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        recgroup_start: u32,
    ) {
        let ref_type = get_if_mut_2::<RefType, NumType, RefType, VariantNumType, _, ()>(self.p().cast());
        if !ref_type.is_null() {
            ref_type.fixup_ref_type(available_ref_types, recgroup_start);
        } else {
            get_mut_2::<NumType, VariantNumType, 0, _>(self.p().cast()).fixup();
        }
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        &self,
        super_val: Ptr<Self>,
        variance: Variance,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        previous_types: Ptr<vector<Ptr<SubType>, allocator<Ptr<SubType>>>>,
    ) {
        let super_ref = get_if_2::<RefType, VariantNumType, _, _, _>(super_val.cast());
        let sub_ref = get_if_mut_2::<RefType, NumType, RefType, VariantNumType, _, ()>(self.p().cast());
        if !super_ref.is_null() && !sub_ref.is_null() && !matches!(variance, Variance::Invariant) {
            sub_ref.adapt_to_supertype(super_ref, variance, available_ref_types, previous_types);
            return;
        }
        // Numeric types and invariant positions must match the supertype's value
        // type; also fall back to copying if only one of the two is a `RefType`.
        *self.m() = *super_val;
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(&self, canonical_indexes: Ptr<vector<u32, allocator<u32>>>) {
        let ref_type = get_if_mut_2::<RefType, NumType, RefType, VariantNumType, _, ()>(self.p().cast());
        if !ref_type.is_null() {
            ref_type.canonicalize_indexes(canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn value_type(&self) -> ValueType {
        visit_value_type_closure(Ptr::to(&mut ValueTypeClosure { _empty: 0 }), self.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTypeClosure {
    pub _empty: u8,
}

impl ValueTypeClosure {
    #[inline]
    pub unsafe fn call_num_type(&self, t: NumType) -> ValueType { t.value_type() }

    #[inline]
    pub unsafe fn call_ref_type(&self, t: Ptr<RefType>) -> ValueType { t.value_type() }
}

impl ValType {
    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        visit_print_closure(Ptr::to(&mut ValTypePrintClosure { os }), self.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValTypePrintClosure {
    pub os: Ptr<ostream>,
}

impl ValTypePrintClosure {
    #[inline]
    pub unsafe fn call_num_type(&self, t: Ptr<NumType>) { t.print(self.os); }

    #[inline]
    pub unsafe fn call_ref_type(&self, t: Ptr<RefType>) { t.print(self.os); }
}

rt::forward!(ValueTypeClosure as CallWithNumType_2<NumType, NumType>: call(&self, t: NumType) -> ValueType = Self::call_num_type);
rt::forward!(ValueTypeClosure as CallWithNumType_2<Ptr<RefType>, RefType>: call(&self, t: Ptr<RefType>) -> ValueType = Self::call_ref_type);
rt::forward!(ValTypePrintClosure as CallWithNumType<NumType>: call(&self, t: Ptr<NumType>) = Self::call_num_type);
rt::forward!(ValTypePrintClosure as CallWithNumType<RefType>: call(&self, t: Ptr<RefType>) = Self::call_ref_type);

/// `fieldtype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldType {
    pub val_type: ValType,
    pub mutability: bool,
}

impl FieldType {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().val_type = other.val_type;
        self.m().mutability = other.mutability;
        self.p()
    }

    #[inline]
    pub unsafe fn fixup_ref_type(
        &self,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        recgroup_start: u32,
    ) {
        self.val_type.fixup_ref_type(available_ref_types, recgroup_start);
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        &self,
        super_field: Ptr<Self>,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        previous_types: Ptr<vector<Ptr<SubType>, allocator<Ptr<SubType>>>>,
    ) {
        self.m().mutability = super_field.mutability;
        // Mutable fields are invariant; immutable fields are covariant.
        let variance: Variance = if self.mutability { Variance::Invariant } else { Variance::Covariant };
        self.val_type.adapt_to_supertype(super_field.val_type.p(), variance, available_ref_types, previous_types);
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(&self, canonical_indexes: Ptr<vector<u32, allocator<u32>>>) {
        self.val_type.canonicalize_indexes(canonical_indexes);
    }

    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(os, if self.mutability { c"mut ".p() } else { Ptr::new(rt::EMPTY.as_ptr()) });
        visit_print_closure(Ptr::to(&mut FieldTypePrintClosure { os }), self.val_type.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypePrintClosure {
    pub os: Ptr<ostream>,
}

impl FieldTypePrintClosure {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(&self, t: Ptr<t_auto>)
    where
        Ptr<ostream>: OpShlNumType<t_auto>,
    {
        <Ptr<ostream> as OpShlNumType<t_auto>>::op_shl(self.os, t);
    }
}

pub trait OpShlNumType<T>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, t: Ptr<T>) -> Ptr<ostream>;
}

/// `structtype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructType {
    pub field_types: vector<FieldType, allocator<FieldType>>,
}

impl StructType {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { field_types: vector::new_copy_vector_2::<29>(other.field_types.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { field_types: vector::new_move(other.field_types.p()) } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.field_types.assign_move(other.field_types.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.field_types.destroy(); }
}

rt::forward!(StructType as NewWithZone<Ptr<StructType>, false, (), (), (), false>: new(other: Ptr<StructType>) -> Self = Self::new_copy);

impl StructType {
    #[inline]
    pub unsafe fn fixup_ref_types(
        &self,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        recgroup_start: u32,
    ) {
        for field_type in rt::each(self.field_types.begin_mut().__i, self.field_types.end_mut().__i) {
            field_type.fixup_ref_type(available_ref_types, recgroup_start);
        }
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        &self,
        supertype: Ptr<Self>,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        previous_types: Ptr<vector<Ptr<SubType>, allocator<Ptr<SubType>>>>,
    ) {
        // Struct subtyping allows depth subtyping on existing fields and width
        // subtyping by appending extra fields (which remain at the end of
        // `field_types` if `field_types.size() > supertype.field_types.size()`).
        let generated_fields = self.field_types.size().min(supertype.field_types.size());
        for i in 0..generated_fields {
            self.field_types.index_mut(i).adapt_to_supertype(
                supertype.field_types.index(i),
                available_ref_types,
                previous_types,
            );
        }
        if self.field_types.size() < supertype.field_types.size() {
            self.field_types.insert_copy_with_last_field_type(
                __wrap_iter::from_ptr(self.field_types.end_mut()),
                supertype.field_types.begin().add(generated_fields as isize),
                supertype.field_types.end(),
            );
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(&self, canonical_indexes: Ptr<vector<u32, allocator<u32>>>) {
        for field_type in rt::each(self.field_types.begin_mut().__i, self.field_types.end_mut().__i) {
            field_type.canonicalize_indexes(canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn ref_type_kind() -> value_type::RefTypeKind { value_type::RefTypeKind::Struct }

    #[inline]
    pub unsafe fn build_type(
        &self,
        zone: Ptr<Zone>,
        builder: Ptr<WasmModuleBuilder>,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        // If this fails, we need to constrain vector sizes in the fuzzer domains.
        // DCHECK_GE(V8_MAX_WASM_STRUCT_FIELDS, field_types.size());
        let field_count = self.field_types.size() as u32;
        // Offsets are not used and never accessed, hence we can pass nullptr.
        let no_offsets: Ptr<u32> = Ptr::null();
        let reps = zone.allocate_array::<ValueType>(field_count as usize);
        let mutabilities = zone.allocate_array::<bool>(field_count as usize);
        for i in 0..field_count {
            *reps.offset(i as isize).m() = self.field_types.index(i as usize).val_type.value_type();
            *mutabilities.offset(i as isize).m() = self.field_types.index(i as usize).mutability;
        }
        let is_descriptor = false; // TODO(403372470): Add support.
        // TODO(42204563): Add support for SharedFlag{true}.
        builder.add_struct_type(
            zone.make(struct_types::StructType::new(
                field_count,
                no_offsets,
                reps,
                mutabilities,
                is_descriptor,
                SharedFlag::new(false),
            )),
            is_final,
            supertype,
        );
    }

    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(
            ostreams::print_field_type(
                print_str(os, c"struct(".p()),
                Ptr::to(&mut print_collection(self.field_types.p())).without_brackets(),
            ),
            c")".p(),
        );
    }
}

impl rt::Destroy for StructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut StructType) { StructType::destroy(&*this) }
}

rt::forward!(StructType as RefTypeKind: ref_type_kind() -> value_type::RefTypeKind = Self::ref_type_kind);

/// `arraytype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayType {
    pub field_type: FieldType,
}

impl ArrayType {
    #[inline]
    pub unsafe fn ref_type_kind() -> value_type::RefTypeKind { value_type::RefTypeKind::Array }

    #[inline]
    pub unsafe fn fixup_ref_types(
        &self,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        recgroup_start: u32,
    ) {
        self.field_type.val_type.fixup_ref_type(available_ref_types, recgroup_start);
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        &self,
        supertype: Ptr<Self>,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        previous_types: Ptr<vector<Ptr<SubType>, allocator<Ptr<SubType>>>>,
    ) {
        self.field_type.adapt_to_supertype(supertype.field_type.p(), available_ref_types, previous_types);
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(&self, canonical_indexes: Ptr<vector<u32, allocator<u32>>>) {
        self.field_type.val_type.canonicalize_indexes(canonical_indexes);
    }

    #[inline]
    pub unsafe fn build_type(
        &self,
        zone: Ptr<Zone>,
        builder: Ptr<WasmModuleBuilder>,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        builder.add_array_type(
            zone.make(struct_types::ArrayType::new(
                self.field_type.val_type.value_type(),
                self.field_type.mutability,
                SharedFlag::new(false),
            )),
            is_final,
            supertype,
        );
    }

    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(print_field_type(print_str(os, c"array(".p()), self.field_type.p()), c")".p());
    }
}

rt::forward!(ArrayType as RefTypeKind: ref_type_kind() -> value_type::RefTypeKind = Self::ref_type_kind);

/// `functype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionType {
    pub params: vector<ValType, allocator<ValType>>,
    pub returns: vector<ValType, allocator<ValType>>,
}

impl FunctionType {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { params: vector::new_move(other.params.p()), returns: vector::new_move(other.returns.p()) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { params: vector::new_copy(other.params.p()), returns: vector::new_copy(other.returns.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.params.assign_move(other.params.p());
        self.returns.assign_move(other.returns.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.returns.destroy();
        self.params.destroy();
    }
}

rt::forward!(FunctionType as NewWithZone<Ptr<FunctionType>, false, (), (), (), false>: new(other: Ptr<FunctionType>) -> Self = Self::new_copy);

impl FunctionType {
    #[inline]
    pub unsafe fn ref_type_kind() -> value_type::RefTypeKind { value_type::RefTypeKind::Function }

    #[inline]
    pub unsafe fn fixup_ref_types(
        &self,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        recgroup_start: u32,
    ) {
        for t in rt::each(self.params.begin_mut().__i, self.params.end_mut().__i) {
            t.fixup_ref_type(available_ref_types, recgroup_start);
        }
        for t in rt::each(self.returns.begin_mut().__i, self.returns.end_mut().__i) {
            t.fixup_ref_type(available_ref_types, recgroup_start);
        }
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        &self,
        supertype: Ptr<Self>,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        previous_types: Ptr<vector<Ptr<SubType>, allocator<Ptr<SubType>>>>,
    ) {
        // Function subtyping is contravariant in parameters and covariant in
        // returns, with matching arities.
        Self::adapt_vector(
            self.params.p(),
            supertype.params.p(),
            Variance::Contravariant,
            available_ref_types,
            previous_types,
        );
        Self::adapt_vector(
            self.returns.p(),
            supertype.returns.p(),
            Variance::Covariant,
            available_ref_types,
            previous_types,
        );
    }

    #[inline]
    pub unsafe fn adapt_vector(
        sub_vec: Ptr<vector<ValType, allocator<ValType>>>,
        super_vec: Ptr<vector<ValType, allocator<ValType>>>,
        variance: Variance,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        previous_types: Ptr<vector<Ptr<SubType>, allocator<Ptr<SubType>>>>,
    ) {
        // Adapt the overlapping prefix and resize to match the supertype's arity.
        let generated = sub_vec.size().min(super_vec.size());
        for i in 0..generated {
            sub_vec.index_mut(i).adapt_to_supertype(super_vec.index(i), variance, available_ref_types, previous_types);
        }
        if sub_vec.size() > super_vec.size() {
            sub_vec.erase_wrap_iter(
                __wrap_iter::from_ptr(sub_vec.begin_mut().add(super_vec.size() as isize)),
                __wrap_iter::from_ptr(sub_vec.end_mut()),
            );
        } else if sub_vec.size() < super_vec.size() {
            sub_vec.insert_copy_with_last_wrap_iter_ptr_4(
                __wrap_iter::from_ptr(sub_vec.end_mut()),
                super_vec.begin().add(generated as isize),
                super_vec.end(),
            );
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(&self, canonical_indexes: Ptr<vector<u32, allocator<u32>>>) {
        for t in rt::each(self.params.begin_mut().__i, self.params.end_mut().__i) {
            t.canonicalize_indexes(canonical_indexes);
        }
        for t in rt::each(self.returns.begin_mut().__i, self.returns.end_mut().__i) {
            t.canonicalize_indexes(canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn build_type(
        &self,
        zone: Ptr<Zone>,
        builder: Ptr<WasmModuleBuilder>,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        let sig_builder =
            SignatureBuilder::<FunctionSig, ValueType>::new(zone, self.returns.size(), self.params.size());
        for param in rt::values(self.params.begin().__i, self.params.end().__i) {
            sig_builder.add_param(param.value_type());
        }
        for ret_ in rt::values(self.returns.begin().__i, self.returns.end().__i) {
            sig_builder.add_return(ret_.value_type());
        }
        let sig = sig_builder.get();
        builder.force_add_signature(sig, is_final, supertype);
    }

    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_str(
            ostreams::print_val_type(
                print_str(
                    ostreams::print_val_type(
                        print_str(os, c"func params (".p()),
                        Ptr::to(&mut print_collection(self.params.p())).without_brackets(),
                    ),
                    c") returns (".p(),
                ),
                Ptr::to(&mut print_collection(self.returns.p())).without_brackets(),
            ),
            c")".p(),
        );
    }
}

impl rt::Destroy for FunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionType) { FunctionType::destroy(&*this) }
}

rt::forward!(FunctionType as RefTypeKind: ref_type_kind() -> value_type::RefTypeKind = Self::ref_type_kind);

pub unsafe fn print_function_type_variant(
    os: Ptr<ostream>,
    type_: Ptr<variant_2<8, CopyAssignmentArrayType>>,
) -> Ptr<ostream> {
    // Call operator<< on the contained type.
    visit(Ptr::to(&mut PrintFunctionTypeClosure { os }), type_);
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintFunctionTypeClosure {
    pub os: Ptr<ostream>,
}

impl PrintFunctionTypeClosure {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(&self, t: Ptr<t_auto>)
    where
        Ptr<ostream>: OpShl<t_auto>,
    {
        <Ptr<ostream> as OpShl<t_auto>>::op_shl(self.os, t);
    }
}

pub trait OpShl<T>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, t: Ptr<T>) -> Ptr<ostream>;
}

/// `subtype` in the spec (`sub final? typeidx* comptype`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubType {
    pub type_: variant_2<8, CopyAssignmentArrayType>,
    pub is_final: bool,
    /// The fuzzer domain initially chooses either `NO_SUPER_TYPE.index` or an
    /// unconstrained non-negative index.
    /// `fixup` will restrict this index to a valid earlier supertype index (or
    /// reset it to `NO_SUPER_TYPE.index` if none exists) and will potentially set
    /// `supertype_in_recgroup`.
    /// `canonicalize_indexes` will replace `supertype` by a canonical index if it
    /// references a type from an earlier recgroup (i.e. if `supertype_in_recgroup`
    /// is not set).
    pub supertype: u32,
    /// `supertype_in_recgroup` and `subtyping_depth` will be set by `fixup`.
    pub supertype_in_recgroup: optional_2<u32>,
    pub subtyping_depth: u32,
}

impl SubType {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.type_.construct_move(other.type_.p());
        self.m().is_final = other.is_final;
        self.m().supertype = other.supertype;
        self.m().supertype_in_recgroup = other.supertype_in_recgroup;
        self.m().subtyping_depth = other.subtyping_depth;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.type_.construct_copy(other.type_.p());
        self.m().is_final = other.is_final;
        self.m().supertype = other.supertype;
        self.m().supertype_in_recgroup = other.supertype_in_recgroup;
        self.m().subtyping_depth = other.subtyping_depth;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.type_.assign_move(other.type_.p());
        self.m().is_final = other.is_final;
        self.m().supertype = other.supertype;
        self.m().supertype_in_recgroup = other.supertype_in_recgroup;
        self.m().subtyping_depth = other.subtyping_depth;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.type_.destroy(); }

    /// Construction only passes the first three fields.
    #[inline]
    pub unsafe fn construct(&self, type_: Ptr<variant_2<8, CopyAssignmentArrayType>>, is_final: bool, supertype: u32) {
        self.type_.construct_move(type_);
        self.m().is_final = is_final;
        self.m().supertype = supertype;
        self.m().supertype_in_recgroup = optional_2::<u32>::new();
        self.m().subtyping_depth = 0;
    }

    #[inline]
    pub unsafe fn ref_type_kind(&self) -> value_type::RefTypeKind {
        visit_ref_type_kind_closure(Ptr::to(&mut RefTypeKindClosure { _empty: 0 }), self.type_.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTypeKindClosure {
    pub _empty: u8,
}

impl RefTypeKindClosure {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(&self, t: Ptr<t_auto>) -> value_type::RefTypeKind
    where
        t_auto: RefTypeKind,
    {
        <t_auto as RefTypeKind>::ref_type_kind()
    }
}

impl SubType {
    #[inline]
    pub unsafe fn fixup(
        &self,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        previous_types: Ptr<vector<Ptr<Self>, allocator<Ptr<Self>>>>,
        mut recgroup_start: u32,
    ) {
        if self.supertype != NO_SUPER_TYPE.index {
            // Collect all valid non-final earlier types of the same kind and within
            // the maximum subtyping depth.
            let kind = self.ref_type_kind();
            rt::object!(SmallVector<u32, 16>, candidates = <SmallVector<u32, 16>>::construct());
            let mut i: u32 = 0;
            while (i as usize) < previous_types.size() {
                let cand = *previous_types.index(i as usize);
                if !cand.is_final && cand.subtyping_depth < V8_MAX_RTT_SUBTYPING_DEPTH && cand.ref_type_kind() == kind {
                    candidates.push_back(i);
                }
                i = i.wrapping_add(1);
            }
            if candidates.empty() {
                self.m().supertype = NO_SUPER_TYPE.index;
            } else {
                self.m().supertype = *candidates.index_mut(rt::rem(self.supertype as usize, candidates.size()));
                let mut super_ = *previous_types.index(self.supertype as usize);
                self.m().subtyping_depth = super_.subtyping_depth.wrapping_add(1);
                if self.supertype >= recgroup_start {
                    self.m().supertype_in_recgroup =
                        optional_2::from_value(self.supertype.wrapping_sub(recgroup_start));
                }
                // Adapt to the supertype before fixing up reference types so that any
                // fields/parameters/returns added by subtyping are also fixed up.
                visit(
                    Ptr::to(&mut SubTypeFixupClosure { super_: super_.p(), available_ref_types, previous_types }),
                    self.type_.p(),
                );
            }
        }
        visit(
            Ptr::to(&mut SubTypeFixupClosure_2 { available_ref_types, recgroup_start: recgroup_start.p() }),
            self.type_.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubTypeFixupClosure {
    pub super_: Ptr<Ptr<SubType>>,
    pub available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
    pub previous_types: Ptr<vector<Ptr<SubType>, allocator<Ptr<SubType>>>>,
}

impl SubTypeFixupClosure {
    #[inline]
    pub unsafe fn call_array_type(&self, t: Ptr<ArrayType>) {
        t.adapt_to_supertype(
            get_3::<ArrayType, _, 2, _>((*self.super_).type_.p()),
            self.available_ref_types,
            self.previous_types,
        );
    }

    #[inline]
    pub unsafe fn call_function_type(&self, t: Ptr<FunctionType>) {
        t.adapt_to_supertype(
            get_3::<FunctionType, _, 0, _>((*self.super_).type_.p()),
            self.available_ref_types,
            self.previous_types,
        );
    }

    #[inline]
    pub unsafe fn call_struct_type(&self, t: Ptr<StructType>) {
        t.adapt_to_supertype(
            get_3::<StructType, _, 1, _>((*self.super_).type_.p()),
            self.available_ref_types,
            self.previous_types,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubTypeFixupClosure_2 {
    pub available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
    pub recgroup_start: Ptr<u32>,
}

impl SubTypeFixupClosure_2 {
    #[inline]
    pub unsafe fn call_array_type(&self, t: Ptr<ArrayType>) {
        t.fixup_ref_types(self.available_ref_types, *self.recgroup_start);
    }

    #[inline]
    pub unsafe fn call_function_type(&self, t: Ptr<FunctionType>) {
        t.fixup_ref_types(self.available_ref_types, *self.recgroup_start);
    }

    #[inline]
    pub unsafe fn call_struct_type(&self, t: Ptr<StructType>) {
        t.fixup_ref_types(self.available_ref_types, *self.recgroup_start);
    }
}

impl SubType {
    #[inline]
    pub unsafe fn canonicalize_indexes(&self, canonical_indexes: Ptr<vector<u32, allocator<u32>>>) {
        if self.supertype != NO_SUPER_TYPE.index && !self.supertype_in_recgroup.has_value() {
            // Update the supertype index to the canonical index from an earlier
            // recgroup.
            // DCHECK_LT(supertype, canonical_indexes.size());
            self.m().supertype = *canonical_indexes.index(self.supertype as usize);
        }
        visit(Ptr::to(&mut CanonicalizeIndexesClosure { canonical_indexes }), self.type_.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalizeIndexesClosure {
    pub canonical_indexes: Ptr<vector<u32, allocator<u32>>>,
}

impl CanonicalizeIndexesClosure {
    #[inline]
    pub unsafe fn call_array_type(&self, t: Ptr<ArrayType>) { t.canonicalize_indexes(self.canonical_indexes); }

    #[inline]
    pub unsafe fn call_function_type(&self, t: Ptr<FunctionType>) { t.canonicalize_indexes(self.canonical_indexes); }

    #[inline]
    pub unsafe fn call_struct_type(&self, t: Ptr<StructType>) { t.canonicalize_indexes(self.canonical_indexes); }
}

impl SubType {
    #[inline]
    pub unsafe fn build_type(&self, mut zone: Ptr<Zone>, mut builder: Ptr<WasmModuleBuilder>) {
        visit(Ptr::to(&mut BuildTypeClosure { this_: self.p(), zone: zone.p(), builder: builder.p() }), self.type_.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildTypeClosure {
    pub this_: Ptr<SubType>,
    pub zone: Ptr<Ptr<Zone>>,
    pub builder: Ptr<Ptr<WasmModuleBuilder>>,
}

impl BuildTypeClosure {
    #[inline]
    pub unsafe fn call_array_type(&self, t: Ptr<ArrayType>) {
        t.build_type(
            *self.zone,
            *self.builder,
            self.this_.is_final,
            ModuleTypeIndex { base: TypeIndex { index: self.this_.supertype } },
        );
    }

    #[inline]
    pub unsafe fn call_function_type(&self, t: Ptr<FunctionType>) {
        t.build_type(
            *self.zone,
            *self.builder,
            self.this_.is_final,
            ModuleTypeIndex { base: TypeIndex { index: self.this_.supertype } },
        );
    }

    #[inline]
    pub unsafe fn call_struct_type(&self, t: Ptr<StructType>) {
        t.build_type(
            *self.zone,
            *self.builder,
            self.this_.is_final,
            ModuleTypeIndex { base: TypeIndex { index: self.this_.supertype } },
        );
    }
}

impl SubType {
    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        if self.is_final {
            print_str(os, c"final ".p());
        }
        if self.supertype_in_recgroup.has_value() {
            print_str(print_str(os, c"sub rec ".p()).shl_u32(*self.supertype_in_recgroup.value()), c" ".p());
        } else if self.supertype != NO_SUPER_TYPE.index {
            print_str(print_str(os, c"sub ".p()).shl_u32(self.supertype), c" ".p());
        }
        print_function_type_variant(os, self.type_.p());
    }
}

impl rt::Destroy for SubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubType) { SubType::destroy(&*this) }
}

pub trait RefTypeKind: Sized {
    unsafe fn ref_type_kind() -> value_type::RefTypeKind;
}

rt::forward!(SubTypeFixupClosure as CallWithArrayTypeMut_3<ArrayType>: call(&self, t: Ptr<ArrayType>) = Self::call_array_type);
rt::forward!(SubTypeFixupClosure as CallWithArrayTypeMut_3<FunctionType>: call(&self, t: Ptr<FunctionType>) = Self::call_function_type);
rt::forward!(SubTypeFixupClosure as CallWithArrayTypeMut_3<StructType>: call(&self, t: Ptr<StructType>) = Self::call_struct_type);
rt::forward!(SubTypeFixupClosure_2 as CallWithArrayTypeMut_2<ArrayType>: call(&self, t: Ptr<ArrayType>) = Self::call_array_type);
rt::forward!(SubTypeFixupClosure_2 as CallWithArrayTypeMut_2<FunctionType>: call(&self, t: Ptr<FunctionType>) = Self::call_function_type);
rt::forward!(SubTypeFixupClosure_2 as CallWithArrayTypeMut_2<StructType>: call(&self, t: Ptr<StructType>) = Self::call_struct_type);
rt::forward!(CanonicalizeIndexesClosure as CallWithArrayTypeMut<ArrayType>: call(&self, t: Ptr<ArrayType>) = Self::call_array_type);
rt::forward!(CanonicalizeIndexesClosure as CallWithArrayTypeMut<FunctionType>: call(&self, t: Ptr<FunctionType>) = Self::call_function_type);
rt::forward!(CanonicalizeIndexesClosure as CallWithArrayTypeMut<StructType>: call(&self, t: Ptr<StructType>) = Self::call_struct_type);
rt::forward!(BuildTypeClosure as CallWithArrayType<ArrayType>: call(&self, t: Ptr<ArrayType>) = Self::call_array_type);
rt::forward!(BuildTypeClosure as CallWithArrayType<FunctionType>: call(&self, t: Ptr<FunctionType>) = Self::call_function_type);
rt::forward!(BuildTypeClosure as CallWithArrayType<StructType>: call(&self, t: Ptr<StructType>) = Self::call_struct_type);

impl RefType {
    pub unsafe fn adapt_to_supertype(
        &self,
        super_ref: Ptr<Self>,
        variance: Variance,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        previous_types: Ptr<vector<Ptr<SubType>, allocator<Ptr<SubType>>>>,
    ) {
        self.m().shared = super_ref.shared;
        // Non-nullable covariant references must remain non-nullable; nullable
        // contravariant references must remain nullable.
        if matches!(variance, Variance::Covariant) && matches!(super_ref.nullable, Nullability::NonNullable) {
            self.m().nullable = Nullability::NonNullable;
        } else if matches!(variance, Variance::Contravariant) && matches!(super_ref.nullable, Nullability::Nullable) {
            self.m().nullable = Nullability::Nullable;
        }
        let super_heap = super_ref.value_type().heap_type();
        let sub_idx = get_if_mut_u32(self.heap_type.p());
        if !sub_idx.is_null() {
            rt::object!(SmallVector<u32, 8>, candidates = <SmallVector<u32, 8>>::construct());
            let super_idx = get_if_u32(super_ref.heap_type.p());
            if !super_idx.is_null() {
                candidates.push_back(*super_idx);
                if matches!(variance, Variance::Covariant) {
                    // Collect all earlier types that transitively have `*super_idx` as a
                    // supertype.
                    let mut i = (*super_idx).wrapping_add(1);
                    while (i as usize) < previous_types.size() {
                        let mut cur = (*previous_types.index(i as usize)).supertype;
                        while cur != NO_SUPER_TYPE.index {
                            if cur == *super_idx {
                                candidates.push_back(i);
                                break;
                            }
                            cur = (*previous_types.index(cur as usize)).supertype;
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    rt::dcheck!(matches!(variance, Variance::Contravariant));
                    // If `*super_idx` is not a forward reference within the supertype's
                    // recgroup, collect all of its transitive supertypes.
                    if (*super_idx as usize) < previous_types.size() {
                        let mut cur = (*previous_types.index(*super_idx as usize)).supertype;
                        while cur != NO_SUPER_TYPE.index {
                            candidates.push_back(cur);
                            cur = (*previous_types.index(cur as usize)).supertype;
                        }
                    }
                }
            } else {
                // `super_ref` has an abstract heap type; check which indexed types up to
                // the end of the current recgroup are valid subtypes/supertypes (e.g. a
                // struct/array/func type refining `any`, `eq`, `struct`, `array`, or
                // `func`).
                let mut i: u32 = 0;
                while (i as usize) < available_ref_types.size() {
                    let cand_heap = HeapType::index(
                        ModuleTypeIndex { base: TypeIndex { index: i } },
                        self.shared,
                        *available_ref_types.index(i as usize),
                        Exactness::AnySubtype,
                    );
                    let match_: bool = if matches!(variance, Variance::Covariant) {
                        is_heap_subtype_of(cand_heap, super_heap, Ptr::null())
                    } else {
                        is_heap_subtype_of(super_heap, cand_heap, Ptr::null())
                    };
                    if match_ {
                        candidates.push_back(i);
                    }
                    i = i.wrapping_add(1);
                }
            }
            if !candidates.empty() {
                *sub_idx.m() = *candidates.index_mut(rt::rem(*sub_idx as usize, candidates.size()));
                return;
            }
        }
        // Either `this` was generated as an abstract heap type, or no indexed type
        // matched (e.g. `super_ref` is `i31`, `none`, `extern`, or contravariant from
        // an abstract supertype). Pick a matching abstract heap type using a
        // deterministic seed derived from `this`.
        let seed: u32 = if holds_alternative::<_, 1>(self.heap_type) {
            *get_mut_2::<u32, _, 1, ()>(self.heap_type.p())
        } else {
            self.value_type().standard_type() as u32
        };
        rt::object!(SmallVector<u32, 8>, generic_candidates = <SmallVector<u32, 8>>::construct());
        for cand in rt::values(ALL_GENERIC_KINDS.p().begin().__i, ALL_GENERIC_KINDS.p().end().__i) {
            let cand_heap = HeapType::generic(cand, self.shared);
            let match_: bool = if matches!(variance, Variance::Covariant) {
                is_heap_subtype_of(cand_heap, super_heap, Ptr::null())
            } else {
                is_heap_subtype_of(super_heap, cand_heap, Ptr::null())
            };
            if match_ {
                generic_candidates.push_back(cand);
            }
        }
        // DCHECK(!generic_candidates.empty());
        self.heap_type.assign::<Ptr<GenericKind>, _, 0>(
            generic_candidates.index_mut(rt::rem(seed as usize, generic_candidates.size())),
        );
    }
}

/// `rectype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursionGroup {
    pub types: vector<SubType, allocator<SubType>>,
    /// If {single_type} is false, this type will be outside any recursion group.
    /// This is only allowed if {types.size() == 1}.
    pub single_type: bool,
}

impl RecursionGroup {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { types: vector::new_copy_vector(other.types.p()), single_type: other.single_type }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { types: vector::new_move(other.types.p()), single_type: other.single_type }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.types.assign_move_move(other.types.p());
        self.m().single_type = other.single_type;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.types.destroy_2(); }
}

rt::forward!(RecursionGroup as NewWithZone<Ptr<RecursionGroup>, false, (), (), (), false>: new(other: Ptr<RecursionGroup>) -> Self = Self::new_move);

impl RecursionGroup {
    #[inline]
    pub unsafe fn update_available_types_and_fixup(
        &self,
        available_ref_types: Ptr<vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>>,
        previous_types: Ptr<vector<Ptr<SubType>, allocator<Ptr<SubType>>>>,
    ) {
        let recgroup_start = checked_cast_u32_usize(available_ref_types.size());
        for type_ in rt::each(self.types.begin_mut().__i, self.types.end_mut().__i) {
            available_ref_types.push_back_move(type_.ref_type_kind());
        }
        for type_ in rt::each(self.types.begin_mut().__i, self.types.end_mut().__i) {
            type_.fixup(available_ref_types, previous_types, recgroup_start);
            previous_types.push_back_move(type_);
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(&self, canonical_indexes: Ptr<vector<u32, allocator<u32>>>) {
        for type_ in rt::each(self.types.begin_mut().__i, self.types.end_mut().__i) {
            type_.canonicalize_indexes(canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn build_types(&self, zone: Ptr<Zone>, builder: Ptr<WasmModuleBuilder>) {
        if self.single_type {
            // DCHECK_EQ(1, types.size());
            self.types.index(0).build_type(zone, builder);
        } else {
            builder.start_recursive_type_group();
            for type_ in rt::each(self.types.begin().__i, self.types.end().__i) {
                type_.build_type(zone, builder);
            }
            builder.end_recursive_type_group();
        }
    }

    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        // Note: {single_type} is not included here because it makes no difference
        // for canonicalization.
        print_str(
            ostreams::print_sub_type(
                print_str(os, c"recgroup(".p()),
                Ptr::to(&mut print_collection(self.types.p())).without_brackets(),
            ),
            c")".p(),
        );
    }
}

impl rt::Destroy for RecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursionGroup) { RecursionGroup::destroy(&*this) }
}

/// A module with a number of types organized in recursion groups.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub rec_groups: vector<RecursionGroup, allocator<RecursionGroup>>,
}

impl Module {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { rec_groups: vector::new_copy_vector(other.rec_groups.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { rec_groups: vector::new_move(other.rec_groups.p()) } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.rec_groups.assign_move_move(other.rec_groups.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.rec_groups.destroy_2(); }
}

rt::forward!(Module as NewWithZone<Ptr<Module>, false, (), (), (), false>: new(other: Ptr<Module>) -> Self = Self::new_move);

impl Module {
    #[inline]
    pub unsafe fn fixup(&self) {
        rt::scoped!(vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>, available_ref_types = vector::<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>::new());
        rt::scoped!(
            vector<Ptr<SubType>, allocator<Ptr<SubType>>>,
            previous_types = vector::<Ptr<SubType>, allocator<Ptr<SubType>>>::new()
        );
        for rec_group in rt::each(self.rec_groups.begin_mut().__i, self.rec_groups.end_mut().__i) {
            rec_group.update_available_types_and_fixup(available_ref_types.p(), previous_types.p());
        }
    }

    #[inline]
    pub unsafe fn build_types(&self, zone: Ptr<Zone>, builder: Ptr<WasmModuleBuilder>) {
        for rec_group in rt::each(self.rec_groups.begin().__i, self.rec_groups.end().__i) {
            rec_group.build_types(zone, builder);
        }
    }
}

impl rt::Destroy for Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut Module) { Module::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintRecgroupsWithSameId {
    pub canonical_types: Ptr<MapCanonicalTypeIndex>,
    pub index: CanonicalTypeIndex,
}

pub unsafe fn print_print_recgroups_with_same_id(os: Ptr<ostream>, p: Ptr<PrintRecgroupsWithSameId>) -> Ptr<ostream> {
    let begin = p.canonical_types.begin();
    let end = p.canonical_types.end();
    while ne_tree_const_iterator(begin, end) {
        let parts = begin.deref();
        let str_ = parts.first.p();
        let id = parts.second.p();
        if (*id).eq(p.index) {
            print_str(print_string(print_str(os, c"- ".p()), str_), c"\n".p());
        }
        begin.inc();
    }
    os
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<PrintRecgroupsWithSameId>>: op_shl(os: Self, p: Ptr<PrintRecgroupsWithSameId>) -> Self = print_print_recgroups_with_same_id);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizerTest {
    pub base_fixture: TestWithPlatform,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub enabled_features: WasmEnabledFeatures,
    pub base_instantiation_type: PerFuzzTestFixture,
}

rt::derives!(TypeCanonicalizerTest, base_fixture: TestWithPlatform);

impl TypeCanonicalizerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().m() =
            PerFuzzTestFixture::new();
        self.construct_base(TYPE_CANONICALIZER_TEST_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().construct_base(vtt.add(1));
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"TypeCanonicalizerTest".p());
        self.m().enabled_features = WasmEnabledFeatures::from_flags();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TypeCanonicalizerTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(TYPE_CANONICALIZER_TEST_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_instantiation_type)).cast::<PerFuzzTestFixture>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.zone.destroy();
        self.allocator.destroy();
        self.p().cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().destroy_base(vtt.add(1));
    }

    pub unsafe fn test_canonicalization_plain(p0: *mut Self, p1: *const vector<Module, allocator<Module>>) {
        (*p0).test_canonicalization(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn reset(&self) {
        get_type_canonicalizer().empty_storage_for_testing();
        self.zone.reset();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizerTestVtable {
    pub destroy: unsafe fn(*mut TypeCanonicalizerTest),
    pub delete: unsafe fn(*mut TypeCanonicalizerTest),
    pub set_up: unsafe fn(*mut TypeCanonicalizerTest),
    pub tear_down: unsafe fn(*mut TypeCanonicalizerTest),
    pub test_body: unsafe fn(*mut TypeCanonicalizerTest),
    pub setup: unsafe fn(*mut TypeCanonicalizerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPE_CANONICALIZER_TEST_VTABLE: rt::Const<(
    rt::VTableOf<TypeCanonicalizerTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(TypeCanonicalizerTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypeCanonicalizerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithPlatform>).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithPlatform>).tear_down() },
            test_body: |p0| unsafe { Ptr::new(p0 as *mut GoogleTestFixtureAdapter<TestWithPlatform>).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(TypeCanonicalizerTest, base_instantiation_type) as isize),
            -(offset_of!(TypeCanonicalizerTest, base_instantiation_type) as isize),
            -(offset_of!(TypeCanonicalizerTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(TypeCanonicalizerTest, base_instantiation_type) as isize),
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TypeCanonicalizerTest, base_instantiation_type))
                    .cast::<TypeCanonicalizerTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TypeCanonicalizerTest, base_instantiation_type))
                    .cast::<TypeCanonicalizerTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TypeCanonicalizerTest, base_instantiation_type))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(128).cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(128).cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().tear_down()
            },
        },
    },
));

static TYPE_CANONICALIZER_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithPlatform>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [128],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithPlatform> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTableOf {
        offsets: [-128, -128, -128],
        offset_to_top: -128,
        type_info: ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(128).cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(128).cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().destroy();
                rt::operator_delete(Ptr::new(p0 as *mut u8).sub(128).cast::<rt::c_void>());
            },
            set_up: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(128).cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().set_up()
            },
            tear_down: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(128).cast::<GoogleTestFixtureAdapter<TestWithPlatform>>().tear_down()
            },
        },
    },
));
pub static TYPE_CANONICALIZER_TEST_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(TYPE_CANONICALIZER_TEST_VTABLE)),
    Ptr::new(rt::table!(TYPE_CANONICALIZER_TEST_VTT_TABLES)),
    Ptr::new(rt::table!(TYPE_CANONICALIZER_TEST_VTT_TABLES, 1)),
    Ptr::new(rt::table!(TYPE_CANONICALIZER_TEST_VTABLE, 1)),
]);

// FuzzTest domain construction.

pub unsafe fn arbitrary_module(ret: Ptr<Domain<Module>>) {
    // absheaptype
    rt::object!(ElementOfImplGenericKind, abs_heap_type_domain = element_of_array_generic_kind(*ALL_GENERIC_KINDS.p()));
    // heaptype ::= absheaptype | typeidx
    rt::local!(heap_type_domain, VariantOfImplGenericKind);
    {
        rt::scoped!(ElementOfImplGenericKind, t = ElementOfImplGenericKind::new_copy(abs_heap_type_domain));
        rt::object!(InRangeImpl<u32>, t_2 = in_range::<u32>(0, MAX_INT as u32));
        variant_of_generic_kind_2(heap_type_domain, t.p(), t_2);
    }
    let _heap_type_domain = rt::guard(heap_type_domain);
    // reftype ::= ref null? heaptype
    // TODO(clemensb): Support shared types; the bit currently gets lost in
    // the module builder.
    // shared
    // nullability
    rt::local!(ref_type_domain, MapImplSharedFlag);
    {
        rt::object!(t = VariantOfImplGenericKind::construct_copy(heap_type_domain));
        rt::object!(ElementOfImpl<SharedFlag>, t_2 = just::<SharedFlag>(SharedFlag::new(false)));
        let mut t_3: [Nullability; 2] = [Nullability::Nullable, Nullability::NonNullable];
        rt::object!(
            ElementOfImpl<Nullability>,
            t_4 = element_of::<Nullability>(initializer_list::<Nullability>::of(t_3.p().raw()))
        );
        constructor_of_ref_type(ref_type_domain, t, t_2, t_4);
    }
    let _ref_type_domain = rt::guard(ref_type_domain);
    // numtype ::= i32 | i64 | f32 | f64
    // vectype ::= v128
    rt::local!(num_type_domain, AggregateOfImpl_2);
    {
        let mut t: [ValueType; 5] = [
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_S128.to_value_type(),
        ];
        rt::object!(
            ElementOfImpl<ValueType>,
            t_2 = element_of::<ValueType>(initializer_list::<ValueType>::of(t.p().raw()))
        );
        struct_of_num_type(num_type_domain, t_2);
    }
    let _num_type_domain = rt::guard(num_type_domain);
    // valtype ::= numtype | vectype | reftype
    rt::local!(val_type_domain, MapImplNumTypeVariant);
    {
        rt::object!(t = AggregateOfImpl_2::construct_copy(num_type_domain));
        rt::object!(t_2 = MapImplSharedFlag::construct_copy(ref_type_domain));
        rt::object!(VariantOfImplNumType, t_3 = variant_of_num_type_2(t, t_2));
        constructor_of(val_type_domain, t_3);
    }
    let _val_type_domain = rt::guard(val_type_domain);
    // resulttype ::= [vec(valtype)]
    rt::local!(result_type_domain, SequenceContainerOfImplConstructorOfClosureValType);
    {
        rt::object!(t = MapImplNumTypeVariant::construct_copy(val_type_domain));
        vector_of(result_type_domain, t);
    }
    let _result_type_domain = rt::guard(result_type_domain);
    // packedtype ::= i8 | i16
    rt::local!(packed_type_domain, MapImplNumType);
    {
        let mut t: [ValueType; 2] = [WASM_I8.to_value_type(), WASM_I16.to_value_type()];
        rt::object!(
            ElementOfImpl<ValueType>,
            t_2 = element_of::<ValueType>(initializer_list::<ValueType>::of(t.p().raw()))
        );
        rt::object!(AggregateOfImpl_2, t_3 = struct_of_num_type(t_2));
        constructor_of(packed_type_domain, t_3);
    }
    let _packed_type_domain = rt::guard(packed_type_domain);
    // storagetype ::= valtype | packedtype
    rt::local!(storage_type_domain, OneOfImplConstructorOfClosure);
    {
        rt::object!(t = MapImplNumTypeVariant::construct_copy(val_type_domain));
        rt::object!(t_2 = MapImplNumType::construct_copy(packed_type_domain));
        one_of_constructor_of_closure(storage_type_domain, t, t_2);
    }
    let _storage_type_domain = rt::guard(storage_type_domain);
    // fieldtype ::= mut storagetype
    rt::local!(field_type_domain, AggregateOfImplConstructorOfClosure);
    {
        rt::object!(t = OneOfImplConstructorOfClosure::construct_copy(storage_type_domain));
        rt::object!(ArbitraryImplBool, t_2 = arbitrary_bool());
        struct_of_2::<FieldType, _, _, TupleElementOfImplCorpusTypeVariantVariant, TupleConstructorOfClosureOneOfImpl>(
            field_type_domain,
            t,
            t_2,
        );
    }
    let _field_type_domain = rt::guard(field_type_domain);
    // structtype ::= fieldtype*
    rt::local!(struct_type_domain, AggregateOfImplFieldType);
    {
        rt::object!(t = AggregateOfImplConstructorOfClosure::construct_copy(field_type_domain));
        rt::object!(
            SequenceContainerOfImplFieldType,
            t_2 = vector_of::<
                AggregateOfImplConstructorOfClosure,
                FieldType,
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
                bool,
                optional_2<bool>,
            >(t)
        );
        struct_of::<
            StructType,
            _,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            TupleVector<SequenceContainerOfImplFieldType>,
        >(struct_type_domain, t_2);
    }
    let _struct_type_domain = rt::guard(struct_type_domain);
    // arraytype ::= fieldtype
    rt::local!(array_type_domain, AggregateOfImplYes);
    {
        rt::object!(t = AggregateOfImplConstructorOfClosure::construct_copy(field_type_domain));
        struct_of::<
            ArrayType,
            _,
            TupleElementOfImplCorpusTypeTuple,
            TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
        >(array_type_domain, t);
    }
    let _array_type_domain = rt::guard(array_type_domain);
    // functype ::= resulttype -> resulttype
    rt::local!(function_type_domain, AggregateOfImplValType);
    {
        rt::object!(t = SequenceContainerOfImplConstructorOfClosureValType::construct_copy(result_type_domain));
        rt::object!(t_2 = SequenceContainerOfImplConstructorOfClosureValType::construct_copy(result_type_domain));
        struct_of_function_type(function_type_domain, t, t_2);
    }
    let _function_type_domain = rt::guard(function_type_domain);
    // comptype ::= func functype | struct structtype | array arraytype
    rt::local!(comptype_domain, VariantOfImplFunctionType);
    {
        rt::object!(t = AggregateOfImplValType::construct_copy(function_type_domain));
        rt::object!(t_2 = AggregateOfImplFieldType::construct_copy(struct_type_domain));
        rt::object!(t_3 = AggregateOfImplYes::construct_copy(array_type_domain));
        variant_of_function_type(comptype_domain, t, t_2, t_3);
    }
    let _comptype_domain = rt::guard(comptype_domain);
    // subtype ::= sub final? typeidx* comptype
    // supertype
    rt::local!(subtype_domain, MapImplBoolArbitraryImpl);
    {
        rt::object!(t = VariantOfImplFunctionType::construct_copy(comptype_domain));
        rt::object!(ArbitraryImplBool, t_2 = arbitrary_bool());
        rt::object!(ElementOfImpl<u32>, t_3 = just::<u32>(NO_SUPER_TYPE.index));
        rt::object!(InRangeImpl<u32>, t_4 = in_range::<u32>(0, MAX_INT as u32));
        rt::object!(OneOfImplU32, t_5 = one_of_u32(t_3, t_4));
        constructor_of_sub_type(subtype_domain, t, t_2, t_5);
    }
    let _subtype_domain = rt::guard(subtype_domain);
    // rectype ::= rec subtype*
    // A single type declared outside any recursion group.
    // An actual recursion group of arbitrary size.
    rt::local!(recgroup_domain, OneOfImplRecursionGroup);
    {
        rt::object!(t = MapImplBoolArbitraryImpl::construct_copy(subtype_domain));
        rt::object!(
            SequenceContainerOfImplConstructorOfClosureSubType,
            t_2 = vector_of::<
                MapImplBoolArbitraryImpl,
                SubType,
                list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
                bool,
                optional_2<bool>,
            >(t)
        );
        rt::object!(
            t_3 = SequenceContainerOfImplConstructorOfClosureSubType::construct_copy(
                ContainerOfImplBaseSubType::with_size(&*t_2, 1)
            )
        );
        rt::object!(ElementOfImpl<bool, VectorBool>, t_4 = just_bool(true));
        rt::object!(
            AggregateOfImplSubType,
            t_5 = struct_of_2::<
                RecursionGroup,
                SequenceContainerOfImplConstructorOfClosureSubType,
                ElementOfImpl<bool, VectorBool>,
                TupleVariant,
                TupleSubTypeSequenceContainerOfImpl,
            >(t_3, t_4)
        );
        rt::object!(t_6 = MapImplBoolArbitraryImpl::construct_copy(subtype_domain));
        rt::object!(
            SequenceContainerOfImplConstructorOfClosureSubType,
            t_7 = vector_of::<
                MapImplBoolArbitraryImpl,
                SubType,
                list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
                bool,
                optional_2<bool>,
            >(t_6)
        );
        rt::object!(ElementOfImpl<bool, VectorBool>, t_8 = just_bool(false));
        rt::object!(
            AggregateOfImplSubType,
            t_9 = struct_of_2::<
                RecursionGroup,
                SequenceContainerOfImplConstructorOfClosureSubType,
                ElementOfImpl<bool, VectorBool>,
                TupleVariant,
                TupleSubTypeSequenceContainerOfImpl,
            >(t_7, t_8)
        );
        one_of_recursion_group(recgroup_domain, t_5, t_9);
    }
    let _recgroup_domain = rt::guard(recgroup_domain);
    rt::local!(module_domain, AggregateOfImplRecursionGroup);
    {
        rt::object!(t = OneOfImplRecursionGroup::construct_copy(recgroup_domain));
        rt::object!(
            SequenceContainerOfImplRecursionGroup,
            t_2 = vector_of::<
                OneOfImplRecursionGroup,
                RecursionGroup,
                list<VariantVariant, allocator<VariantVariant>>,
                bool,
                optional_2<bool>,
            >(t)
        );
        struct_of::<
            Module,
            _,
            TupleList<list<VariantVariant, allocator<VariantVariant>>>,
            TupleVector<SequenceContainerOfImplRecursionGroup>,
        >(module_domain, t_2);
    }
    let _module_domain = rt::guard(module_domain);
    *ret.m() = Domain::new::<AggregateOfImplRecursionGroup, TupleList<list<VariantVariant, allocator<VariantVariant>>>>(
        module_domain.cast(),
    );
}

impl TypeCanonicalizerTest {
    // Fuzz tests.

    pub unsafe fn test_canonicalization(&self, test_modules: Ptr<vector<Module, allocator<Module>>>) {
        // For each test, reset the type canonicalizer such that individual inputs are
        // independent of each other.
        self.reset();
        // Keep a map of all recgroups in all modules to check that canonicalization
        // works as expected. The key is a text representation of the respective type
        // or recursion group; we expect same text to mean identical group.
        rt::object!(canonical_types = MapCanonicalTypeIndex::construct());
        // Also remember all seen canonical type IDs so we can check that we don't
        // accidentally canonicalize different types to the same index.
        rt::scoped!(UnorderedSetCanonicalTypeIndex, seen_canonical_indexes = UnorderedSetCanonicalTypeIndex::new());
        // Note: We make a copy of the module here intentionally. We need to modify
        // the internal representation to fix up ref type indexes but Fuzztest is
        // handing us a const reference only.
        let begin = test_modules.begin();
        let end = test_modules.end();
        while !eq_wrap_iter(begin, end) {
            {
                rt::scoped!(Module, test_module = Module::new_copy(begin.deref()));
                // The `canonical_indexes` vector will be populated when processing the
                // individual rec groups. It contains the canonical IDs of all previously
                // processed types.
                // Note: This vector is pretty identical to
                // `WasmModule::isorecursive_canonical_type_ids`, but
                // 1) it's filled rec-group by rec-group, and
                // 2) we want to avoid relying on `WasmModule` internals.
                rt::scoped!(vector<u32, allocator<u32>>, canonical_indexes = vector::<u32, allocator<u32>>::new());
                // After module generation by the fuzzer, fix up ref types and supertypes
                // to restrict indexes to the valid index space and ensure valid subtyping.
                test_module.fixup();
                rt::object!(builder = WasmModuleBuilder::construct(self.zone.p()));
                test_module.build_types(self.zone.p(), builder);
                let mut buffer = ZoneBuffer::new(self.zone.p(), ZoneBuffer::INITIAL_SIZE);
                builder.write_to(buffer.p());
                let mut detected_features = WasmDetectedFeatures::new();
                let validate_module = true;
                rt::object!(
                    Result<shared_ptr<WasmModule>>,
                    result = decode_wasm_module(
                        self.enabled_features,
                        crate::src::base::vector::vector_of(buffer.p()).to_vector(),
                        validate_module,
                        detected_features.p()
                    )
                );
                // If this fails due to too many types, we need to constrain vector sizes in
                // the fuzzer domains.
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(result.ok()),
                            expected_result: true
                        }
                    );
                    if !gtest_are_.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            let a = t.shl_string(result.error().message());
                            let a_2 = string_view::of(c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc");
                            rt::object!(
                                string,
                                t_2 = get_bool_assertion_failure_message(
                                    gtest_are_.assertion_result.p(),
                                    c"result.ok()".p(),
                                    c"false".p(),
                                    c"true".p()
                                )
                            );
                            rt::object!(
                                t_3 = AssertHelper::construct_string_view(
                                    TestPartResultType::FatalFailure,
                                    a_2,
                                    801,
                                    t_2.to_basic_string_view()
                                )
                            );
                            t_3.assign(a);
                        }
                        return;
                    }
                }
                rt::scoped!(shared_ptr<WasmModule>, module = shared_ptr::new_move(result.value_move()));
                let mut total_types: usize = 0;
                for rec_group in rt::each(test_module.rec_groups.begin_mut().__i, test_module.rec_groups.end_mut().__i)
                {
                    total_types = total_types.wrapping_add(rec_group.types.size());
                }
                assert_eq!(
                    Ptr::to(&mut module.types.size()),
                    total_types.p(),
                    usize,
                    usize,
                    c"module->types.size()",
                    c"total_types",
                    c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc",
                    807
                );
                let mut num_previous_types: usize = 0;
                for rec_group in rt::each(test_module.rec_groups.begin_mut().__i, test_module.rec_groups.end_mut().__i)
                {
                    // Skip empty recursion groups; they do not get a canonical ID assigned,
                    // so we cannot check anything for them (except that they do not confuse
                    // canonicalization of surrounding types or groups).
                    if rec_group.types.empty() {
                        continue;
                    }
                    // DCHECK_EQ(seen_canonical_indexes.size(), canonical_types.size());
                    // DCHECK_EQ(num_previous_types, canonical_indexes.size());
                    rec_group.canonicalize_indexes(canonical_indexes.p());
                    // The total number of types must be within V8_MAX_WASM_TYPES.
                    {
                        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_u32_usize(c"kMaxUInt32".p(), c"num_previous_types".p(), MAX_UINT32_STATIC.p(), num_previous_types.p()));
                        if !gtest_ar.to_bool() {
                            {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::FatalFailure,
                                        c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".p(),
                                        821,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                            return;
                        }
                    }
                    let first_type_id =
                        ModuleTypeIndex { base: TypeIndex { index: checked_cast_u32_usize(num_previous_types) } };
                    num_previous_types = num_previous_types.wrapping_add(rec_group.types.size());
                    let mut first_canonical_id = module.canonical_type_id(first_type_id);
                    let mut i: u32 = 1;
                    while (i as usize) < rec_group.types.size() {
                        {
                            // Canonical IDs are consecutive within the recursion group.
                            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<CanonicalTypeIndex, CanonicalTypeIndex, ()>(c"CanonicalTypeIndex{first_canonical_id.index + i}".p(), c"module->canonical_type_id( ModuleTypeIndex{first_type_id.index + i})".p(), Ptr::to(&mut CanonicalTypeIndex { base: TypeIndex { index: first_canonical_id.index.wrapping_add(i) } }), Ptr::to(&mut module.canonical_type_id(ModuleTypeIndex { base: TypeIndex { index: first_type_id.index.wrapping_add(i) } }))));
                            if !gtest_ar.to_bool() {
                                {
                                    rt::object!(t = Message::construct());
                                    rt::object!(
                                        t_2 = AssertHelper::construct(
                                            TestPartResultType::FatalFailure,
                                            c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".p(),
                                            832,
                                            gtest_ar.failure_message()
                                        )
                                    );
                                    t_2.assign(t);
                                }
                                return;
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    let mut i: u32 = 0;
                    while (i as usize) < rec_group.types.size() {
                        let canonical_id =
                            CanonicalTypeIndex { base: TypeIndex { index: first_canonical_id.index.wrapping_add(i) } };
                        // This canonical ID can be used by successive recgroups.
                        canonical_indexes.push_back_copy(canonical_id.index);
                        // Verify that the canonicalized subtype is recognized as a heap subtype
                        // of its canonical supertype (and not vice versa).
                        let subtype = rec_group.types.index_mut(i as usize);
                        if subtype.supertype != NO_SUPER_TYPE.index {
                            let canonical_supertype = CanonicalTypeIndex {
                                base: TypeIndex {
                                    index: if subtype.supertype_in_recgroup.has_value() {
                                        first_canonical_id.index.wrapping_add(*subtype.supertype_in_recgroup.value())
                                    } else {
                                        subtype.supertype
                                    },
                                },
                            };
                            assert_true!(
                                get_type_canonicalizer().is_heap_subtype(canonical_id, canonical_supertype),
                                c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc",
                                c"GetTypeCanonicalizer()->IsHeapSubtype( canonical_id, canonical_supertype)",
                                849
                            );
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(
                                        get_type_canonicalizer().is_heap_subtype(canonical_supertype, canonical_id)
                                    ),
                                    expected_result: false
                                }
                            );
                            if !gtest_are_.to_bool() {
                                {
                                    rt::object!(t = Message::construct());
                                    let a =
                                        string_view::of(c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc");
                                    rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"GetTypeCanonicalizer()->IsHeapSubtype( canonical_supertype, canonical_id)".p(), c"true".p(), c"false".p()));
                                    rt::object!(
                                        t_3 = AssertHelper::construct_string_view(
                                            TestPartResultType::FatalFailure,
                                            a,
                                            851,
                                            t_2.to_basic_string_view()
                                        )
                                    );
                                    t_3.assign(t);
                                }
                                return;
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    let mut recgroup_str = rt::room!(string);
                    {
                        rt::object!(t = ostringstream::construct());
                        shl_4(t, rec_group).str_move(recgroup_str.p());
                    }
                    let _recgroup_str = rt::guard(recgroup_str.p());
                    let pair { first: it, second: added } = {
                        rt::object!(pair<string, CanonicalTypeIndex>, t = make_pair_2::<Ptr<string>, Ptr<CanonicalTypeIndex>, string, CanonicalTypeIndex, Ptr<string>>(recgroup_str.p(), first_canonical_id.p()));
                        canonical_types.insert_pair(t)
                    };
                    if added {
                        // If this is a new recgroup, check that it gets a unique canonical ID
                        // (we do not accidentally canonicalize different types).
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(
                                    seen_canonical_indexes.insert_copy(first_canonical_id.p()).second
                                ),
                                expected_result: true
                            }
                        );
                        if !gtest_are_.to_bool() {
                            {
                                rt::temp!(t_2, Message);
                                let mut t_3 = rt::room!(PrintRecgroupsWithSameId);
                                t_2.p().construct();
                                let a = t_2
                                    .live()
                                    .shl_i8_array::<52>(Ptr::new(rt::literal(
                                        b"A new type should get a new canonical ID assigned.\n\0",
                                    )))
                                    .shl_i8_array::<29>(Ptr::new(rt::literal(b"Recgroups with the same ID (\0")))
                                    .shl_canonical_type_index(first_canonical_id)
                                    .shl_i8_array::<4>(Ptr::new(rt::literal(b"):\n\0")))
                                    .shl_2::<Ptr<PrintRecgroupsWithSameId>>({
                                        t_3 = PrintRecgroupsWithSameId { canonical_types, index: first_canonical_id };
                                        t_3.p()
                                    });
                                let a_2 =
                                    string_view::of(c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc");
                                rt::object!(
                                    string,
                                    t_4 = get_bool_assertion_failure_message(
                                        gtest_are_.assertion_result.p(),
                                        c"seen_canonical_indexes.insert(first_canonical_id).second".p(),
                                        c"false".p(),
                                        c"true".p()
                                    )
                                );
                                rt::object!(
                                    t_5 = AssertHelper::construct_string_view(
                                        TestPartResultType::FatalFailure,
                                        a_2,
                                        860,
                                        t_4.to_basic_string_view()
                                    )
                                );
                                t_5.assign(a);
                            }
                            return;
                        }
                    } else {
                        // If this recgroup equals an existing one, we should get the same
                        // canonical ID.
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<CanonicalTypeIndex, CanonicalTypeIndex, ()>(c"it->second".p(), c"first_canonical_id".p(), it.arrow().second.p(), first_canonical_id.p()));
                        if !gtest_ar.to_bool() {
                            {
                                rt::object!(t_2 = Message::construct());
                                let a = t_2
                                    .shl_i8_array::<47>(Ptr::new(rt::literal(
                                        b"Identical recgroups should get canonicalized:\n\0",
                                    )))
                                    .shl_string(recgroup_str.p());
                                rt::object!(
                                    t_3 = AssertHelper::construct(
                                        TestPartResultType::FatalFailure,
                                        c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".p(),
                                        868,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_3.assign(a);
                            }
                            return;
                        }
                    }
                }
            }
            begin.inc();
        }
    }
}

pub static FUZZTEST_REG_TYPE_CANONICALIZER_TEST_TEST_CANONICALIZATION: rt::Global<RegistrationToken> =
    rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_type_canonicalizer_test_test_canonicalization() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        rt::temp!(t_2, RegistrationModule);
        rt::temp!(t_4, Domain<Module>);
        rt::temp!(t_3, SequenceContainerOfImplModule);
        rt::temp!(t_7, Registration<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModule>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_module({
            *t.p().m() = string::with_value(c"TypeCanonicalizerTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_5.p().m() = string::with_value(c"TestCanonicalization".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_5.live();
            *t_6.p().m() = string::with_value(c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration_with_fixture::<TypeCanonicalizerTest, DefaultRegistrationBase1<vector<Module, allocator<Module>>>>(t_2.p(), a, a_2, t_6.live(), 876, rt::MemberFn::new(TypeCanonicalizerTest::test_canonicalization_plain as unsafe fn(*mut TypeCanonicalizerTest, *const vector<Module, allocator<Module>>)));
            t_2.live().with_domains_move::<SequenceContainerOfImplModule, TupleModule, TupleList<list<CopyableAny, allocator<CopyableAny>>>, TupleVector<SequenceContainerOfImplModule>>(t_7.p(), {
                arbitrary_module(t_4.p());
                vector_of::<Domain<Module>, Module, list<CopyableAny, allocator<CopyableAny>>, bool, optional_2<bool>>(t_3.p(), t_4.live());
                t_3.live()
            });
            t_7.live()
        })
    };
}
