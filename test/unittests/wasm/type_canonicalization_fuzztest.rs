// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/type-canonicalization-fuzztest.cc

use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::list::list;
use crate::lib::map::{
    MapCanonicalTypeIndex, MapConstIteratorCanonicalTypeIndex, MapIteratorCanonicalTypeIndex, ne_tree_const_iterator,
};
use crate::lib::memory::{Delete, allocator, shared_ptr};
use crate::lib::optional::{OptionalDestructBaseTrue, optional};
use crate::lib::ostream::{ostream, print_str, print_string, shl_4};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeCanonicalTypeIndex;
use crate::lib::tuple::{TupleAggregateOfImpl, TupleElementOfImplCorpusTypeVariantList, TupleList, TupleVector};
use crate::lib::type_traits::{CallWithAlt, CallWithArgsAndArgs};
use crate::lib::unordered_set::UnorderedSetCanonicalTypeIndex;
use crate::lib::utility::{make_pair_string_ref, pair};
use crate::lib::variant::{
    AccessBase, CopyAssignmentArrayType, GetAlt, UnionGenericKind, VariantNumType, VariantVariant, __impl, __traits_2,
    get_3, get_if_2, get_if_mut_2, get_mut_2, get_mut_4, get_variant, holds_alternative, variant_2, variant_3, visit,
    visit_function_type, visit_val_type,
};
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::string_format::PrintArrayType;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{Vector, vector_of_ref};
use crate::src::codegen::signature::{FunctionSig, SignatureBuilder};
use crate::src::common::globals::{MAX_INT, MAX_UINT32_STATIC};
use crate::src::compiler::operator::PrintOpcode;
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_8};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::utils::ostreams::{PrintIteratorRange, print_collection, print_field_type};
use crate::src::wasm::{struct_types, value_type};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::function_body_decoder::check_hardware_supports_simd;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, Exactness, GenericKind, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, Nullability, TypeIndex,
    ValueType, ValueTypeBase, WASM_F32, WASM_F64, WASM_I16, WASM_I32, WASM_I64, WASM_I8, WASM_S128, generic_kind,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::V8_MAX_RTT_SUBTYPING_DEPTH;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule};
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::src::wasm::wasm_subtyping::is_heap_subtype_of;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::tuple::{
    TupleConstructorOfClosureOneOfImpl, TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleModule, TupleSubTypeSequenceContainerOfImpl, TupleVariant,
};
use crate::test_::unittests::copies::lib::variant::{
    get_if_mut_u32, get_if_u32, visit_ref_type_kind_closure, visit_value_type_closure,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary_bool, constructor_of_function_type, constructor_of_generic_kind,
    constructor_of_num_type_aggregate_of_impl, constructor_of_num_type_variant, just_bool, one_of_u32,
    struct_of_function_type, struct_of_num_type, variant_of_function_type, variant_of_generic_kind_2,
    variant_of_num_type_2,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplGenericKind;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplRecursionGroup, OneOfImplU32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_u32_usize;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    element_of, element_of_2, element_of_array, in_range, just, just_2, one_of, struct_of, struct_of_2, vector_of,
    vector_of_domain,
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBaseModule;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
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
    AssertHelper, EqHelper, Test, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::offset_of;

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
pub unsafe fn print_array_type<T: Copy>(os: *mut ostream, t: *const T) -> *mut ostream
where
    T: Print,
{
    <T as Print>::print(t, os);
    os
}

pub trait Print: Sized {
    unsafe fn print(this: *const Self, os: *mut ostream);
}

rt::forward!(*mut ostream as PrintArrayType<*const ArrayType, ArrayType>: print_array_type(os: Self, t: *const ArrayType) -> Self = print_array_type::<ArrayType>);
rt::forward!(*mut ostream as PrintArrayType<*const FieldType, FieldType>: print_array_type(os: Self, t: *const FieldType) -> Self = print_array_type::<FieldType>);
rt::forward!(*mut ostream as PrintArrayType<*const FunctionType, FunctionType>: print_array_type(os: Self, t: *const FunctionType) -> Self = print_array_type::<FunctionType>);
rt::forward!(*mut ostream as PrintArrayType<*const NumType, NumType>: print_array_type(os: Self, t: *const NumType) -> Self = print_array_type::<NumType>);
rt::forward!(*mut ostream as PrintArrayType<*const RecursionGroup, RecursionGroup>: print_array_type(os: Self, t: *const RecursionGroup) -> Self = print_array_type::<RecursionGroup>);
rt::forward!(*mut ostream as PrintArrayType<*const RefType, RefType>: print_array_type(os: Self, t: *const RefType) -> Self = print_array_type::<RefType>);
rt::forward!(*mut ostream as PrintArrayType<*const StructType, StructType>: print_array_type(os: Self, t: *const StructType) -> Self = print_array_type::<StructType>);
rt::forward!(*mut ostream as PrintArrayType<*const SubType, SubType>: print_array_type(os: Self, t: *const SubType) -> Self = print_array_type::<SubType>);
rt::forward!(*mut ostream as PrintArrayType<*const ValType, ValType>: print_array_type(os: Self, t: *const ValType) -> Self = print_array_type::<ValType>);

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
    /// `CanonicalizeIndexes` will replace the index by a canonical index if it
    /// references a type from an earlier recgroup (i.e. if `index_in_recgroup` is
    /// not set).
    pub heap_type: variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>,
    pub shared: SharedFlag,
    pub nullable: Nullability,
    /// `ref_type_kind` and `index_in_recgroup` will be set by `fixup_ref_type` for
    /// indexed heap types.
    pub ref_type_kind: value_type::RefTypeKind,
    pub index_in_recgroup: optional<u32>,
}

impl RefType {
    /// Construction only passes the first three fields.
    #[inline]
    pub unsafe fn new(
        heap_type: variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>,
        shared: SharedFlag,
        nullable: Nullability,
    ) -> Self {
        Self {
            heap_type,
            shared,
            nullable,
            ref_type_kind: value_type::RefTypeKind::Other,
            index_in_recgroup: optional::<u32>::new_2(),
        }
    }

    #[inline]
    pub unsafe fn fixup_ref_type(
        this: *mut Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        recgroup_start: u32,
    ) {
        let index = get_if_mut_u32(&raw mut (*this).heap_type);
        if index.is_null() {
            // Abstract heap types never have a `RefTypeKind` or recgroup offset.
            return;
        }
        // Restrict the index to anything until the end of the current rec group.
        *index = rt::rem(
            *index,
            checked_cast_u32_usize(vector::<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>::size(
                available_ref_types,
            )),
        );
        // Populate the ref type kind, which is encoded in the `ValueType` returned
        // by `value_type()`.
        (*this).ref_type_kind = *vector::<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>::index(
            available_ref_types,
            *index as usize,
        );
        if *index >= recgroup_start {
            (*this).index_in_recgroup = optional::<u32>::from_v((*index).wrapping_sub(recgroup_start));
        } else {
            // `this` may have been copied from a supertype in an earlier recgroup;
            // clear any inherited intra-recgroup offset.
            OptionalDestructBaseTrue::<u32>::reset(&raw mut (*this).index_in_recgroup.base.base.base.base.base.base);
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) {
        if (*this).index_in_recgroup.base.base.base.base.base.has_value() {
            return;
        }
        let index = get_if_mut_u32(&raw mut (*this).heap_type);
        if !index.is_null() {
            // Update the index to the canonical index from a previous recgroup.
            *index = *vector::<u32, allocator<u32>>::index(canonical_indexes, *index as usize);
        }
    }

    #[inline]
    pub unsafe fn value_type(this: *const Self) -> ValueType {
        let index = get_if_u32(&raw const (*this).heap_type);
        if !index.is_null() {
            return ValueType::ref_maybe_null_module_type_index(
                ModuleTypeIndex { base: TypeIndex { index: *index } },
                (*this).nullable,
                (*this).shared,
                (*this).ref_type_kind,
            );
        }
        ValueType::generic(
            *get_variant::<__traits_2<GenericKind, u32>, UnionGenericKind, GenericKind, 0>(
                &raw const (*this).heap_type,
            ),
            (*this).nullable,
            (*this).shared,
        )
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        if !matches!((*this).nullable, Nullability::NonNullable) {
            print_str(os, c"null ".as_ptr());
        }
        if *SharedFlag::to_bool(&raw const (*this).shared) {
            print_str(os, c"shared ".as_ptr());
        }
        if (*this).index_in_recgroup.base.base.base.base.base.has_value() {
            ostream::shl_u32(
                print_str(os, c"recref ".as_ptr()),
                *optional::<u32>::value(&raw const (*this).index_in_recgroup),
            );
        } else {
            let index = get_if_u32(&raw const (*this).heap_type);
            if !index.is_null() {
                ostream::shl_u32(print_str(os, c"ref ".as_ptr()), *index);
            } else {
                {
                    let mut t = rt::room!(ValueType);
                    rt::temp!(t_2, string);
                    print_string(print_str(os, c"ref ".as_ptr()), {
                        ValueTypeBase::generic_heaptype_name(t_2.p(), {
                            t = Self::value_type(this);
                            &raw const t.base
                        });
                        t_2.live()
                    });
                }
            }
        }
    }
}

rt::forward!(RefType as Print: print(this: *const Self, os: *mut ostream) = Self::print);

/// `numtype` or `vectype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumType {
    pub type_: ValueType,
}

impl NumType {
    #[inline]
    pub unsafe fn fixup(this: *mut Self) {
        // Fall back to `i32` if the host CPU does not support SIMD, as the module
        // decoder rejects `v128` without hardware SIMD support.
        if WASM_S128.eq((*this).type_) && !check_hardware_supports_simd() {
            (*this).type_ = WASM_I32.to_value_type();
        }
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        {
            rt::temp!(t, string);
            ValueTypeBase::name(t.p(), &raw const (*this).type_.base);
            print_string(os, t.live());
        }
    }

    #[inline]
    pub unsafe fn value_type(self) -> ValueType { self.type_ }
}

rt::forward!(NumType as Print: print(this: *const Self, os: *mut ostream) = Self::print);

/// `valtype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValType {
    pub base: VariantNumType,
}

impl ValType {
    #[inline]
    pub unsafe fn new(v: VariantNumType) -> Self { Self { base: v } }

    #[inline]
    pub unsafe fn fixup_ref_type(
        this: *mut Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        recgroup_start: u32,
    ) {
        let ref_type = get_if_mut_2::<VariantNumType, RefType, 1>(this as *mut VariantNumType);
        if !ref_type.is_null() {
            RefType::fixup_ref_type(ref_type, available_ref_types, recgroup_start);
        } else {
            NumType::fixup(get_mut_2::<VariantNumType, NumType, 0, (), ()>(this as *mut VariantNumType));
        }
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        super_val: *const Self,
        variance: Variance,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *const vector<*const SubType, allocator<*const SubType>>,
    ) {
        let super_ref = get_if_2::<VariantNumType, RefType, 1>(super_val as *const VariantNumType);
        let sub_ref = get_if_mut_2::<VariantNumType, RefType, 1>(this as *mut VariantNumType);
        if !super_ref.is_null() && !sub_ref.is_null() && !matches!(variance, Variance::Invariant) {
            RefType::adapt_to_supertype(sub_ref, super_ref, variance, available_ref_types, previous_types);
            return;
        }
        // Numeric types and invariant positions must match the supertype's value
        // type; also fall back to copying if only one of the two is a `RefType`.
        *this = *super_val;
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) {
        let ref_type = get_if_mut_2::<VariantNumType, RefType, 1>(this as *mut VariantNumType);
        if !ref_type.is_null() {
            RefType::canonicalize_indexes(ref_type, canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn value_type(this: *const Self) -> ValueType {
        visit_value_type_closure(&mut ValueTypeClosure { _empty: 0 }, this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTypeClosure {
    pub _empty: u8,
}

impl ValueTypeClosure {
    #[inline]
    pub unsafe fn call_num_type(this: *const Self, t: NumType) -> ValueType { t.value_type() }

    #[inline]
    pub unsafe fn call_ref_type(this: *const Self, t: *const RefType) -> ValueType { RefType::value_type(t) }
}

impl ValType {
    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        visit_val_type::<ValTypePrintClosure>(&mut ValTypePrintClosure { os }, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValTypePrintClosure {
    pub os: *mut ostream,
}

impl ValTypePrintClosure {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(this: *const Self, t: *const t_auto)
    where
        t_auto: Print,
    {
        <t_auto as Print>::print(t, (*this).os);
    }
}

rt::forward!(ValueTypeClosure as CallWithArgsAndArgs<NumType, ValueType, NumType, (), 0, 0, 0>: call(this: *const Self, t: NumType) -> ValueType = Self::call_num_type);
rt::forward!(ValueTypeClosure as CallWithArgsAndArgs<*const RefType, ValueType, RefType, (), 0, 0, 0>: call(this: *const Self, t: *const RefType) -> ValueType = Self::call_ref_type);
rt::forward!(ValType as Print: print(this: *const Self, os: *mut ostream) = Self::print);

impl<t_auto: Copy> CallWithAlt<*const t_auto, t_auto, 0, (), 0, 0> for ValTypePrintClosure
where
    t_auto: Print,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *const t_auto) { ValTypePrintClosure::call::<t_auto>(this, t) }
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
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).val_type = (*other).val_type;
        (*this).mutability = (*other).mutability;
        this
    }
}

rt::forward!(FieldType as AssignMove<*mut FieldType, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

impl FieldType {
    #[inline]
    pub unsafe fn fixup_ref_type(
        this: *mut Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        recgroup_start: u32,
    ) {
        ValType::fixup_ref_type(&raw mut (*this).val_type, available_ref_types, recgroup_start);
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        super_field: *const Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *const vector<*const SubType, allocator<*const SubType>>,
    ) {
        (*this).mutability = (*super_field).mutability;
        // Mutable fields are invariant; immutable fields are covariant.
        let variance: Variance = if (*this).mutability { Variance::Invariant } else { Variance::Covariant };
        ValType::adapt_to_supertype(
            &raw mut (*this).val_type,
            &raw const (*super_field).val_type,
            variance,
            available_ref_types,
            previous_types,
        );
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) {
        ValType::canonicalize_indexes(&raw mut (*this).val_type, canonical_indexes);
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        print_str(os, if (*this).mutability { c"mut ".as_ptr() } else { rt::EMPTY.as_ptr() });
        visit_val_type::<FieldTypePrintClosure>(&mut FieldTypePrintClosure { os }, &raw const (*this).val_type);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypePrintClosure {
    pub os: *mut ostream,
}

impl FieldTypePrintClosure {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(this: *const Self, t: *const t_auto)
    where
        t_auto: Print,
    {
        print_array_type::<t_auto>((*this).os, t);
    }
}

rt::forward!(FieldType as Print: print(this: *const Self, os: *mut ostream) = Self::print);

impl<t_auto: Copy> CallWithAlt<*const t_auto, t_auto, 0, (), 0, 0> for FieldTypePrintClosure
where
    t_auto: Print,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *const t_auto) { FieldTypePrintClosure::call::<t_auto>(this, t) }
}

/// `structtype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructType {
    pub field_types: vector<FieldType, allocator<FieldType>>,
}

impl StructType {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            field_types: vector::<FieldType, allocator<FieldType>>::new_copy_vector_3::<29>(
                &raw const (*other).field_types,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { field_types: vector::<FieldType, allocator<FieldType>>::new_move(&raw mut (*other).field_types) }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        vector::<FieldType, allocator<FieldType>>::assign_move(
            &raw mut (*this).field_types,
            &raw mut (*other).field_types,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<FieldType, allocator<FieldType>>::destroy(&raw mut (*this).field_types);
    }
}

rt::forward!(StructType as NewWithZone<*const StructType, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(StructType as NewWithZone<*mut StructType, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(StructType as AssignMove<*mut StructType, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(StructType as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl StructType {
    #[inline]
    pub unsafe fn fixup_ref_types(
        this: *mut Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        recgroup_start: u32,
    ) {
        for field_type in rt::each(
            vector::<FieldType, allocator<FieldType>>::begin_mut(&raw mut (*this).field_types).__i,
            vector::<FieldType, allocator<FieldType>>::end_mut(&raw mut (*this).field_types).__i,
        ) {
            FieldType::fixup_ref_type(field_type, available_ref_types, recgroup_start);
        }
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *const vector<*const SubType, allocator<*const SubType>>,
    ) {
        // Struct subtyping allows depth subtyping on existing fields and width
        // subtyping by appending extra fields (which remain at the end of
        // `field_types` if `field_types.size() > supertype.field_types.size()`).
        let generated_fields = vector::<FieldType, allocator<FieldType>>::size(&raw const (*this).field_types)
            .min(vector::<FieldType, allocator<FieldType>>::size(&raw const (*supertype).field_types));
        for i in 0..generated_fields {
            FieldType::adapt_to_supertype(
                vector::<FieldType, allocator<FieldType>>::index_mut(&raw mut (*this).field_types, i),
                vector::<FieldType, allocator<FieldType>>::index(&raw const (*supertype).field_types, i),
                available_ref_types,
                previous_types,
            );
        }
        if vector::<FieldType, allocator<FieldType>>::size(&raw const (*this).field_types)
            < vector::<FieldType, allocator<FieldType>>::size(&raw const (*supertype).field_types)
        {
            vector::<FieldType, allocator<FieldType>>::insert_copy_with_last_field_type(
                &raw mut (*this).field_types,
                __wrap_iter::<*const FieldType>::from_ptr(vector::<FieldType, allocator<FieldType>>::end_mut(
                    &raw mut (*this).field_types,
                )),
                vector::<FieldType, allocator<FieldType>>::begin(&raw const (*supertype).field_types)
                    .add(generated_fields as isize),
                vector::<FieldType, allocator<FieldType>>::end(&raw const (*supertype).field_types),
            );
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) {
        for field_type in rt::each(
            vector::<FieldType, allocator<FieldType>>::begin_mut(&raw mut (*this).field_types).__i,
            vector::<FieldType, allocator<FieldType>>::end_mut(&raw mut (*this).field_types).__i,
        ) {
            FieldType::canonicalize_indexes(field_type, canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn ref_type_kind() -> value_type::RefTypeKind { value_type::RefTypeKind::Struct }

    #[inline]
    pub unsafe fn build_type(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        // If this fails, we need to constrain vector sizes in the fuzzer domains.
        let field_count = vector::<FieldType, allocator<FieldType>>::size(&raw const (*this).field_types) as u32;
        // Offsets are not used and never accessed, hence we can pass nullptr.
        let no_offsets: *mut u32 = std::ptr::null_mut::<u32>();
        let reps = Zone::allocate_array::<ValueType>(zone, field_count as usize);
        let mutabilities = Zone::allocate_array_2::<bool>(zone, field_count as usize);
        for i in 0..field_count {
            *reps.offset(i as isize) = ValType::value_type(
                &raw const (*vector::<FieldType, allocator<FieldType>>::index(
                    &raw const (*this).field_types,
                    i as usize,
                ))
                .val_type,
            );
            *mutabilities.offset(i as isize) =
                (*vector::<FieldType, allocator<FieldType>>::index(&raw const (*this).field_types, i as usize))
                    .mutability;
        }
        let is_descriptor = false; // TODO(403372470): Add support.
        // TODO(42204563): Add support for SharedFlag{true}.
        WasmModuleBuilder::add_struct_type(
            builder,
            Zone::make::<struct_types::StructType>(
                zone,
                struct_types::StructType::new(
                    field_count,
                    no_offsets,
                    reps,
                    mutabilities,
                    is_descriptor,
                    SharedFlag::new(false),
                ),
            ),
            is_final,
            supertype,
        );
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        print_str(
            print_field_type::<FieldType>(
                print_str(os, c"struct(".as_ptr()),
                PrintIteratorRange::<__wrap_iter<*const FieldType>>::without_brackets(&mut print_collection::<
                    *const vector<FieldType, allocator<FieldType>>,
                    __wrap_iter<*const FieldType>,
                    vector<FieldType, allocator<FieldType>>,
                >(
                    &raw const (*this).field_types,
                )),
            ),
            c")".as_ptr(),
        );
    }
}

impl rt::Destroy for StructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut StructType) { StructType::destroy(this) }
}

rt::forward!(StructType as FixupRefTypes: fixup_ref_types(this: *mut Self, available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>, recgroup_start: u32) = Self::fixup_ref_types);
rt::forward!(StructType as AdaptToSupertype: adapt_to_supertype(this: *mut Self, supertype: *const Self, available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>, previous_types: *const vector<*const SubType, allocator<*const SubType>>) = Self::adapt_to_supertype);
rt::forward!(StructType as CanonicalizeIndexes: canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) = Self::canonicalize_indexes);
rt::forward!(StructType as RefTypeKind: ref_type_kind() -> value_type::RefTypeKind = Self::ref_type_kind);
rt::forward!(StructType as BuildType: build_type(this: *const Self, zone: *mut Zone, builder: *mut WasmModuleBuilder, is_final: bool, supertype: ModuleTypeIndex) = Self::build_type);
rt::forward!(StructType as Print: print(this: *const Self, os: *mut ostream) = Self::print);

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
        this: *mut Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        recgroup_start: u32,
    ) {
        ValType::fixup_ref_type(&raw mut (*this).field_type.val_type, available_ref_types, recgroup_start);
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *const vector<*const SubType, allocator<*const SubType>>,
    ) {
        FieldType::adapt_to_supertype(
            &raw mut (*this).field_type,
            &raw const (*supertype).field_type,
            available_ref_types,
            previous_types,
        );
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) {
        ValType::canonicalize_indexes(&raw mut (*this).field_type.val_type, canonical_indexes);
    }

    #[inline]
    pub unsafe fn build_type(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        WasmModuleBuilder::add_array_type(
            builder,
            Zone::make::<struct_types::ArrayType>(
                zone,
                struct_types::ArrayType::new(
                    ValType::value_type(&raw const (*this).field_type.val_type),
                    (*this).field_type.mutability,
                    SharedFlag::new(false),
                ),
            ),
            is_final,
            supertype,
        );
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        print_str(
            print_array_type::<FieldType>(print_str(os, c"array(".as_ptr()), &raw const (*this).field_type),
            c")".as_ptr(),
        );
    }
}

rt::forward!(ArrayType as RefTypeKind: ref_type_kind() -> value_type::RefTypeKind = Self::ref_type_kind);
rt::forward!(ArrayType as FixupRefTypes: fixup_ref_types(this: *mut Self, available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>, recgroup_start: u32) = Self::fixup_ref_types);
rt::forward!(ArrayType as AdaptToSupertype: adapt_to_supertype(this: *mut Self, supertype: *const Self, available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>, previous_types: *const vector<*const SubType, allocator<*const SubType>>) = Self::adapt_to_supertype);
rt::forward!(ArrayType as CanonicalizeIndexes: canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) = Self::canonicalize_indexes);
rt::forward!(ArrayType as BuildType: build_type(this: *const Self, zone: *mut Zone, builder: *mut WasmModuleBuilder, is_final: bool, supertype: ModuleTypeIndex) = Self::build_type);
rt::forward!(ArrayType as Print: print(this: *const Self, os: *mut ostream) = Self::print);

/// `functype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionType {
    pub params: vector<ValType, allocator<ValType>>,
    pub returns: vector<ValType, allocator<ValType>>,
}

impl FunctionType {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            params: vector::<ValType, allocator<ValType>>::new_copy(&raw const (*other).params),
            returns: vector::<ValType, allocator<ValType>>::new_copy(&raw const (*other).returns),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            params: vector::<ValType, allocator<ValType>>::new_move(&raw mut (*other).params),
            returns: vector::<ValType, allocator<ValType>>::new_move(&raw mut (*other).returns),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        vector::<ValType, allocator<ValType>>::assign_move(&raw mut (*this).params, &raw mut (*other).params);
        vector::<ValType, allocator<ValType>>::assign_move(&raw mut (*this).returns, &raw mut (*other).returns);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<ValType, allocator<ValType>>::destroy(&raw mut (*this).returns);
        vector::<ValType, allocator<ValType>>::destroy(&raw mut (*this).params);
    }
}

rt::forward!(FunctionType as NewWithZone<*const FunctionType, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(FunctionType as NewWithZone<*mut FunctionType, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(FunctionType as AssignMove<*mut FunctionType, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(FunctionType as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl FunctionType {
    #[inline]
    pub unsafe fn ref_type_kind() -> value_type::RefTypeKind { value_type::RefTypeKind::Function }

    #[inline]
    pub unsafe fn fixup_ref_types(
        this: *mut Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        recgroup_start: u32,
    ) {
        for t in rt::each(
            vector::<ValType, allocator<ValType>>::begin_mut(&raw mut (*this).params).__i,
            vector::<ValType, allocator<ValType>>::end_mut(&raw mut (*this).params).__i,
        ) {
            ValType::fixup_ref_type(t, available_ref_types, recgroup_start);
        }
        for t in rt::each(
            vector::<ValType, allocator<ValType>>::begin_mut(&raw mut (*this).returns).__i,
            vector::<ValType, allocator<ValType>>::end_mut(&raw mut (*this).returns).__i,
        ) {
            ValType::fixup_ref_type(t, available_ref_types, recgroup_start);
        }
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *const vector<*const SubType, allocator<*const SubType>>,
    ) {
        // Function subtyping is contravariant in parameters and covariant in
        // returns, with matching arities.
        Self::adapt_vector(
            &raw mut (*this).params,
            &raw const (*supertype).params,
            Variance::Contravariant,
            available_ref_types,
            previous_types,
        );
        Self::adapt_vector(
            &raw mut (*this).returns,
            &raw const (*supertype).returns,
            Variance::Covariant,
            available_ref_types,
            previous_types,
        );
    }

    #[inline]
    pub unsafe fn adapt_vector(
        sub_vec: *mut vector<ValType, allocator<ValType>>,
        super_vec: *const vector<ValType, allocator<ValType>>,
        variance: Variance,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *const vector<*const SubType, allocator<*const SubType>>,
    ) {
        // Adapt the overlapping prefix and resize to match the supertype's arity.
        let generated = vector::<ValType, allocator<ValType>>::size(sub_vec)
            .min(vector::<ValType, allocator<ValType>>::size(super_vec));
        for i in 0..generated {
            ValType::adapt_to_supertype(
                vector::<ValType, allocator<ValType>>::index_mut(sub_vec, i),
                vector::<ValType, allocator<ValType>>::index(super_vec, i),
                variance,
                available_ref_types,
                previous_types,
            );
        }
        if vector::<ValType, allocator<ValType>>::size(sub_vec) > vector::<ValType, allocator<ValType>>::size(super_vec)
        {
            vector::<ValType, allocator<ValType>>::erase_wrap_iter(
                sub_vec,
                __wrap_iter::<*const ValType>::from_ptr(
                    vector::<ValType, allocator<ValType>>::begin_mut(sub_vec)
                        .add(vector::<ValType, allocator<ValType>>::size(super_vec) as isize),
                ),
                __wrap_iter::<*const ValType>::from_ptr(vector::<ValType, allocator<ValType>>::end_mut(sub_vec)),
            );
        } else if vector::<ValType, allocator<ValType>>::size(sub_vec)
            < vector::<ValType, allocator<ValType>>::size(super_vec)
        {
            vector::<ValType, allocator<ValType>>::insert_copy_with_last_val_type(
                sub_vec,
                __wrap_iter::<*const ValType>::from_ptr(vector::<ValType, allocator<ValType>>::end_mut(sub_vec)),
                vector::<ValType, allocator<ValType>>::begin(super_vec).add(generated as isize),
                vector::<ValType, allocator<ValType>>::end(super_vec),
            );
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) {
        for t in rt::each(
            vector::<ValType, allocator<ValType>>::begin_mut(&raw mut (*this).params).__i,
            vector::<ValType, allocator<ValType>>::end_mut(&raw mut (*this).params).__i,
        ) {
            ValType::canonicalize_indexes(t, canonical_indexes);
        }
        for t in rt::each(
            vector::<ValType, allocator<ValType>>::begin_mut(&raw mut (*this).returns).__i,
            vector::<ValType, allocator<ValType>>::end_mut(&raw mut (*this).returns).__i,
        ) {
            ValType::canonicalize_indexes(t, canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn build_type(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        let mut sig_builder = SignatureBuilder::<FunctionSig, ValueType>::new(
            zone,
            vector::<ValType, allocator<ValType>>::size(&raw const (*this).returns),
            vector::<ValType, allocator<ValType>>::size(&raw const (*this).params),
        );
        for param in rt::values(
            vector::<ValType, allocator<ValType>>::begin(&raw const (*this).params).__i,
            vector::<ValType, allocator<ValType>>::end(&raw const (*this).params).__i,
        ) {
            SignatureBuilder::<FunctionSig, ValueType>::add_param(
                &raw mut sig_builder,
                ValType::value_type(&raw const param),
            );
        }
        for ret_ in rt::values(
            vector::<ValType, allocator<ValType>>::begin(&raw const (*this).returns).__i,
            vector::<ValType, allocator<ValType>>::end(&raw const (*this).returns).__i,
        ) {
            SignatureBuilder::<FunctionSig, ValueType>::add_return(
                &raw mut sig_builder,
                ValType::value_type(&raw const ret_),
            );
        }
        let sig = SignatureBuilder::<FunctionSig, ValueType>::get(&raw const sig_builder);
        WasmModuleBuilder::force_add_signature(builder, sig, is_final, supertype);
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        print_str(
            print_field_type::<ValType>(
                print_str(
                    print_field_type::<ValType>(
                        print_str(os, c"func params (".as_ptr()),
                        PrintIteratorRange::<__wrap_iter<*const ValType>>::without_brackets(&mut print_collection::<
                            *const vector<ValType, allocator<ValType>>,
                            __wrap_iter<*const ValType>,
                            vector<ValType, allocator<ValType>>,
                        >(
                            &raw const (*this).params,
                        )),
                    ),
                    c") returns (".as_ptr(),
                ),
                PrintIteratorRange::<__wrap_iter<*const ValType>>::without_brackets(&mut print_collection::<
                    *const vector<ValType, allocator<ValType>>,
                    __wrap_iter<*const ValType>,
                    vector<ValType, allocator<ValType>>,
                >(
                    &raw const (*this).returns
                )),
            ),
            c")".as_ptr(),
        );
    }
}

impl rt::Destroy for FunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionType) { FunctionType::destroy(this) }
}

rt::forward!(FunctionType as RefTypeKind: ref_type_kind() -> value_type::RefTypeKind = Self::ref_type_kind);
rt::forward!(FunctionType as FixupRefTypes: fixup_ref_types(this: *mut Self, available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>, recgroup_start: u32) = Self::fixup_ref_types);
rt::forward!(FunctionType as AdaptToSupertype: adapt_to_supertype(this: *mut Self, supertype: *const Self, available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>, previous_types: *const vector<*const SubType, allocator<*const SubType>>) = Self::adapt_to_supertype);
rt::forward!(FunctionType as CanonicalizeIndexes: canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) = Self::canonicalize_indexes);
rt::forward!(FunctionType as BuildType: build_type(this: *const Self, zone: *mut Zone, builder: *mut WasmModuleBuilder, is_final: bool, supertype: ModuleTypeIndex) = Self::build_type);
rt::forward!(FunctionType as Print: print(this: *const Self, os: *mut ostream) = Self::print);

pub unsafe fn print_function_type(
    os: *mut ostream,
    type_: *const variant_3<8, CopyAssignmentArrayType>,
) -> *mut ostream {
    // Call operator<< on the contained type.
    visit_function_type::<PrintFunctionTypeClosure>(&mut PrintFunctionTypeClosure { os }, type_);
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintFunctionTypeClosure {
    pub os: *mut ostream,
}

impl PrintFunctionTypeClosure {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(this: *const Self, t: *const t_auto)
    where
        t_auto: Print,
    {
        print_array_type::<t_auto>((*this).os, t);
    }
}

impl<t_auto: Copy> CallWithAlt<*const t_auto, t_auto, 0, (), 0, 0> for PrintFunctionTypeClosure
where
    t_auto: Print,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *const t_auto) { PrintFunctionTypeClosure::call::<t_auto>(this, t) }
}

/// `subtype` in the spec (`sub final? typeidx* comptype`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubType {
    pub type_: variant_3<8, CopyAssignmentArrayType>,
    pub is_final: bool,
    /// The fuzzer domain initially chooses either `NO_SUPER_TYPE.index` or an
    /// unconstrained non-negative index.
    /// `fixup` will restrict this index to a valid earlier supertype index (or
    /// reset it to `NO_SUPER_TYPE.index` if none exists) and will potentially set
    /// `supertype_in_recgroup`.
    /// `CanonicalizeIndexes` will replace `supertype` by a canonical index if it
    /// references a type from an earlier recgroup (i.e. if `supertype_in_recgroup`
    /// is not set).
    pub supertype: u32,
    /// `supertype_in_recgroup` and `subtyping_depth` will be set by `fixup`.
    pub supertype_in_recgroup: optional<u32>,
    pub subtyping_depth: u32,
}

impl SubType {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        variant_3::<8, CopyAssignmentArrayType>::construct_copy(&raw mut (*this).type_, &raw const (*other).type_);
        (*this).is_final = (*other).is_final;
        (*this).supertype = (*other).supertype;
        (*this).supertype_in_recgroup = (*other).supertype_in_recgroup;
        (*this).subtyping_depth = (*other).subtyping_depth;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        variant_3::<8, CopyAssignmentArrayType>::construct_move(&raw mut (*this).type_, &raw mut (*other).type_);
        (*this).is_final = (*other).is_final;
        (*this).supertype = (*other).supertype;
        (*this).supertype_in_recgroup = (*other).supertype_in_recgroup;
        (*this).subtyping_depth = (*other).subtyping_depth;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        variant_3::<8, CopyAssignmentArrayType>::assign_move(&raw mut (*this).type_, &raw mut (*other).type_);
        (*this).is_final = (*other).is_final;
        (*this).supertype = (*other).supertype;
        (*this).supertype_in_recgroup = (*other).supertype_in_recgroup;
        (*this).subtyping_depth = (*other).subtyping_depth;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { variant_3::<8, CopyAssignmentArrayType>::destroy(&raw mut (*this).type_); }
}

rt::forward!(SubType as ConstructMove<*const SubType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(SubType as ConstructMove<*mut SubType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(SubType as AssignMove<*mut SubType, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(SubType as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl SubType {
    /// Construction only passes the first three fields.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_: *mut variant_3<8, CopyAssignmentArrayType>,
        is_final: bool,
        supertype: u32,
    ) {
        variant_3::<8, CopyAssignmentArrayType>::construct_move(&raw mut (*this).type_, type_);
        (*this).is_final = is_final;
        (*this).supertype = supertype;
        (*this).supertype_in_recgroup = optional::<u32>::new_2();
        (*this).subtyping_depth = 0;
    }

    #[inline]
    pub unsafe fn ref_type_kind(this: *const Self) -> value_type::RefTypeKind {
        visit_ref_type_kind_closure(&mut RefTypeKindClosure { _empty: 0 }, &raw const (*this).type_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefTypeKindClosure {
    pub _empty: u8,
}

impl RefTypeKindClosure {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(this: *const Self, t: *const t_auto) -> value_type::RefTypeKind
    where
        t_auto: RefTypeKind,
    {
        <t_auto as RefTypeKind>::ref_type_kind()
    }
}

impl SubType {
    #[inline]
    pub unsafe fn fixup(
        this: *mut Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *const vector<*const Self, allocator<*const Self>>,
        mut recgroup_start: u32,
    ) {
        if (*this).supertype != NO_SUPER_TYPE.base.index {
            // Collect all valid non-final earlier types of the same kind and within
            // the maximum subtyping depth.
            let kind = Self::ref_type_kind(this);
            rt::object!(SmallVector<u32, 16>, candidates = <SmallVector<u32, 16>>::construct::<{ INLINE_SIZE_16 }>());
            let mut i: u32 = 0;
            while (i as usize) < vector::<*const Self, allocator<*const Self>>::size(previous_types) {
                let cand = *vector::<*const Self, allocator<*const Self>>::index(previous_types, i as usize);
                if !(*cand).is_final
                    && (*cand).subtyping_depth < V8_MAX_RTT_SUBTYPING_DEPTH
                    && Self::ref_type_kind(cand) == kind
                {
                    <SmallVector<u32, 16>>::push_back(candidates, i);
                }
                i = i.wrapping_add(1);
            }
            if <SmallVector<u32, 16>>::empty(candidates) {
                (*this).supertype = NO_SUPER_TYPE.base.index;
            } else {
                (*this).supertype = *<SmallVector<u32, 16>>::index_mut(
                    candidates,
                    rt::rem((*this).supertype as usize, <SmallVector<u32, 16>>::size(candidates)),
                );
                let mut super_ =
                    *vector::<*const Self, allocator<*const Self>>::index(previous_types, (*this).supertype as usize);
                (*this).subtyping_depth = (*super_).subtyping_depth.wrapping_add(1);
                if (*this).supertype >= recgroup_start {
                    (*this).supertype_in_recgroup =
                        optional::<u32>::from_v((*this).supertype.wrapping_sub(recgroup_start));
                }
                // Adapt to the supertype before fixing up reference types so that any
                // fields/parameters/returns added by subtyping are also fixed up.
                visit::<SubTypeFixupClosure, 1, 2>(
                    &mut SubTypeFixupClosure { super_: &raw mut super_, available_ref_types, previous_types },
                    &raw mut (*this).type_,
                );
            }
        }
        visit::<SubTypeFixupClosure_2, 0, 0>(
            &mut SubTypeFixupClosure_2 { available_ref_types, recgroup_start: &raw mut recgroup_start },
            &raw mut (*this).type_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubTypeFixupClosure {
    pub super_: *mut *const SubType,
    pub available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
    pub previous_types: *const vector<*const SubType, allocator<*const SubType>>,
}

impl SubTypeFixupClosure {
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize>(this: *const Self, t: *mut T)
    where
        T: AdaptToSupertype,
        AccessBase: GetAlt<CopyAssignmentArrayType, N, T, *const __impl<CopyAssignmentArrayType>>,
    {
        <T as AdaptToSupertype>::adapt_to_supertype(
            t,
            get_3::<variant_3<8, CopyAssignmentArrayType>, T, N>(&raw const (**(*this).super_).type_),
            (*this).available_ref_types,
            (*this).previous_types,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubTypeFixupClosure_2 {
    pub available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
    pub recgroup_start: *mut u32,
}

impl SubTypeFixupClosure_2 {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(this: *const Self, t: *mut t_auto)
    where
        t_auto: FixupRefTypes,
    {
        <t_auto as FixupRefTypes>::fixup_ref_types(t, (*this).available_ref_types, *(*this).recgroup_start);
    }
}

impl SubType {
    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) {
        if (*this).supertype != NO_SUPER_TYPE.base.index
            && !(*this).supertype_in_recgroup.base.base.base.base.base.has_value()
        {
            // Update the supertype index to the canonical index from an earlier
            // recgroup.
            (*this).supertype = *vector::<u32, allocator<u32>>::index(canonical_indexes, (*this).supertype as usize);
        }
        visit::<CanonicalizeIndexesClosure, 0, 0>(
            &mut CanonicalizeIndexesClosure { canonical_indexes },
            &raw mut (*this).type_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalizeIndexesClosure {
    pub canonical_indexes: *const vector<u32, allocator<u32>>,
}

impl CanonicalizeIndexesClosure {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(this: *const Self, t: *mut t_auto)
    where
        t_auto: CanonicalizeIndexes,
    {
        <t_auto as CanonicalizeIndexes>::canonicalize_indexes(t, (*this).canonical_indexes);
    }
}

impl SubType {
    #[inline]
    pub unsafe fn build_type(this: *const Self, mut zone: *mut Zone, mut builder: *mut WasmModuleBuilder) {
        visit_function_type::<BuildTypeClosure>(
            &mut BuildTypeClosure { this_: this, zone: &raw mut zone, builder: &raw mut builder },
            &raw const (*this).type_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildTypeClosure {
    pub this_: *const SubType,
    pub zone: *mut *mut Zone,
    pub builder: *mut *mut WasmModuleBuilder,
}

impl BuildTypeClosure {
    #[inline]
    pub unsafe fn call<t_auto: Copy>(this: *const Self, t: *const t_auto)
    where
        t_auto: BuildType,
    {
        <t_auto as BuildType>::build_type(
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
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        if (*this).is_final {
            print_str(os, c"final ".as_ptr());
        }
        if (*this).supertype_in_recgroup.base.base.base.base.base.has_value() {
            print_str(
                ostream::shl_u32(
                    print_str(os, c"sub rec ".as_ptr()),
                    *optional::<u32>::value(&raw const (*this).supertype_in_recgroup),
                ),
                c" ".as_ptr(),
            );
        } else if (*this).supertype != NO_SUPER_TYPE.base.index {
            print_str(ostream::shl_u32(print_str(os, c"sub ".as_ptr()), (*this).supertype), c" ".as_ptr());
        }
        print_function_type(os, &raw const (*this).type_);
    }
}

impl rt::Destroy for SubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubType) { SubType::destroy(this) }
}

pub trait RefTypeKind: Sized {
    unsafe fn ref_type_kind() -> value_type::RefTypeKind;
}

impl<t_auto: Copy> CallWithArgsAndArgs<*const t_auto, value_type::RefTypeKind, t_auto, (), 0, 0, 0>
    for RefTypeKindClosure
where
    t_auto: RefTypeKind,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *const t_auto) -> value_type::RefTypeKind {
        RefTypeKindClosure::call::<t_auto>(this, t)
    }
}

pub trait AdaptToSupertype: Sized {
    unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *const vector<*const SubType, allocator<*const SubType>>,
    );
}

impl<T: Copy, const N: usize> CallWithAlt<*mut T, T, 0, (), 0, N> for SubTypeFixupClosure
where
    T: AdaptToSupertype,
    AccessBase: GetAlt<CopyAssignmentArrayType, N, T, *const __impl<CopyAssignmentArrayType>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut T) { SubTypeFixupClosure::call::<T, N>(this, t) }
}

pub trait FixupRefTypes: Sized {
    unsafe fn fixup_ref_types(
        this: *mut Self,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        recgroup_start: u32,
    );
}

impl<t_auto: Copy> CallWithAlt<*mut t_auto, t_auto, 0, (), 0, 0> for SubTypeFixupClosure_2
where
    t_auto: FixupRefTypes,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut t_auto) { SubTypeFixupClosure_2::call::<t_auto>(this, t) }
}

pub trait CanonicalizeIndexes: Sized {
    unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>);
}

impl<t_auto: Copy> CallWithAlt<*mut t_auto, t_auto, 0, (), 0, 0> for CanonicalizeIndexesClosure
where
    t_auto: CanonicalizeIndexes,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut t_auto) { CanonicalizeIndexesClosure::call::<t_auto>(this, t) }
}

pub trait BuildType: Sized {
    unsafe fn build_type(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    );
}

impl<t_auto: Copy> CallWithAlt<*const t_auto, t_auto, 0, (), 0, 0> for BuildTypeClosure
where
    t_auto: BuildType,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *const t_auto) { BuildTypeClosure::call::<t_auto>(this, t) }
}

rt::forward!(SubType as Print: print(this: *const Self, os: *mut ostream) = Self::print);

impl RefType {
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        super_ref: *const Self,
        variance: Variance,
        available_ref_types: *const vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *const vector<*const SubType, allocator<*const SubType>>,
    ) {
        (*this).shared = (*super_ref).shared;
        // Non-nullable covariant references must remain non-nullable; nullable
        // contravariant references must remain nullable.
        if matches!(variance, Variance::Covariant) && matches!((*super_ref).nullable, Nullability::NonNullable) {
            (*this).nullable = Nullability::NonNullable;
        } else if matches!(variance, Variance::Contravariant) && matches!((*super_ref).nullable, Nullability::Nullable)
        {
            (*this).nullable = Nullability::Nullable;
        }
        let super_heap = Self::value_type(super_ref).heap_type();
        let sub_idx = get_if_mut_u32(&raw mut (*this).heap_type);
        if !sub_idx.is_null() {
            rt::object!(SmallVector<u32, 8>, candidates = <SmallVector<u32, 8>>::construct::<{ INLINE_SIZE_8 }>());
            let super_idx = get_if_u32(&raw const (*super_ref).heap_type);
            if !super_idx.is_null() {
                <SmallVector<u32, 8>>::push_back(candidates, *super_idx);
                if matches!(variance, Variance::Covariant) {
                    // Collect all earlier types that transitively have `*super_idx` as a
                    // supertype.
                    let mut i = (*super_idx).wrapping_add(1);
                    while (i as usize) < vector::<*const SubType, allocator<*const SubType>>::size(previous_types) {
                        let mut cur =
                            (**vector::<*const SubType, allocator<*const SubType>>::index(previous_types, i as usize))
                                .supertype;
                        while cur != NO_SUPER_TYPE.base.index {
                            if cur == *super_idx {
                                <SmallVector<u32, 8>>::push_back(candidates, i);
                                break;
                            }
                            cur = (**vector::<*const SubType, allocator<*const SubType>>::index(
                                previous_types,
                                cur as usize,
                            ))
                            .supertype;
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    // If `*super_idx` is not a forward reference within the supertype's
                    // recgroup, collect all of its transitive supertypes.
                    if (*super_idx as usize) < vector::<*const SubType, allocator<*const SubType>>::size(previous_types)
                    {
                        let mut cur = (**vector::<*const SubType, allocator<*const SubType>>::index(
                            previous_types,
                            *super_idx as usize,
                        ))
                        .supertype;
                        while cur != NO_SUPER_TYPE.base.index {
                            <SmallVector<u32, 8>>::push_back(candidates, cur);
                            cur = (**vector::<*const SubType, allocator<*const SubType>>::index(
                                previous_types,
                                cur as usize,
                            ))
                            .supertype;
                        }
                    }
                }
            } else {
                // `super_ref` has an abstract heap type; check which indexed types up to
                // the end of the current recgroup are valid subtypes/supertypes (e.g. a
                // struct/array/func type refining `any`, `eq`, `struct`, `array`, or
                // `func`).
                let mut i: u32 = 0;
                while (i as usize)
                    < vector::<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>::size(available_ref_types)
                {
                    let cand_heap = HeapType::index(
                        ModuleTypeIndex { base: TypeIndex { index: i } },
                        (*this).shared,
                        *vector::<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>::index(
                            available_ref_types,
                            i as usize,
                        ),
                        Exactness::AnySubtype,
                    );
                    let match_: bool = if matches!(variance, Variance::Covariant) {
                        is_heap_subtype_of(cand_heap, super_heap, std::ptr::null::<WasmModule>())
                    } else {
                        is_heap_subtype_of(super_heap, cand_heap, std::ptr::null::<WasmModule>())
                    };
                    if match_ {
                        <SmallVector<u32, 8>>::push_back(candidates, i);
                    }
                    i = i.wrapping_add(1);
                }
            }
            if !<SmallVector<u32, 8>>::empty(candidates) {
                *sub_idx = *<SmallVector<u32, 8>>::index_mut(
                    candidates,
                    rt::rem(*sub_idx as usize, <SmallVector<u32, 8>>::size(candidates)),
                );
                return;
            }
        }
        // Either `this` was generated as an abstract heap type, or no indexed type
        // matched (e.g. `super_ref` is `i31`, `none`, `extern`, or contravariant from
        // an abstract supertype). Pick a matching abstract heap type using a
        // deterministic seed derived from `this`.
        let seed: u32 =
            if holds_alternative::<variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>, 1>((*this).heap_type) {
                *get_mut_4::<GenericKind, u32>(&raw mut (*this).heap_type)
            } else {
                Self::value_type(this).base.standard_type() as u32
            };
        rt::object!(SmallVector<u32, 8>, generic_candidates = <SmallVector<u32, 8>>::construct::<{ INLINE_SIZE_8 }>());
        for cand in rt::values(
            array::<u32, 12>::begin(ALL_GENERIC_KINDS.p()).__i,
            array::<u32, 12>::end(ALL_GENERIC_KINDS.p()).__i,
        ) {
            let cand_heap = HeapType::generic(cand, (*this).shared);
            let match_: bool = if matches!(variance, Variance::Covariant) {
                is_heap_subtype_of(cand_heap, super_heap, std::ptr::null::<WasmModule>())
            } else {
                is_heap_subtype_of(super_heap, cand_heap, std::ptr::null::<WasmModule>())
            };
            if match_ {
                <SmallVector<u32, 8>>::push_back(generic_candidates, cand);
            }
        }
        variant_2::<__traits_2<GenericKind, u32>, UnionGenericKind>::assign::<GenericKind, 0, *mut GenericKind>(
            &raw mut (*this).heap_type,
            <SmallVector<u32, 8>>::index_mut(
                generic_candidates,
                rt::rem(seed as usize, <SmallVector<u32, 8>>::size(generic_candidates)),
            ),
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            types: vector::<SubType, allocator<SubType>>::new_copy_vector_5(&raw const (*other).types),
            single_type: (*other).single_type,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            types: vector::<SubType, allocator<SubType>>::new_move(&raw mut (*other).types),
            single_type: (*other).single_type,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        vector::<SubType, allocator<SubType>>::assign_move_move(&raw mut (*this).types, &raw mut (*other).types);
        (*this).single_type = (*other).single_type;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<SubType, allocator<SubType>>::destroy_2(&raw mut (*this).types); }
}

rt::forward!(RecursionGroup as NewWithZone<*const RecursionGroup, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(RecursionGroup as NewWithZone<*mut RecursionGroup, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(RecursionGroup as AssignMove<*mut RecursionGroup, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(RecursionGroup as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl RecursionGroup {
    #[inline]
    pub unsafe fn update_available_types_and_fixup(
        this: *mut Self,
        available_ref_types: *mut vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>,
        previous_types: *mut vector<*const SubType, allocator<*const SubType>>,
    ) {
        let recgroup_start = checked_cast_u32_usize(vector::<
            value_type::RefTypeKind,
            allocator<value_type::RefTypeKind>,
        >::size(available_ref_types));
        for type_ in rt::each(
            vector::<SubType, allocator<SubType>>::begin_mut(&raw mut (*this).types).__i,
            vector::<SubType, allocator<SubType>>::end_mut(&raw mut (*this).types).__i,
        ) {
            vector::<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>::push_back_move_3(
                available_ref_types,
                SubType::ref_type_kind(type_),
            );
        }
        for type_ in rt::each(
            vector::<SubType, allocator<SubType>>::begin_mut(&raw mut (*this).types).__i,
            vector::<SubType, allocator<SubType>>::end_mut(&raw mut (*this).types).__i,
        ) {
            SubType::fixup(type_, available_ref_types, previous_types, recgroup_start);
            vector::<*const SubType, allocator<*const SubType>>::push_back_move(previous_types, type_);
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const vector<u32, allocator<u32>>) {
        for type_ in rt::each(
            vector::<SubType, allocator<SubType>>::begin_mut(&raw mut (*this).types).__i,
            vector::<SubType, allocator<SubType>>::end_mut(&raw mut (*this).types).__i,
        ) {
            SubType::canonicalize_indexes(type_, canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn build_types(this: *const Self, zone: *mut Zone, builder: *mut WasmModuleBuilder) {
        if (*this).single_type {
            SubType::build_type(
                vector::<SubType, allocator<SubType>>::index(&raw const (*this).types, 0),
                zone,
                builder,
            );
        } else {
            WasmModuleBuilder::start_recursive_type_group(builder);
            for type_ in rt::each(
                vector::<SubType, allocator<SubType>>::begin(&raw const (*this).types).__i,
                vector::<SubType, allocator<SubType>>::end(&raw const (*this).types).__i,
            ) {
                SubType::build_type(type_, zone, builder);
            }
            WasmModuleBuilder::end_recursive_type_group(builder);
        }
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        // Note: {single_type} is not included here because it makes no difference
        // for canonicalization.
        print_str(
            print_field_type::<SubType>(
                print_str(os, c"recgroup(".as_ptr()),
                PrintIteratorRange::<__wrap_iter<*const SubType>>::without_brackets(&mut print_collection::<
                    *const vector<SubType, allocator<SubType>>,
                    __wrap_iter<*const SubType>,
                    vector<SubType, allocator<SubType>>,
                >(
                    &raw const (*this).types
                )),
            ),
            c")".as_ptr(),
        );
    }
}

impl rt::Destroy for RecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursionGroup) { RecursionGroup::destroy(this) }
}

rt::forward!(RecursionGroup as Print: print(this: *const Self, os: *mut ostream) = Self::print);

/// A module with a number of types organized in recursion groups.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub rec_groups: vector<RecursionGroup, allocator<RecursionGroup>>,
}

impl Module {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            rec_groups: vector::<RecursionGroup, allocator<RecursionGroup>>::new_copy_vector_2(
                &raw const (*other).rec_groups,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { rec_groups: vector::<RecursionGroup, allocator<RecursionGroup>>::new_move(&raw mut (*other).rec_groups) }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        vector::<RecursionGroup, allocator<RecursionGroup>>::assign_move_move(
            &raw mut (*this).rec_groups,
            &raw mut (*other).rec_groups,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<RecursionGroup, allocator<RecursionGroup>>::destroy_2(&raw mut (*this).rec_groups);
    }
}

rt::forward!(Module as NewWithZone<*mut Module, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(Module as AssignMove<*mut Module, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(Module as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Module {
    #[inline]
    pub unsafe fn fixup(this: *mut Self) {
        rt::scoped!(vector<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>, available_ref_types = vector::<value_type::RefTypeKind, allocator<value_type::RefTypeKind>>::new());
        rt::scoped!(
            vector<*const SubType, allocator<*const SubType>>,
            previous_types = vector::<*const SubType, allocator<*const SubType>>::new()
        );
        for rec_group in rt::each(
            vector::<RecursionGroup, allocator<RecursionGroup>>::begin_mut(&raw mut (*this).rec_groups).__i,
            vector::<RecursionGroup, allocator<RecursionGroup>>::end_mut(&raw mut (*this).rec_groups).__i,
        ) {
            RecursionGroup::update_available_types_and_fixup(
                rec_group,
                &raw mut available_ref_types,
                &raw mut previous_types,
            );
        }
    }

    #[inline]
    pub unsafe fn build_types(this: *const Self, zone: *mut Zone, builder: *mut WasmModuleBuilder) {
        for rec_group in rt::each(
            vector::<RecursionGroup, allocator<RecursionGroup>>::begin(&raw const (*this).rec_groups).__i,
            vector::<RecursionGroup, allocator<RecursionGroup>>::end(&raw const (*this).rec_groups).__i,
        ) {
            RecursionGroup::build_types(rec_group, zone, builder);
        }
    }
}

impl rt::Destroy for Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut Module) { Module::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintRecgroupsWithSameId {
    pub canonical_types: *const MapCanonicalTypeIndex,
    pub index: CanonicalTypeIndex,
}

pub unsafe fn print_print_recgroups_with_same_id(os: *mut ostream, p: *const PrintRecgroupsWithSameId) -> *mut ostream {
    let mut begin = MapCanonicalTypeIndex::begin((*p).canonical_types);
    let end = MapCanonicalTypeIndex::end((*p).canonical_types);
    while ne_tree_const_iterator::<string, CanonicalTypeIndex, TreeNodeCanonicalTypeIndex>(begin, end) {
        let parts = MapConstIteratorCanonicalTypeIndex::deref(&raw const begin);
        let str_ = &raw const (*parts).first;
        let id = &raw const (*parts).second;
        if (*id).eq((*p).index) {
            print_str(print_string(print_str(os, c"- ".as_ptr()), str_), c"\n".as_ptr());
        }
        MapConstIteratorCanonicalTypeIndex::inc(&raw mut begin);
    }
    os
}

rt::forward!(*mut ostream as PrintOpcode<*const PrintRecgroupsWithSameId>: print_opcode(os: Self, p: *const PrintRecgroupsWithSameId) -> Self = print_print_recgroups_with_same_id);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizerTest {
    pub base_fixture: TestWithPlatform,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub enabled_features: WasmEnabledFeatures,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl TypeCanonicalizerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, TYPE_CANONICALIZER_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithPlatform>::construct_base_test_with_platform(
            this as *mut GoogleTestFixtureAdapter<TestWithPlatform>,
            vtt.add(1),
        );
        (*this).base_fixture.base.vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"TypeCanonicalizerTest".as_ptr());
        (*this).enabled_features = WasmEnabledFeatures::from_flags();
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TypeCanonicalizerTestVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, TYPE_CANONICALIZER_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).base_fixture.base.vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        GoogleTestFixtureAdapter::<TestWithPlatform>::destroy_base(
            this as *mut GoogleTestFixtureAdapter<TestWithPlatform>,
            vtt.add(1),
        );
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        TypeCanonicalizer::empty_storage_for_testing(get_type_canonicalizer());
        Zone::reset(&raw mut (*this).zone);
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
        type_info: std::ptr::null(),
        slots: TypeCanonicalizerTestVtable {
            destroy: TypeCanonicalizerTest::destroy,
            delete: |p0| unsafe {
                TypeCanonicalizerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithPlatform>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithPlatform>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithPlatform>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(TypeCanonicalizerTest, base_instantiation_type) as isize),
            -(offset_of!(TypeCanonicalizerTest, base_instantiation_type) as isize),
            -(offset_of!(TypeCanonicalizerTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(TypeCanonicalizerTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                TypeCanonicalizerTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(TypeCanonicalizerTest, base_instantiation_type))
                        as *mut TypeCanonicalizerTest,
                )
            },
            delete: |p0| unsafe {
                TypeCanonicalizerTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(TypeCanonicalizerTest, base_instantiation_type))
                        as *mut TypeCanonicalizerTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TypeCanonicalizerTest, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::set_up(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter<TestWithPlatform>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::tear_down(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter<TestWithPlatform>
                )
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
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithPlatform> {
            destroy: GoogleTestFixtureAdapter::<TestWithPlatform>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithPlatform>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithPlatform>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithPlatform>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-128, -128, -128],
        offset_to_top: -128,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::destroy(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter<TestWithPlatform>
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::destroy(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter<TestWithPlatform>
                );
                rt::operator_delete((p0 as *mut u8).sub(128) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::set_up(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter<TestWithPlatform>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithPlatform>::tear_down(
                    (p0 as *mut u8).sub(128) as *mut GoogleTestFixtureAdapter<TestWithPlatform>
                )
            },
        },
    },
));
pub static TYPE_CANONICALIZER_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(TYPE_CANONICALIZER_TEST_VTABLE),
    rt::table!(TYPE_CANONICALIZER_TEST_VTT_TABLES),
    rt::table!(TYPE_CANONICALIZER_TEST_VTT_TABLES, 1),
    rt::table!(TYPE_CANONICALIZER_TEST_VTABLE, 1),
]);

rt::forward!(TypeCanonicalizerTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(TypeCanonicalizerTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

// FuzzTest domain construction.

pub unsafe fn arbitrary_module(ret: *mut Domain<Module>) {
    // absheaptype
    rt::object!(
        ElementOfImplGenericKind,
        abs_heap_type_domain = element_of_array::<ElementOfImplGenericKind, 12>(*ALL_GENERIC_KINDS.p())
    );
    // heaptype ::= absheaptype | typeidx
    rt::local!(heap_type_domain, VariantOfImplGenericKind);
    {
        rt::temp!(t, ElementOfImplGenericKind);
        rt::temp!(t_2, InRangeImpl<u32>);
        *t.p() = ElementOfImplGenericKind::new_copy(abs_heap_type_domain);
        variant_of_generic_kind_2(heap_type_domain, t.live(), {
            in_range::<u32>(t_2.p(), 0, MAX_INT as u32);
            t_2.live()
        });
    }
    let _heap_type_domain = rt::guard(heap_type_domain);
    // reftype ::= ref null? heaptype
    // TODO(clemensb): Support shared types; the bit currently gets lost in
    // the module builder.
    // shared
    // nullability
    rt::local!(ref_type_domain, MapImplSharedFlag);
    {
        rt::temp!(t, VariantOfImplGenericKind);
        rt::temp!(t_2, ElementOfImpl<SharedFlag>);
        let mut t_3 = rt::room!([Nullability; 2]);
        rt::temp!(t_4, ElementOfImpl<Nullability>);
        VariantOfImplGenericKind::construct_copy(t.p(), heap_type_domain);
        constructor_of_generic_kind(
            ref_type_domain,
            t.live(),
            /* fuzztest::Arbitrary<bool>(), */
            {
                just::<SharedFlag>(t_2.p(), SharedFlag::new(false));
                t_2.live()
            },
            {
                element_of::<Nullability>(
                    t_4.p(),
                    initializer_list::<Nullability>::of({
                        t_3 = [Nullability::Nullable, Nullability::NonNullable];
                        &raw const t_3
                    }),
                );
                t_4.live()
            },
        );
    }
    let _ref_type_domain = rt::guard(ref_type_domain);
    // numtype ::= i32 | i64 | f32 | f64
    // vectype ::= v128
    rt::local!(num_type_domain, AggregateOfImpl_2);
    {
        let mut t = rt::room!([ValueType; 5]);
        rt::temp!(t_2, ElementOfImpl<ValueType>);
        element_of_2::<ValueType>(
            t_2.p(),
            initializer_list::<ValueType>::of({
                t = [
                    WASM_I32.to_value_type(),
                    WASM_I64.to_value_type(),
                    WASM_F32.to_value_type(),
                    WASM_F64.to_value_type(),
                    WASM_S128.to_value_type(),
                ];
                &raw const t
            }),
        );
        struct_of_num_type(num_type_domain, t_2.live());
    }
    let _num_type_domain = rt::guard(num_type_domain);
    // valtype ::= numtype | vectype | reftype
    rt::local!(val_type_domain, MapImplNumTypeVariant);
    {
        rt::temp!(t, AggregateOfImpl_2);
        rt::temp!(t_2, MapImplSharedFlag);
        rt::temp!(t_3, VariantOfImplNumType);
        variant_of_num_type_2(
            t_3.p(),
            {
                AggregateOfImpl_2::construct_copy_num_type(t.p(), num_type_domain);
                t.live()
            },
            {
                MapImplSharedFlag::construct_copy(t_2.p(), ref_type_domain);
                t_2.live()
            },
        );
        constructor_of_num_type_variant(val_type_domain, t_3.live());
    }
    let _val_type_domain = rt::guard(val_type_domain);
    // resulttype ::= [vec(valtype)]
    rt::local!(result_type_domain, SequenceContainerOfImplConstructorOfClosureValType);
    {
        rt::temp!(t, MapImplNumTypeVariant);
        MapImplNumTypeVariant::construct_copy_map_impl_2(t.p(), val_type_domain);
        vector_of::<
            ValType,
            MapImplNumTypeVariant,
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
            bool,
            optional<bool>,
        >(result_type_domain, t.live());
    }
    let _result_type_domain = rt::guard(result_type_domain);
    // packedtype ::= i8 | i16
    rt::local!(packed_type_domain, MapImplNumType);
    {
        let mut t = rt::room!([ValueType; 2]);
        rt::temp!(t_2, ElementOfImpl<ValueType>);
        rt::temp!(t_3, AggregateOfImpl_2);
        struct_of_num_type(t_3.p(), {
            element_of_2::<ValueType>(
                t_2.p(),
                initializer_list::<ValueType>::of({
                    t = [WASM_I8.to_value_type(), WASM_I16.to_value_type()];
                    &raw const t
                }),
            );
            t_2.live()
        });
        constructor_of_num_type_aggregate_of_impl(packed_type_domain, t_3.live());
    }
    let _packed_type_domain = rt::guard(packed_type_domain);
    // storagetype ::= valtype | packedtype
    rt::local!(storage_type_domain, OneOfImplConstructorOfClosure);
    {
        rt::temp!(t, MapImplNumTypeVariant);
        rt::temp!(t_2, MapImplNumType);
        MapImplNumTypeVariant::construct_copy_map_impl_2(t.p(), val_type_domain);
        one_of::<OneOfImplConstructorOfClosure, MapImplNumTypeVariant, MapImplNumType>(
            storage_type_domain,
            t.live(),
            {
                MapImplNumType::construct_copy_constructor_of_closure(t_2.p(), packed_type_domain);
                t_2.live()
            },
        );
    }
    let _storage_type_domain = rt::guard(storage_type_domain);
    // fieldtype ::= mut storagetype
    rt::local!(field_type_domain, AggregateOfImplConstructorOfClosure);
    {
        rt::temp!(t, OneOfImplConstructorOfClosure);
        rt::temp!(t_2, ArbitraryImplBool);
        OneOfImplConstructorOfClosure::construct_copy(t.p(), storage_type_domain);
        struct_of_2::<
            FieldType,
            OneOfImplConstructorOfClosure,
            ArbitraryImplBool,
            TupleElementOfImplCorpusTypeVariantVariant,
            TupleConstructorOfClosureOneOfImpl,
        >(field_type_domain, t.live(), /* mutability */ {
            arbitrary_bool(t_2.p());
            t_2.live()
        });
    }
    let _field_type_domain = rt::guard(field_type_domain);
    // structtype ::= fieldtype*
    rt::local!(struct_type_domain, AggregateOfImplFieldType);
    {
        rt::temp!(t, AggregateOfImplConstructorOfClosure);
        rt::temp!(t_2, SequenceContainerOfImplFieldType);
        vector_of::<
            FieldType,
            AggregateOfImplConstructorOfClosure,
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            bool,
            optional<bool>,
        >(t_2.p(), {
            AggregateOfImplConstructorOfClosure::construct_copy(t.p(), field_type_domain);
            t.live()
        });
        struct_of::<
            StructType,
            SequenceContainerOfImplFieldType,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            TupleVector<SequenceContainerOfImplFieldType>,
        >(struct_type_domain, t_2.live());
    }
    let _struct_type_domain = rt::guard(struct_type_domain);
    // arraytype ::= fieldtype
    rt::local!(array_type_domain, AggregateOfImplYes);
    {
        rt::temp!(t, AggregateOfImplConstructorOfClosure);
        AggregateOfImplConstructorOfClosure::construct_copy(t.p(), field_type_domain);
        struct_of::<
            ArrayType,
            AggregateOfImplConstructorOfClosure,
            TupleElementOfImplCorpusTypeTuple,
            TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
        >(array_type_domain, t.live());
    }
    let _array_type_domain = rt::guard(array_type_domain);
    // functype ::= resulttype -> resulttype
    rt::local!(function_type_domain, AggregateOfImplValType);
    {
        rt::temp!(t, SequenceContainerOfImplConstructorOfClosureValType);
        rt::temp!(t_2, SequenceContainerOfImplConstructorOfClosureValType);
        SequenceContainerOfImplConstructorOfClosureValType::construct_copy(t.p(), result_type_domain);
        struct_of_function_type(function_type_domain, t.live(), {
            SequenceContainerOfImplConstructorOfClosureValType::construct_copy(t_2.p(), result_type_domain);
            t_2.live()
        });
    }
    let _function_type_domain = rt::guard(function_type_domain);
    // comptype ::= func functype | struct structtype | array arraytype
    rt::local!(comptype_domain, VariantOfImplFunctionType);
    {
        rt::temp!(t, AggregateOfImplValType);
        rt::temp!(t_2, AggregateOfImplFieldType);
        rt::temp!(t_3, AggregateOfImplYes);
        AggregateOfImplValType::construct_copy(t.p(), function_type_domain);
        variant_of_function_type(
            comptype_domain,
            t.live(),
            {
                AggregateOfImplFieldType::construct_copy(t_2.p(), struct_type_domain);
                t_2.live()
            },
            {
                AggregateOfImplYes::construct_copy(t_3.p(), array_type_domain);
                t_3.live()
            },
        );
    }
    let _comptype_domain = rt::guard(comptype_domain);
    // subtype ::= sub final? typeidx* comptype
    // supertype
    rt::local!(subtype_domain, MapImplBoolArbitraryImpl);
    {
        rt::temp!(t, VariantOfImplFunctionType);
        rt::temp!(t_2, ArbitraryImplBool);
        rt::temp!(t_3, ElementOfImpl<u32>);
        rt::temp!(t_4, InRangeImpl<u32>);
        rt::temp!(t_5, OneOfImplU32);
        VariantOfImplFunctionType::construct_copy(t.p(), comptype_domain);
        constructor_of_function_type(
            subtype_domain,
            t.live(),
            /* is_final */ {
                arbitrary_bool(t_2.p());
                t_2.live()
            },
            {
                one_of_u32(
                    t_5.p(),
                    {
                        just_2::<u32>(t_3.p(), NO_SUPER_TYPE.base.index);
                        t_3.live()
                    },
                    {
                        in_range::<u32>(t_4.p(), 0, MAX_INT as u32);
                        t_4.live()
                    },
                );
                t_5.live()
            },
        );
    }
    let _subtype_domain = rt::guard(subtype_domain);
    // rectype ::= rec subtype*
    // A single type declared outside any recursion group.
    // An actual recursion group of arbitrary size.
    rt::local!(recgroup_domain, OneOfImplRecursionGroup);
    {
        rt::temp!(t, MapImplBoolArbitraryImpl);
        rt::temp!(t_2, SequenceContainerOfImplConstructorOfClosureSubType);
        rt::temp!(t_3, SequenceContainerOfImplConstructorOfClosureSubType);
        rt::temp!(t_4, ElementOfImpl<bool, VectorBool>);
        rt::temp!(t_5, AggregateOfImplSubType);
        rt::temp!(t_6, MapImplBoolArbitraryImpl);
        rt::temp!(t_7, SequenceContainerOfImplConstructorOfClosureSubType);
        rt::temp!(t_8, ElementOfImpl<bool, VectorBool>);
        rt::temp!(t_9, AggregateOfImplSubType);
        struct_of_2::<
            RecursionGroup,
            SequenceContainerOfImplConstructorOfClosureSubType,
            ElementOfImpl<bool, VectorBool>,
            TupleVariant,
            TupleSubTypeSequenceContainerOfImpl,
        >(
            t_5.p(),
            {
                SequenceContainerOfImplConstructorOfClosureSubType::construct_copy(
                    t_3.p(),
                    ContainerOfImplBaseSubType::with_size(
                        {
                            vector_of::<
                                SubType,
                                MapImplBoolArbitraryImpl,
                                list<
                                    TupleElementOfImplCorpusTypeVariantList,
                                    allocator<TupleElementOfImplCorpusTypeVariantList>,
                                >,
                                bool,
                                optional<bool>,
                            >(t_2.p(), {
                                MapImplBoolArbitraryImpl::construct_copy(t.p(), subtype_domain);
                                t.live()
                            });
                            t_2.live()
                        } as *mut ContainerOfImplBaseSubType,
                        1,
                    ),
                );
                t_3.live()
            },
            {
                just_bool(t_4.p(), true);
                t_4.live()
            },
        );
        one_of::<OneOfImplRecursionGroup, AggregateOfImplSubType, AggregateOfImplSubType>(
            recgroup_domain,
            t_5.live(),
            {
                struct_of_2::<
                    RecursionGroup,
                    SequenceContainerOfImplConstructorOfClosureSubType,
                    ElementOfImpl<bool, VectorBool>,
                    TupleVariant,
                    TupleSubTypeSequenceContainerOfImpl,
                >(
                    t_9.p(),
                    {
                        vector_of::<
                            SubType,
                            MapImplBoolArbitraryImpl,
                            list<
                                TupleElementOfImplCorpusTypeVariantList,
                                allocator<TupleElementOfImplCorpusTypeVariantList>,
                            >,
                            bool,
                            optional<bool>,
                        >(t_7.p(), {
                            MapImplBoolArbitraryImpl::construct_copy(t_6.p(), subtype_domain);
                            t_6.live()
                        });
                        t_7.live()
                    },
                    {
                        just_bool(t_8.p(), false);
                        t_8.live()
                    },
                );
                t_9.live()
            },
        );
    }
    let _recgroup_domain = rt::guard(recgroup_domain);
    rt::local!(module_domain, AggregateOfImplRecursionGroup);
    {
        rt::temp!(t, OneOfImplRecursionGroup);
        rt::temp!(t_2, SequenceContainerOfImplRecursionGroup);
        vector_of::<
            RecursionGroup,
            OneOfImplRecursionGroup,
            list<VariantVariant, allocator<VariantVariant>>,
            bool,
            optional<bool>,
        >(t_2.p(), {
            OneOfImplRecursionGroup::construct_copy(t.p(), recgroup_domain);
            t.live()
        });
        struct_of::<
            Module,
            SequenceContainerOfImplRecursionGroup,
            TupleList<list<VariantVariant, allocator<VariantVariant>>>,
            TupleVector<SequenceContainerOfImplRecursionGroup>,
        >(module_domain, t_2.live());
    }
    let _module_domain = rt::guard(module_domain);
    *ret = Domain::<Module>::new::<
        AggregateOfImplRecursionGroup,
        TupleList<list<VariantVariant, allocator<VariantVariant>>>,
    >(module_domain as *mut DomainBaseModule);
}

impl TypeCanonicalizerTest {
    // Fuzz tests.

    pub unsafe fn test_canonicalization(this: *mut Self, test_modules: *const vector<Module, allocator<Module>>) {
        // For each test, reset the type canonicalizer such that individual inputs are
        // independent of each other.
        Self::reset(this);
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
        let mut begin = vector::<Module, allocator<Module>>::begin(test_modules);
        let end = vector::<Module, allocator<Module>>::end(test_modules);
        while !eq_wrap_iter_wrap_iter::<Module>(begin, end) {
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
                Module::fixup(&raw mut test_module);
                rt::object!(builder = WasmModuleBuilder::construct(&raw mut (*this).zone));
                Module::build_types(&raw const test_module, &raw mut (*this).zone, builder);
                let mut buffer = ZoneBuffer::new(&raw mut (*this).zone, ZoneBuffer::INITIAL_SIZE);
                WasmModuleBuilder::write_to(builder, &raw mut buffer);
                let mut detected_features = WasmDetectedFeatures::new();
                let validate_module = true;
                rt::object!(
                    Result<shared_ptr<WasmModule>>,
                    result = decode_wasm_module(
                        (*this).enabled_features,
                        vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
                        validate_module,
                        &raw mut detected_features
                    )
                );
                // If this fails due to too many types, we need to constrain vector sizes in
                // the fuzzer domains.
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(result)),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl_string(
                                t.live(),
                                WasmError::message(Result::<shared_ptr<WasmModule>>::error(result)),
                            ) as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::FatalFailure,
                                string_view::of(c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc"),
                                801,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"result.ok()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
                rt::scoped!(
                    shared_ptr<WasmModule>,
                    module = <shared_ptr<WasmModule>>::new_move(Result::<shared_ptr<WasmModule>>::value_move(result))
                );
                let mut total_types: usize = 0;
                for rec_group in rt::each(
                    vector::<RecursionGroup, allocator<RecursionGroup>>::begin_mut(&raw mut test_module.rec_groups).__i,
                    vector::<RecursionGroup, allocator<RecursionGroup>>::end_mut(&raw mut test_module.rec_groups).__i,
                ) {
                    total_types = total_types
                        .wrapping_add(vector::<SubType, allocator<SubType>>::size(&raw const (*rec_group).types));
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"module->types.size()".as_ptr(),
                        c"total_types".as_ptr(),
                        &vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*module.arrow()).types),
                        &raw const total_types,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                807,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                let mut num_previous_types: usize = 0;
                for rec_group in rt::each(
                    vector::<RecursionGroup, allocator<RecursionGroup>>::begin_mut(&raw mut test_module.rec_groups).__i,
                    vector::<RecursionGroup, allocator<RecursionGroup>>::end_mut(&raw mut test_module.rec_groups).__i,
                ) {
                    // Skip empty recursion groups; they do not get a canonical ID assigned,
                    // so we cannot check anything for them (except that they do not confuse
                    // canonicalization of surrounding types or groups).
                    if vector::<SubType, allocator<SubType>>::empty(&raw const (*rec_group).types) {
                        continue;
                    }
                    RecursionGroup::canonicalize_indexes(rec_group, &raw const canonical_indexes);
                    // The total number of types must be within V8_MAX_WASM_TYPES.
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        cmp_helper_ge_u32_usize(
                            &raw mut gtest_ar,
                            c"kMaxUInt32".as_ptr(),
                            c"num_previous_types".as_ptr(),
                            MAX_UINT32_STATIC.p(),
                            &raw const num_previous_types,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                    821,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                            return;
                        }
                    }
                    let first_type_id =
                        ModuleTypeIndex { base: TypeIndex { index: checked_cast_u32_usize(num_previous_types) } };
                    num_previous_types = num_previous_types
                        .wrapping_add(vector::<SubType, allocator<SubType>>::size(&raw const (*rec_group).types));
                    let mut first_canonical_id = WasmModule::canonical_type_id(module.arrow(), first_type_id);
                    let mut i: u32 = 1;
                    while (i as usize) < vector::<SubType, allocator<SubType>>::size(&raw const (*rec_group).types) {
                        // Canonical IDs are consecutive within the recursion group.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<CanonicalTypeIndex, CanonicalTypeIndex>(
                                &raw mut gtest_ar,
                                c"CanonicalTypeIndex{first_canonical_id.index + i}".as_ptr(),
                                c"module->canonical_type_id( ModuleTypeIndex{first_type_id.index + i})".as_ptr(),
                                &CanonicalTypeIndex {
                                    base: TypeIndex { index: first_canonical_id.base.index.wrapping_add(i) },
                                },
                                &WasmModule::canonical_type_id(
                                    module.arrow(),
                                    ModuleTypeIndex {
                                        base: TypeIndex { index: first_type_id.base.index.wrapping_add(i) },
                                    },
                                ),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::FatalFailure,
                                        c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                        832,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                                return;
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    let mut i: u32 = 0;
                    while (i as usize) < vector::<SubType, allocator<SubType>>::size(&raw const (*rec_group).types) {
                        let canonical_id = CanonicalTypeIndex {
                            base: TypeIndex { index: first_canonical_id.base.index.wrapping_add(i) },
                        };
                        // This canonical ID can be used by successive recgroups.
                        vector::<u32, allocator<u32>>::push_back_copy(
                            &raw mut canonical_indexes,
                            canonical_id.base.index,
                        );
                        // Verify that the canonicalized subtype is recognized as a heap subtype
                        // of its canonical supertype (and not vice versa).
                        let subtype =
                            vector::<SubType, allocator<SubType>>::index_mut(&raw mut (*rec_group).types, i as usize)
                                as *const SubType;
                        if (*subtype).supertype != NO_SUPER_TYPE.base.index {
                            let canonical_supertype = CanonicalTypeIndex {
                                base: TypeIndex {
                                    index: if (*subtype).supertype_in_recgroup.base.base.base.base.base.has_value() {
                                        first_canonical_id.base.index.wrapping_add(*optional::<u32>::value(
                                            &raw const (*subtype).supertype_in_recgroup,
                                        ))
                                    } else {
                                        (*subtype).supertype
                                    },
                                },
                            };
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(
                                            TypeCanonicalizer::is_heap_subtype(
                                                get_type_canonicalizer(),
                                                canonical_id,
                                                canonical_supertype
                                            )
                                        ),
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
                                            TestPartResultType::FatalFailure,
                                            string_view::of(
                                                c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc",
                                            ),
                                            849,
                                            string::to_string_view({
                                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"GetTypeCanonicalizer()->IsHeapSubtype( canonical_id, canonical_supertype)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                            {
                                rt::scoped!(
                                    AssertionResultExpectation,
                                    gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::from_bool(
                                            TypeCanonicalizer::is_heap_subtype(
                                                get_type_canonicalizer(),
                                                canonical_supertype,
                                                canonical_id
                                            )
                                        ),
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
                                            TestPartResultType::FatalFailure,
                                            string_view::of(
                                                c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc",
                                            ),
                                            851,
                                            string::to_string_view({
                                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"GetTypeCanonicalizer()->IsHeapSubtype( canonical_supertype, canonical_id)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                t_2.live()
                                            }),
                                        );
                                        AssertHelper::assign(t_3.live(), a);
                                    }
                                    return;
                                }
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    let mut recgroup_str = rt::room!(string);
                    {
                        rt::temp!(t, ostringstream);
                        ostringstream::construct(t.p());
                        ostringstream::str_move(
                            &raw mut recgroup_str,
                            shl_4::<ostringstream, *const RecursionGroup, RecursionGroup>(t.live(), rec_group),
                        );
                    }
                    let _recgroup_str = rt::guard(&raw mut recgroup_str);
                    let pair { first: it, second: added } = {
                        rt::temp!(t, pair<string, CanonicalTypeIndex>);
                        make_pair_string_ref::<CanonicalTypeIndex>(
                            t.p(),
                            &raw mut recgroup_str,
                            &raw mut first_canonical_id,
                        );
                        MapCanonicalTypeIndex::insert_pair(canonical_types, t.live())
                    };
                    if added {
                        // If this is a new recgroup, check that it gets a unique canonical ID
                        // (we do not accidentally canonicalize different types).
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(
                                        UnorderedSetCanonicalTypeIndex::insert_copy(
                                            &raw mut seen_canonical_indexes,
                                            &raw const first_canonical_id
                                        )
                                        .second
                                    ),
                                    expected_result: true
                                }
                            );
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_2, Message);
                                    let mut t_3 = rt::room!(PrintRecgroupsWithSameId);
                                    rt::temp!(t_4, string);
                                    rt::temp!(t_5, AssertHelper);
                                    Message::construct(t_2.p());
                                    let a = Message::shl_2::<*const PrintRecgroupsWithSameId>(
                                        Message::shl_i8_array::<4>(
                                            Message::shl_canonical_type_index(
                                                Message::shl_i8_array::<29>(
                                                    Message::shl_i8_array::<52>(
                                                        t_2.live(),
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
                                            t_3 = PrintRecgroupsWithSameId {
                                                canonical_types: canonical_types,
                                                index: first_canonical_id,
                                            };
                                            &raw const t_3
                                        },
                                    ) as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_5.p(),
                                        TestPartResultType::FatalFailure,
                                        string_view::of(c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc"),
                                        860,
                                        string::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_4.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"seen_canonical_indexes.insert(first_canonical_id).second".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_4.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_5.live(), a);
                                }
                                return;
                            }
                        }
                    } else {
                        // If this recgroup equals an existing one, we should get the same
                        // canonical ID.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<CanonicalTypeIndex, CanonicalTypeIndex>(
                                &raw mut gtest_ar,
                                c"it->second".as_ptr(),
                                c"first_canonical_id".as_ptr(),
                                &raw const (*MapIteratorCanonicalTypeIndex::arrow(&raw const it)).second,
                                &raw const first_canonical_id,
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_2, Message);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::construct(t_2.p());
                                    let a = Message::shl_string(
                                        Message::shl_i8_array::<47>(
                                            t_2.live(),
                                            rt::literal(b"Identical recgroups should get canonicalized:\n\0"),
                                        ),
                                        &raw const recgroup_str,
                                    ) as *const Message;
                                    AssertHelper::construct(
                                        t_3.p(),
                                        TestPartResultType::FatalFailure,
                                        c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                        868,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_3.live(), a);
                                }
                                return;
                            }
                        }
                    }
                }
            }
            __wrap_iter::<*const Module>::inc(&raw mut begin);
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
        *RegistrationToken::assign_module(&mut RegistrationToken { _empty: 0 }, {
            RegistrationModule::with_domains_move::<
                TupleModule,
                SequenceContainerOfImplModule,
                TupleList<list<CopyableAny, allocator<CopyableAny>>>,
                TupleVector<SequenceContainerOfImplModule>,
            >(
                t_7.p(),
                {
                    get_registration_with_fixture::<
                        TypeCanonicalizerTest,
                        DefaultRegistrationBase1<vector<Module, allocator<Module>>>,
                    >(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"TypeCanonicalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_5.p() = string::with_s(c"TestCanonicalization".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_5.live()
                        },
                        {
                            *t_6.p() = string::with_s(
                                c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        },
                        876,
                        rt::MemberFn::new(
                            TypeCanonicalizerTest::test_canonicalization
                                as unsafe fn(*mut TypeCanonicalizerTest, *const vector<Module, allocator<Module>>),
                        ),
                    );
                    t_2.live()
                },
                {
                    vector_of_domain::<
                        Module,
                        unsafe fn(*mut Module, *mut TypedDomainConcept<Module>, BitGenRef),
                        unsafe fn(*mut Module, *const TypedDomainConcept<Module>, *const CopyableAny),
                        AggregateOfImplRecursionGroup,
                    >(t_3.p(), {
                        arbitrary_module(t_4.p());
                        t_4.live()
                    });
                    t_3.live()
                },
            );
            t_7.live()
        })
    };
}
