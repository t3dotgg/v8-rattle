// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/type-canonicalization-fuzztest.cc

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy, New};
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListVariant,
};
use crate::lib::map::{MapCanonicalTypeIndex, __map_const_iterator, __map_iterator, ne_tree_const_iterator};
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::optional::{OptionalDestructBaseTrue, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string, shl_2};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorStringValueTypeCanonicalTypeIndex, TreeIteratorCanonicalTypeIndex, __tree_node};
use crate::lib::tuple::{tuple, tuple_2};
use crate::lib::unordered_set::UnorderedSetCanonicalTypeIndex;
use crate::lib::utility::{
    PairStringBasicStringConstCanonicalTypeIndex, PairStringValueTypeTreeIteratorMapIteratorCanonicalTypeIndex,
    make_pair_string,
};
use crate::lib::variant::{
    AccessBase, CopyAssignmentStructType, CopyAssignmentU32GenericKind, GetAlt_8, ImplFunctionType, VariantStructType,
    VariantU32GenericKind, get_2, get_3, get_if_3, get_if_4, get_if_5, get_v_3, holds_alternative_2, visit,
    visit_function_type, visit_val_type,
};
use crate::lib::vector::{
    VectorFieldTypeAllocator, VectorModuleAllocator, VectorRecursionGroupAllocator, VectorRefTypeKind,
    VectorSubTypeAllocator, VectorSubTypePtrAllocator, VectorTypeDefinition, VectorU32Allocator,
    VectorValTypeAllocator,
};
use crate::opaque::{SharedFlagTag, ValueTypeCanonicalTypeIndex};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::container_utils::Call;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{Vector, vector_of_ref};
use crate::src::codegen::signature::SignatureBuilderFunctionSig;
use crate::src::common::globals::{MAX_INT, MAX_UINT32_STATIC};
use crate::src::compiler::js_operator;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::handles::handles::PrintArrayType;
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
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::src::wasm::wasm_subtyping::is_heap_subtype_of;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple, VariantRefType, get,
    get_if_u32, visit_ref_type_kind_closure, visit_value_type_closure,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplGenericKind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_u32_usize;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary_bool, constructor_of, constructor_of_ref_type, constructor_of_sub_type, element_of, element_of_2,
    element_of_array, in_range, just, just_2, one_of, one_of_u32, struct_of, struct_of_3, struct_of_function_type,
    struct_of_num_type, variant_of_function_type, variant_of_generic_kind_2, variant_of_num_type_2, vector_of,
    vector_of_domain,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapterVtable, GoogleTestFixtureAdapterVtable_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplFieldTypeAggregateOfImpl,
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, AggregateOfImplRecursionGroup, AggregateOfImplSubType,
    AggregateOfImplValType, AggregateOfImplValueType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImplBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseSubType, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBaseModuleAggregateOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConceptVtable;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplNullability, MapImplNumType, MapImplNumTypeVariant, MapImplU32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplRecursionGroup, OneOfImplU32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase_2, RegistrationModuleVectorDefaultRegistrationBase,
    RegistrationModuleVectorRegistrationWithDomainsBase, get_registration_with_fixture,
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
pub unsafe fn print_array_type<T: Copy>(os: *mut basic_ostream, t: *const T) -> *mut basic_ostream
where
    T: Print,
{
    <T as Print>::print(t, os);
    os
}

impl PrintArrayType<*const ArrayType, ArrayType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, t: *const ArrayType) -> Self { print_array_type::<ArrayType>(os, t) }
}

impl PrintArrayType<*const FieldType, FieldType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, t: *const FieldType) -> Self { print_array_type::<FieldType>(os, t) }
}

impl PrintArrayType<*const FunctionType, FunctionType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, t: *const FunctionType) -> Self { print_array_type::<FunctionType>(os, t) }
}

impl PrintArrayType<*const NumType, NumType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, t: *const NumType) -> Self { print_array_type::<NumType>(os, t) }
}

impl PrintArrayType<*const RecursionGroup, RecursionGroup> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, t: *const RecursionGroup) -> Self { print_array_type::<RecursionGroup>(os, t) }
}

impl PrintArrayType<*const RefType, RefType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, t: *const RefType) -> Self { print_array_type::<RefType>(os, t) }
}

impl PrintArrayType<*const StructType, StructType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, t: *const StructType) -> Self { print_array_type::<StructType>(os, t) }
}

impl PrintArrayType<*const SubType, SubType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, t: *const SubType) -> Self { print_array_type::<SubType>(os, t) }
}

impl PrintArrayType<*const ValType, ValType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, t: *const ValType) -> Self { print_array_type::<ValType>(os, t) }
}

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
    pub heap_type: VariantU32GenericKind,
    pub shared: StrongAlias<SharedFlagTag, bool>,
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
        heap_type: VariantU32GenericKind,
        shared: StrongAlias<SharedFlagTag, bool>,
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
    pub unsafe fn fixup_ref_type(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32) {
        let index =
            get_if_4::<VariantU32GenericKind, u32, 1, u32, CopyAssignmentU32GenericKind>(&raw mut (*this).heap_type);
        if index.is_null() {
            // Abstract heap types never have a `RefTypeKind` or recgroup offset.
            return;
        }
        // Restrict the index to anything until the end of the current rec group.
        *index = rt::rem(*index, checked_cast_u32_usize(VectorRefTypeKind::size(available_ref_types)));
        // Populate the ref type kind, which is encoded in the `ValueType` returned
        // by `value_type()`.
        (*this).ref_type_kind = *VectorRefTypeKind::index_const(available_ref_types, *index as usize);
        if *index >= recgroup_start {
            (*this).index_in_recgroup = optional::<u32>::from_v((*index).wrapping_sub(recgroup_start));
        } else {
            // `this` may have been copied from a supertype in an earlier recgroup;
            // clear any inherited intra-recgroup offset.
            OptionalDestructBaseTrue::<u32>::reset(&raw mut (*this).index_in_recgroup.base.base.base.base.base.base);
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        if (*this).index_in_recgroup.base.base.base.base.base.has_value() {
            return;
        }
        let index =
            get_if_4::<VariantU32GenericKind, u32, 1, u32, CopyAssignmentU32GenericKind>(&raw mut (*this).heap_type);
        if !index.is_null() {
            // Update the index to the canonical index from a previous recgroup.
            *index = *VectorU32Allocator::index_const(canonical_indexes, *index as usize);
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
        ValueType::generic(*get(&raw const (*this).heap_type), (*this).nullable, (*this).shared)
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        if !matches!((*this).nullable, Nullability::NonNullable) {
            print_str(os, c"null ".as_ptr());
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const (*this).shared) {
            print_str(os, c"shared ".as_ptr());
        }
        if (*this).index_in_recgroup.base.base.base.base.base.has_value() {
            basic_ostream::shl_u32(
                print_str(os, c"recref ".as_ptr()),
                *optional::<u32>::value(&raw const (*this).index_in_recgroup),
            );
        } else {
            let index = get_if_u32(&raw const (*this).heap_type);
            if !index.is_null() {
                basic_ostream::shl_u32(print_str(os, c"ref ".as_ptr()), *index);
            } else {
                {
                    let mut t = rt::room!(ValueType);
                    rt::temp!(t_2, basic_string<i8>);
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

pub trait Print: Sized {
    unsafe fn print(this: *const Self, os: *mut basic_ostream);
}

impl Print for RefType {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { RefType::print(this, os) }
}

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
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        {
            rt::temp!(t, basic_string<i8>);
            ValueTypeBase::name(t.p(), &raw const (*this).type_.base);
            print_string(os, t.live());
        }
    }

    #[inline]
    pub unsafe fn value_type(self) -> ValueType { self.type_ }
}

impl Print for NumType {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { NumType::print(this, os) }
}

/// `valtype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValType {
    pub base: VariantRefType,
}

impl ValType {
    #[inline]
    pub unsafe fn new(v: VariantRefType) -> Self { Self { base: v } }

    #[inline]
    pub unsafe fn fixup_ref_type(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32) {
        let ref_type = get_if_3::<VariantRefType, RefType, ()>(this as *mut VariantRefType);
        if !ref_type.is_null() {
            RefType::fixup_ref_type(ref_type, available_ref_types, recgroup_start);
        } else {
            NumType::fixup(get_2::<VariantRefType, NumType, 0, ()>(this as *mut VariantRefType));
        }
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        super_val: *const Self,
        variance: Variance,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
    ) {
        let super_ref = get_if_5::<VariantRefType, RefType, 1>(super_val as *const VariantRefType);
        let sub_ref = get_if_3::<VariantRefType, RefType, ()>(this as *mut VariantRefType);
        if !super_ref.is_null() && !sub_ref.is_null() && !matches!(variance, Variance::Invariant) {
            RefType::adapt_to_supertype(sub_ref, super_ref, variance, available_ref_types, previous_types);
            return;
        }
        // Numeric types and invariant positions must match the supertype's value
        // type; also fall back to copying if only one of the two is a `RefType`.
        *this = *super_val;
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        let ref_type = get_if_3::<VariantRefType, RefType, ()>(this as *mut VariantRefType);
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
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        visit_val_type::<ValTypePrintClosure>(&mut ValTypePrintClosure { os }, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValTypePrintClosure {
    pub os: *mut basic_ostream,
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

impl Call<NumType, ValueType, NumType, 0, 0, 0> for ValueTypeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: NumType) -> ValueType { ValueTypeClosure::call_num_type(this, t) }
}

impl Call<*const RefType, ValueType, RefType, 0, 0, 0> for ValueTypeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *const RefType) -> ValueType { ValueTypeClosure::call_ref_type(this, t) }
}

impl Print for ValType {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { ValType::print(this, os) }
}

impl<t_auto: Copy> js_operator::Call<*const t_auto, t_auto, 0, 0, ()> for ValTypePrintClosure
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
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).val_type = (*p1).val_type;
        (*this).mutability = (*p1).mutability;
        this
    }
}

impl AssignMove<*mut FieldType, (), ()> for FieldType {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { FieldType::assign_move(this, p1) }
}

impl FieldType {
    #[inline]
    pub unsafe fn fixup_ref_type(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32) {
        ValType::fixup_ref_type(&raw mut (*this).val_type, available_ref_types, recgroup_start);
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        super_field: *const Self,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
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
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        ValType::canonicalize_indexes(&raw mut (*this).val_type, canonical_indexes);
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(os, if (*this).mutability { c"mut ".as_ptr() } else { rt::EMPTY.as_ptr() });
        visit_val_type::<FieldTypePrintClosure>(&mut FieldTypePrintClosure { os }, &raw const (*this).val_type);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypePrintClosure {
    pub os: *mut basic_ostream,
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

impl Print for FieldType {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { FieldType::print(this, os) }
}

impl<t_auto: Copy> js_operator::Call<*const t_auto, t_auto, 0, 0, ()> for FieldTypePrintClosure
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
    pub field_types: VectorFieldTypeAllocator,
}

impl StructType {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { field_types: VectorFieldTypeAllocator::new_move(&raw mut (*p1).field_types) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorFieldTypeAllocator::construct_copy_vector_4::<29>(
            &raw mut (*this).field_types,
            &raw const (*p1).field_types,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorFieldTypeAllocator::assign_move(&raw mut (*this).field_types, &raw mut (*p1).field_types);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorFieldTypeAllocator::destroy(&raw mut (*this).field_types); }
}

impl New<*mut StructType, false, (), (), (), false> for StructType {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { StructType::new_move(p1) }
}

impl ConstructCopy<*const StructType, 0, (), (), (), (), (), (), (), (), (), (), 0> for StructType {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { StructType::construct_copy(this, p1) }
}

impl AssignMove<*mut StructType, (), ()> for StructType {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { StructType::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for StructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StructType::destroy(this) }
}

impl StructType {
    #[inline]
    pub unsafe fn fixup_ref_types(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32) {
        for field_type in rt::each(
            VectorFieldTypeAllocator::begin(&raw mut (*this).field_types).__i,
            VectorFieldTypeAllocator::end(&raw mut (*this).field_types).__i,
        ) {
            FieldType::fixup_ref_type(field_type, available_ref_types, recgroup_start);
        }
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
    ) {
        // Struct subtyping allows depth subtyping on existing fields and width
        // subtyping by appending extra fields (which remain at the end of
        // `field_types` if `field_types.size() > supertype.field_types.size()`).
        let generated_fields = VectorFieldTypeAllocator::size(&raw const (*this).field_types)
            .min(VectorFieldTypeAllocator::size(&raw const (*supertype).field_types));
        for i in 0..generated_fields {
            FieldType::adapt_to_supertype(
                VectorFieldTypeAllocator::index(&raw mut (*this).field_types, i),
                VectorFieldTypeAllocator::index_const(&raw const (*supertype).field_types, i),
                available_ref_types,
                previous_types,
            );
        }
        if VectorFieldTypeAllocator::size(&raw const (*this).field_types)
            < VectorFieldTypeAllocator::size(&raw const (*supertype).field_types)
        {
            VectorFieldTypeAllocator::insert_with_last_field_type(
                &raw mut (*this).field_types,
                __wrap_iter::<*const FieldType>::from_ptr(VectorFieldTypeAllocator::end(&raw mut (*this).field_types)),
                VectorFieldTypeAllocator::begin_const(&raw const (*supertype).field_types)
                    .add(generated_fields as isize),
                VectorFieldTypeAllocator::end_const(&raw const (*supertype).field_types),
            );
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        for field_type in rt::each(
            VectorFieldTypeAllocator::begin(&raw mut (*this).field_types).__i,
            VectorFieldTypeAllocator::end(&raw mut (*this).field_types).__i,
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
        let field_count = VectorFieldTypeAllocator::size(&raw const (*this).field_types) as u32;
        // Offsets are not used and never accessed, hence we can pass nullptr.
        let no_offsets: *mut u32 = std::ptr::null_mut::<u32>();
        let reps = Zone::allocate_array::<ValueType>(zone, field_count as usize);
        let mutabilities = Zone::allocate_array_2::<bool>(zone, field_count as usize);
        for i in 0..field_count {
            *reps.offset(i as isize) = ValType::value_type(
                &raw const (*VectorFieldTypeAllocator::index_const(&raw const (*this).field_types, i as usize))
                    .val_type,
            );
            *mutabilities.offset(i as isize) =
                (*VectorFieldTypeAllocator::index_const(&raw const (*this).field_types, i as usize)).mutability;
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
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            is_final,
            supertype,
        );
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(
            print_field_type::<FieldType>(
                print_str(os, c"struct(".as_ptr()),
                PrintIteratorRange::<__wrap_iter<*const FieldType>>::without_brackets(&mut print_collection::<
                    *const VectorFieldTypeAllocator,
                    __wrap_iter<*const FieldType>,
                    VectorFieldTypeAllocator,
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

pub trait FixupRefTypes: Sized {
    unsafe fn fixup_ref_types(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32);
}

impl FixupRefTypes for StructType {
    #[inline(always)]
    unsafe fn fixup_ref_types(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32) {
        StructType::fixup_ref_types(this, available_ref_types, recgroup_start)
    }
}

pub trait AdaptToSupertype: Sized {
    unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
    );
}

impl AdaptToSupertype for StructType {
    #[inline(always)]
    unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
    ) {
        StructType::adapt_to_supertype(this, supertype, available_ref_types, previous_types)
    }
}

pub trait CanonicalizeIndexes: Sized {
    unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator);
}

impl CanonicalizeIndexes for StructType {
    #[inline(always)]
    unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        StructType::canonicalize_indexes(this, canonical_indexes)
    }
}

pub trait RefTypeKind: Sized {
    unsafe fn ref_type_kind() -> value_type::RefTypeKind;
}

impl RefTypeKind for StructType {
    #[inline(always)]
    unsafe fn ref_type_kind() -> value_type::RefTypeKind { StructType::ref_type_kind() }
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

impl BuildType for StructType {
    #[inline(always)]
    unsafe fn build_type(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        StructType::build_type(this, zone, builder, is_final, supertype)
    }
}

impl Print for StructType {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { StructType::print(this, os) }
}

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
    pub unsafe fn fixup_ref_types(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32) {
        ValType::fixup_ref_type(&raw mut (*this).field_type.val_type, available_ref_types, recgroup_start);
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
    ) {
        FieldType::adapt_to_supertype(
            &raw mut (*this).field_type,
            &raw const (*supertype).field_type,
            available_ref_types,
            previous_types,
        );
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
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
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            is_final,
            supertype,
        );
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(
            print_array_type::<FieldType>(print_str(os, c"array(".as_ptr()), &raw const (*this).field_type),
            c")".as_ptr(),
        );
    }
}

impl RefTypeKind for ArrayType {
    #[inline(always)]
    unsafe fn ref_type_kind() -> value_type::RefTypeKind { ArrayType::ref_type_kind() }
}

impl FixupRefTypes for ArrayType {
    #[inline(always)]
    unsafe fn fixup_ref_types(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32) {
        ArrayType::fixup_ref_types(this, available_ref_types, recgroup_start)
    }
}

impl AdaptToSupertype for ArrayType {
    #[inline(always)]
    unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
    ) {
        ArrayType::adapt_to_supertype(this, supertype, available_ref_types, previous_types)
    }
}

impl CanonicalizeIndexes for ArrayType {
    #[inline(always)]
    unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        ArrayType::canonicalize_indexes(this, canonical_indexes)
    }
}

impl BuildType for ArrayType {
    #[inline(always)]
    unsafe fn build_type(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        ArrayType::build_type(this, zone, builder, is_final, supertype)
    }
}

impl Print for ArrayType {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { ArrayType::print(this, os) }
}

/// `functype` in the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionType {
    pub params: VectorValTypeAllocator,
    pub returns: VectorValTypeAllocator,
}

impl FunctionType {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            params: VectorValTypeAllocator::new_move(&raw mut (*p1).params),
            returns: VectorValTypeAllocator::new_move(&raw mut (*p1).returns),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorValTypeAllocator::construct_copy(&raw mut (*this).params, &raw const (*p1).params);
        VectorValTypeAllocator::construct_copy(&raw mut (*this).returns, &raw const (*p1).returns);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorValTypeAllocator::assign_move(&raw mut (*this).params, &raw mut (*p1).params);
        VectorValTypeAllocator::assign_move(&raw mut (*this).returns, &raw mut (*p1).returns);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorValTypeAllocator::destroy(&raw mut (*this).returns);
        VectorValTypeAllocator::destroy(&raw mut (*this).params);
    }
}

impl New<*mut FunctionType, false, (), (), (), false> for FunctionType {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { FunctionType::new_move(p1) }
}

impl ConstructCopy<*const FunctionType, 0, (), (), (), (), (), (), (), (), (), (), 0> for FunctionType {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { FunctionType::construct_copy(this, p1) }
}

impl AssignMove<*mut FunctionType, (), ()> for FunctionType {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { FunctionType::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for FunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FunctionType::destroy(this) }
}

impl FunctionType {
    #[inline]
    pub unsafe fn ref_type_kind() -> value_type::RefTypeKind { value_type::RefTypeKind::Function }

    #[inline]
    pub unsafe fn fixup_ref_types(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32) {
        for t in rt::each(
            VectorValTypeAllocator::begin(&raw mut (*this).params).__i,
            VectorValTypeAllocator::end(&raw mut (*this).params).__i,
        ) {
            ValType::fixup_ref_type(t, available_ref_types, recgroup_start);
        }
        for t in rt::each(
            VectorValTypeAllocator::begin(&raw mut (*this).returns).__i,
            VectorValTypeAllocator::end(&raw mut (*this).returns).__i,
        ) {
            ValType::fixup_ref_type(t, available_ref_types, recgroup_start);
        }
    }

    #[inline]
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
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
        sub_vec: *mut VectorValTypeAllocator,
        super_vec: *const VectorValTypeAllocator,
        variance: Variance,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
    ) {
        // Adapt the overlapping prefix and resize to match the supertype's arity.
        let generated = VectorValTypeAllocator::size(sub_vec).min(VectorValTypeAllocator::size(super_vec));
        for i in 0..generated {
            ValType::adapt_to_supertype(
                VectorValTypeAllocator::index(sub_vec, i),
                VectorValTypeAllocator::index_const(super_vec, i),
                variance,
                available_ref_types,
                previous_types,
            );
        }
        if VectorValTypeAllocator::size(sub_vec) > VectorValTypeAllocator::size(super_vec) {
            VectorValTypeAllocator::erase_wrap_iter(
                sub_vec,
                __wrap_iter::<*const ValType>::from_ptr(
                    VectorValTypeAllocator::begin(sub_vec).add(VectorValTypeAllocator::size(super_vec) as isize),
                ),
                __wrap_iter::<*const ValType>::from_ptr(VectorValTypeAllocator::end(sub_vec)),
            );
        } else if VectorValTypeAllocator::size(sub_vec) < VectorValTypeAllocator::size(super_vec) {
            VectorValTypeAllocator::insert_with_last_val_type(
                sub_vec,
                __wrap_iter::<*const ValType>::from_ptr(VectorValTypeAllocator::end(sub_vec)),
                VectorValTypeAllocator::begin_const(super_vec).add(generated as isize),
                VectorValTypeAllocator::end_const(super_vec),
            );
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        for t in rt::each(
            VectorValTypeAllocator::begin(&raw mut (*this).params).__i,
            VectorValTypeAllocator::end(&raw mut (*this).params).__i,
        ) {
            ValType::canonicalize_indexes(t, canonical_indexes);
        }
        for t in rt::each(
            VectorValTypeAllocator::begin(&raw mut (*this).returns).__i,
            VectorValTypeAllocator::end(&raw mut (*this).returns).__i,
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
        let mut sig_builder = SignatureBuilderFunctionSig::new(
            zone,
            VectorValTypeAllocator::size(&raw const (*this).returns),
            VectorValTypeAllocator::size(&raw const (*this).params),
        );
        for param in rt::values(
            VectorValTypeAllocator::begin_const(&raw const (*this).params).__i,
            VectorValTypeAllocator::end_const(&raw const (*this).params).__i,
        ) {
            SignatureBuilderFunctionSig::add_param(&raw mut sig_builder, ValType::value_type(&raw const param));
        }
        for ret_ in rt::values(
            VectorValTypeAllocator::begin_const(&raw const (*this).returns).__i,
            VectorValTypeAllocator::end_const(&raw const (*this).returns).__i,
        ) {
            SignatureBuilderFunctionSig::add_return(&raw mut sig_builder, ValType::value_type(&raw const ret_));
        }
        let sig = SignatureBuilderFunctionSig::get(&raw const sig_builder);
        WasmModuleBuilder::force_add_signature(builder, sig, is_final, supertype);
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_str(
            print_field_type::<ValType>(
                print_str(
                    print_field_type::<ValType>(
                        print_str(os, c"func params (".as_ptr()),
                        PrintIteratorRange::<__wrap_iter<*const ValType>>::without_brackets(&mut print_collection::<
                            *const VectorValTypeAllocator,
                            __wrap_iter<*const ValType>,
                            VectorValTypeAllocator,
                        >(
                            &raw const (*this).params,
                        )),
                    ),
                    c") returns (".as_ptr(),
                ),
                PrintIteratorRange::<__wrap_iter<*const ValType>>::without_brackets(&mut print_collection::<
                    *const VectorValTypeAllocator,
                    __wrap_iter<*const ValType>,
                    VectorValTypeAllocator,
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

impl RefTypeKind for FunctionType {
    #[inline(always)]
    unsafe fn ref_type_kind() -> value_type::RefTypeKind { FunctionType::ref_type_kind() }
}

impl FixupRefTypes for FunctionType {
    #[inline(always)]
    unsafe fn fixup_ref_types(this: *mut Self, available_ref_types: *const VectorRefTypeKind, recgroup_start: u32) {
        FunctionType::fixup_ref_types(this, available_ref_types, recgroup_start)
    }
}

impl AdaptToSupertype for FunctionType {
    #[inline(always)]
    unsafe fn adapt_to_supertype(
        this: *mut Self,
        supertype: *const Self,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
    ) {
        FunctionType::adapt_to_supertype(this, supertype, available_ref_types, previous_types)
    }
}

impl CanonicalizeIndexes for FunctionType {
    #[inline(always)]
    unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        FunctionType::canonicalize_indexes(this, canonical_indexes)
    }
}

impl BuildType for FunctionType {
    #[inline(always)]
    unsafe fn build_type(
        this: *const Self,
        zone: *mut Zone,
        builder: *mut WasmModuleBuilder,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) {
        FunctionType::build_type(this, zone, builder, is_final, supertype)
    }
}

impl Print for FunctionType {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { FunctionType::print(this, os) }
}

pub unsafe fn print_function_type(os: *mut basic_ostream, type_: *const VariantStructType) -> *mut basic_ostream {
    // Call operator<< on the contained type.
    visit_function_type::<PrintFunctionTypeClosure>(&mut PrintFunctionTypeClosure { os }, type_);
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintFunctionTypeClosure {
    pub os: *mut basic_ostream,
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

impl<t_auto: Copy> js_operator::Call<*const t_auto, t_auto, 0, 0, ()> for PrintFunctionTypeClosure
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
    pub type_: VariantStructType,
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
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VariantStructType::construct_copy(&raw mut (*this).type_, &raw const (*p1).type_);
        (*this).is_final = (*p1).is_final;
        (*this).supertype = (*p1).supertype;
        (*this).supertype_in_recgroup = (*p1).supertype_in_recgroup;
        (*this).subtyping_depth = (*p1).subtyping_depth;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        VariantStructType::construct_move(&raw mut (*this).type_, &raw mut (*p1).type_);
        (*this).is_final = (*p1).is_final;
        (*this).supertype = (*p1).supertype;
        (*this).supertype_in_recgroup = (*p1).supertype_in_recgroup;
        (*this).subtyping_depth = (*p1).subtyping_depth;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VariantStructType::assign_move(&raw mut (*this).type_, &raw mut (*p1).type_);
        (*this).is_final = (*p1).is_final;
        (*this).supertype = (*p1).supertype;
        (*this).supertype_in_recgroup = (*p1).supertype_in_recgroup;
        (*this).subtyping_depth = (*p1).subtyping_depth;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VariantStructType::destroy(&raw mut (*this).type_); }
}

impl ConstructCopy<*const SubType, 0, (), (), (), (), (), (), (), (), (), (), 0> for SubType {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { SubType::construct_copy(this, p1) }
}

impl ConstructCopy<*mut SubType, 0, (), (), (), (), (), (), (), (), (), (), 0> for SubType {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { SubType::construct_move(this, p1) }
}

impl AssignMove<*mut SubType, (), ()> for SubType {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { SubType::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for SubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SubType::destroy(this) }
}

impl SubType {
    /// Construction only passes the first three fields.
    #[inline]
    pub unsafe fn construct(this: *mut Self, type_: *mut VariantStructType, is_final: bool, supertype: u32) {
        VariantStructType::construct_move(&raw mut (*this).type_, type_);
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
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
        mut recgroup_start: u32,
    ) {
        if (*this).supertype != NO_SUPER_TYPE.base.index {
            // Collect all valid non-final earlier types of the same kind and within
            // the maximum subtyping depth.
            let kind = Self::ref_type_kind(this);
            rt::object!(SmallVector<u32, 16>, candidates = <SmallVector<u32, 16>>::construct());
            let mut i: u32 = 0;
            while (i as usize) < VectorSubTypePtrAllocator::size(previous_types) {
                let cand = *VectorSubTypePtrAllocator::index_const(previous_types, i as usize);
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
                (*this).supertype = *<SmallVector<u32, 16>>::index(
                    candidates,
                    rt::rem((*this).supertype as usize, <SmallVector<u32, 16>>::size(candidates)),
                );
                let mut super_ = *VectorSubTypePtrAllocator::index_const(previous_types, (*this).supertype as usize);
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
    pub available_ref_types: *const VectorRefTypeKind,
    pub previous_types: *const VectorSubTypePtrAllocator,
}

impl SubTypeFixupClosure {
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize>(this: *const Self, t: *mut T)
    where
        T: AdaptToSupertype,
        AccessBase:
            GetAlt_8<FunctionType, StructType, ArrayType, CopyAssignmentStructType, N, T, *const ImplFunctionType>,
    {
        <T as AdaptToSupertype>::adapt_to_supertype(
            t,
            get_v_3::<VariantStructType, T, N>(&raw const (**(*this).super_).type_),
            (*this).available_ref_types,
            (*this).previous_types,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubTypeFixupClosure_2 {
    pub available_ref_types: *const VectorRefTypeKind,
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
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        if (*this).supertype != NO_SUPER_TYPE.base.index
            && !(*this).supertype_in_recgroup.base.base.base.base.base.has_value()
        {
            // Update the supertype index to the canonical index from an earlier
            // recgroup.
            (*this).supertype = *VectorU32Allocator::index_const(canonical_indexes, (*this).supertype as usize);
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
    pub canonical_indexes: *const VectorU32Allocator,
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
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        if (*this).is_final {
            print_str(os, c"final ".as_ptr());
        }
        if (*this).supertype_in_recgroup.base.base.base.base.base.has_value() {
            print_str(
                basic_ostream::shl_u32(
                    print_str(os, c"sub rec ".as_ptr()),
                    *optional::<u32>::value(&raw const (*this).supertype_in_recgroup),
                ),
                c" ".as_ptr(),
            );
        } else if (*this).supertype != NO_SUPER_TYPE.base.index {
            print_str(basic_ostream::shl_u32(print_str(os, c"sub ".as_ptr()), (*this).supertype), c" ".as_ptr());
        }
        print_function_type(os, &raw const (*this).type_);
    }
}

impl rt::Destroy for SubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubType) { SubType::destroy(this) }
}

impl<t_auto: Copy> Call<*const t_auto, value_type::RefTypeKind, t_auto, 0, 0, 0> for RefTypeKindClosure
where
    t_auto: RefTypeKind,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *const t_auto) -> value_type::RefTypeKind {
        RefTypeKindClosure::call::<t_auto>(this, t)
    }
}

impl<T: Copy, const N: usize> js_operator::Call<*mut T, T, 0, N, ()> for SubTypeFixupClosure
where
    T: AdaptToSupertype,
    AccessBase: GetAlt_8<FunctionType, StructType, ArrayType, CopyAssignmentStructType, N, T, *const ImplFunctionType>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut T) { SubTypeFixupClosure::call::<T, N>(this, t) }
}

impl<t_auto: Copy> js_operator::Call<*mut t_auto, t_auto, 0, 0, ()> for SubTypeFixupClosure_2
where
    t_auto: FixupRefTypes,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut t_auto) { SubTypeFixupClosure_2::call::<t_auto>(this, t) }
}

impl<t_auto: Copy> js_operator::Call<*mut t_auto, t_auto, 0, 0, ()> for CanonicalizeIndexesClosure
where
    t_auto: CanonicalizeIndexes,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut t_auto) { CanonicalizeIndexesClosure::call::<t_auto>(this, t) }
}

impl<t_auto: Copy> js_operator::Call<*const t_auto, t_auto, 0, 0, ()> for BuildTypeClosure
where
    t_auto: BuildType,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *const t_auto) { BuildTypeClosure::call::<t_auto>(this, t) }
}

impl Print for SubType {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { SubType::print(this, os) }
}

impl RefType {
    pub unsafe fn adapt_to_supertype(
        this: *mut Self,
        super_ref: *const Self,
        variance: Variance,
        available_ref_types: *const VectorRefTypeKind,
        previous_types: *const VectorSubTypePtrAllocator,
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
        let sub_idx =
            get_if_4::<VariantU32GenericKind, u32, 1, u32, CopyAssignmentU32GenericKind>(&raw mut (*this).heap_type);
        if !sub_idx.is_null() {
            rt::object!(SmallVector<u32, 8>, candidates = <SmallVector<u32, 8>>::construct_3());
            let super_idx = get_if_u32(&raw const (*super_ref).heap_type);
            if !super_idx.is_null() {
                <SmallVector<u32, 8>>::push_back(candidates, *super_idx);
                if matches!(variance, Variance::Covariant) {
                    // Collect all earlier types that transitively have `*super_idx` as a
                    // supertype.
                    let mut i = (*super_idx).wrapping_add(1);
                    while (i as usize) < VectorSubTypePtrAllocator::size(previous_types) {
                        let mut cur = (**VectorSubTypePtrAllocator::index_const(previous_types, i as usize)).supertype;
                        while cur != NO_SUPER_TYPE.base.index {
                            if cur == *super_idx {
                                <SmallVector<u32, 8>>::push_back(candidates, i);
                                break;
                            }
                            cur = (**VectorSubTypePtrAllocator::index_const(previous_types, cur as usize)).supertype;
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    // If `*super_idx` is not a forward reference within the supertype's
                    // recgroup, collect all of its transitive supertypes.
                    if (*super_idx as usize) < VectorSubTypePtrAllocator::size(previous_types) {
                        let mut cur =
                            (**VectorSubTypePtrAllocator::index_const(previous_types, *super_idx as usize)).supertype;
                        while cur != NO_SUPER_TYPE.base.index {
                            <SmallVector<u32, 8>>::push_back(candidates, cur);
                            cur = (**VectorSubTypePtrAllocator::index_const(previous_types, cur as usize)).supertype;
                        }
                    }
                }
            } else {
                // `super_ref` has an abstract heap type; check which indexed types up to
                // the end of the current recgroup are valid subtypes/supertypes (e.g. a
                // struct/array/func type refining `any`, `eq`, `struct`, `array`, or
                // `func`).
                let mut i: u32 = 0;
                while (i as usize) < VectorRefTypeKind::size(available_ref_types) {
                    let cand_heap = HeapType::index(
                        ModuleTypeIndex { base: TypeIndex { index: i } },
                        (*this).shared,
                        *VectorRefTypeKind::index_const(available_ref_types, i as usize),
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
                *sub_idx = *<SmallVector<u32, 8>>::index(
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
        let seed: u32 = if holds_alternative_2::<GenericKind, u32, 1>((*this).heap_type) {
            *get_3::<GenericKind, u32, u32, 1>(&raw mut (*this).heap_type)
        } else {
            Self::value_type(this).base.standard_type() as u32
        };
        rt::object!(SmallVector<u32, 8>, generic_candidates = <SmallVector<u32, 8>>::construct_3());
        for cand in rt::values(
            array::<u32, 12>::begin_const(ALL_GENERIC_KINDS.p()).__i,
            array::<u32, 12>::end_const(ALL_GENERIC_KINDS.p()).__i,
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
        VariantU32GenericKind::assign::<GenericKind, 0, *mut GenericKind>(
            &raw mut (*this).heap_type,
            <SmallVector<u32, 8>>::index(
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
    pub types: VectorSubTypeAllocator,
    /// If {single_type} is false, this type will be outside any recursion group.
    /// This is only allowed if {types.size() == 1}.
    pub single_type: bool,
}

impl RecursionGroup {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { types: VectorSubTypeAllocator::new_move(&raw mut (*p1).types), single_type: (*p1).single_type }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorSubTypeAllocator::construct_copy_vector_3(&raw mut (*this).types, &raw const (*p1).types);
        (*this).single_type = (*p1).single_type;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorSubTypeAllocator::assign_move_move(&raw mut (*this).types, &raw mut (*p1).types);
        (*this).single_type = (*p1).single_type;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorSubTypeAllocator::destroy_2(&raw mut (*this).types); }
}

impl New<*mut RecursionGroup, false, (), (), (), false> for RecursionGroup {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { RecursionGroup::new_move(p1) }
}

impl ConstructCopy<*const RecursionGroup, 0, (), (), (), (), (), (), (), (), (), (), 0> for RecursionGroup {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { RecursionGroup::construct_copy(this, p1) }
}

impl AssignMove<*mut RecursionGroup, (), ()> for RecursionGroup {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { RecursionGroup::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for RecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RecursionGroup::destroy(this) }
}

impl RecursionGroup {
    #[inline]
    pub unsafe fn update_available_types_and_fixup(
        this: *mut Self,
        available_ref_types: *mut VectorRefTypeKind,
        previous_types: *mut VectorSubTypePtrAllocator,
    ) {
        let recgroup_start = checked_cast_u32_usize(VectorRefTypeKind::size(available_ref_types));
        for type_ in rt::each(
            VectorSubTypeAllocator::begin(&raw mut (*this).types).__i,
            VectorSubTypeAllocator::end(&raw mut (*this).types).__i,
        ) {
            VectorRefTypeKind::push_back_move_move_4(available_ref_types, SubType::ref_type_kind(type_));
        }
        for type_ in rt::each(
            VectorSubTypeAllocator::begin(&raw mut (*this).types).__i,
            VectorSubTypeAllocator::end(&raw mut (*this).types).__i,
        ) {
            SubType::fixup(type_, available_ref_types, previous_types, recgroup_start);
            VectorSubTypePtrAllocator::push_back_move_move(previous_types, type_);
        }
    }

    #[inline]
    pub unsafe fn canonicalize_indexes(this: *mut Self, canonical_indexes: *const VectorU32Allocator) {
        for type_ in rt::each(
            VectorSubTypeAllocator::begin(&raw mut (*this).types).__i,
            VectorSubTypeAllocator::end(&raw mut (*this).types).__i,
        ) {
            SubType::canonicalize_indexes(type_, canonical_indexes);
        }
    }

    #[inline]
    pub unsafe fn build_types(this: *const Self, zone: *mut Zone, builder: *mut WasmModuleBuilder) {
        if (*this).single_type {
            SubType::build_type(VectorSubTypeAllocator::index_const(&raw const (*this).types, 0), zone, builder);
        } else {
            WasmModuleBuilder::start_recursive_type_group(builder);
            for type_ in rt::each(
                VectorSubTypeAllocator::begin_const(&raw const (*this).types).__i,
                VectorSubTypeAllocator::end_const(&raw const (*this).types).__i,
            ) {
                SubType::build_type(type_, zone, builder);
            }
            WasmModuleBuilder::end_recursive_type_group(builder);
        }
    }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        // Note: {single_type} is not included here because it makes no difference
        // for canonicalization.
        print_str(
            print_field_type::<SubType>(
                print_str(os, c"recgroup(".as_ptr()),
                PrintIteratorRange::<__wrap_iter<*const SubType>>::without_brackets(&mut print_collection::<
                    *const VectorSubTypeAllocator,
                    __wrap_iter<*const SubType>,
                    VectorSubTypeAllocator,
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

impl Print for RecursionGroup {
    #[inline(always)]
    unsafe fn print(this: *const Self, os: *mut basic_ostream) { RecursionGroup::print(this, os) }
}

/// A module with a number of types organized in recursion groups.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub rec_groups: VectorRecursionGroupAllocator,
}

impl Module {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { rec_groups: VectorRecursionGroupAllocator::new_move(&raw mut (*p1).rec_groups) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorRecursionGroupAllocator::construct_copy_vector_3(
            &raw mut (*this).rec_groups,
            &raw const (*p1).rec_groups,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorRecursionGroupAllocator::assign_move_move(&raw mut (*this).rec_groups, &raw mut (*p1).rec_groups);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorRecursionGroupAllocator::destroy_2(&raw mut (*this).rec_groups); }
}

impl New<*mut Module, false, (), (), (), false> for Module {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Module::new_move(p1) }
}

impl AssignMove<*mut Module, (), ()> for Module {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { Module::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Module::destroy(this) }
}

impl Module {
    #[inline]
    pub unsafe fn fixup(this: *mut Self) {
        rt::scoped!(VectorRefTypeKind, available_ref_types = VectorRefTypeKind::new());
        rt::scoped!(VectorSubTypePtrAllocator, previous_types = VectorSubTypePtrAllocator::new());
        for rec_group in rt::each(
            VectorRecursionGroupAllocator::begin(&raw mut (*this).rec_groups).__i,
            VectorRecursionGroupAllocator::end(&raw mut (*this).rec_groups).__i,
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
            VectorRecursionGroupAllocator::begin_const(&raw const (*this).rec_groups).__i,
            VectorRecursionGroupAllocator::end_const(&raw const (*this).rec_groups).__i,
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

pub unsafe fn print_print_recgroups_with_same_id(
    os: *mut basic_ostream,
    p: *const PrintRecgroupsWithSameId,
) -> *mut basic_ostream {
    let mut begin = MapCanonicalTypeIndex::begin_const((*p).canonical_types);
    let end = MapCanonicalTypeIndex::end_const((*p).canonical_types);
    while ne_tree_const_iterator::<
        basic_string<i8>,
        CanonicalTypeIndex,
        __tree_node<ValueTypeCanonicalTypeIndex, PairStringBasicStringConstCanonicalTypeIndex>,
    >(begin, end)
    {
        let parts = __map_const_iterator::<TreeConstIteratorStringValueTypeCanonicalTypeIndex>::deref(&raw const begin);
        let str_ = &raw const (*parts).first;
        let id = &raw const (*parts).second;
        if (*id).eq((*p).index) {
            print_str(print_string(print_str(os, c"- ".as_ptr()), str_), c"\n".as_ptr());
        }
        __map_const_iterator::<TreeConstIteratorStringValueTypeCanonicalTypeIndex>::inc(&raw mut begin);
    }
    os
}

impl PrintOpcode<*const PrintRecgroupsWithSameId> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, p: *const PrintRecgroupsWithSameId) -> Self {
        print_print_recgroups_with_same_id(os, p)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCanonicalizerTest {
    pub base_fixture: WithDefaultPlatformMixinVtable<Test>,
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
        GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::construct_base_test_with_platform(
            this as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
            vtt.add(1),
        );
        (*this).base_fixture.base.vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"TypeCanonicalizerTest".as_ptr());
        (*this).enabled_features = WasmEnabledFeatures::from_flags();
    }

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
        GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy_base(
            this as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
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
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::set_up(
                    p0 as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::test_body(
                    p0 as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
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
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::set_up((p0 as *mut u8).sub(128)
                    as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>)
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::tear_down(
                    (p0 as *mut u8).sub(128)
                        as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                )
            },
        },
    },
));

static TYPE_CANONICALIZER_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable_2<WithDefaultPlatformMixinVtable<Test>>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [128],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable_2::<WithDefaultPlatformMixinVtable<Test>> {
            destroy: GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::set_up,
            tear_down: GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::tear_down,
            test_body: GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-128, -128, -128],
        offset_to_top: -128,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy(
                    (p0 as *mut u8).sub(128)
                        as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy(
                    (p0 as *mut u8).sub(128)
                        as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                );
                rt::operator_delete((p0 as *mut u8).sub(128) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::set_up((p0 as *mut u8).sub(128)
                    as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>)
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapterVtable::<WithDefaultPlatformMixinVtable<Test>>::tear_down(
                    (p0 as *mut u8).sub(128)
                        as *mut GoogleTestFixtureAdapterVtable<WithDefaultPlatformMixinVtable<Test>>,
                )
            },
        },
    },
));
pub static TYPE_CANONICALIZER_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const TYPE_CANONICALIZER_TEST_VTABLE.0.0.slots as *const rt::Table,
    &raw const TYPE_CANONICALIZER_TEST_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const TYPE_CANONICALIZER_TEST_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const TYPE_CANONICALIZER_TEST_VTABLE.0.1.slots as *const rt::Table,
]);

impl Construct for TypeCanonicalizerTest {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { TypeCanonicalizerTest::construct(this) }
}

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
        ElementOfImplGenericKind::construct_copy(t.p(), abs_heap_type_domain);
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
    rt::local!(ref_type_domain, MapImplNullability);
    {
        rt::temp!(t, VariantOfImplGenericKind);
        rt::temp!(t_2, ElementOfImplSharedFlag);
        let mut t_3 = rt::room!([Nullability; 2]);
        rt::temp!(t_4, ElementOfImpl<Nullability>);
        VariantOfImplGenericKind::construct_copy(t.p(), heap_type_domain);
        constructor_of_ref_type(
            ref_type_domain,
            t.live(),
            /* fuzztest::Arbitrary<bool>(), */
            {
                just_2::<StrongAlias<SharedFlagTag, bool>>(
                    t_2.p(),
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                );
                t_2.live()
            },
            {
                element_of::<Nullability>(
                    t_4.p(),
                    initializer_list::<Nullability> {
                        __begin: {
                            t_3 = [Nullability::Nullable, Nullability::NonNullable];
                            &raw const t_3
                        } as *const Nullability,
                        __size: 2,
                    },
                );
                t_4.live()
            },
        );
    }
    let _ref_type_domain = rt::guard(ref_type_domain);
    // numtype ::= i32 | i64 | f32 | f64
    // vectype ::= v128
    rt::local!(num_type_domain, AggregateOfImplValueType);
    {
        let mut t = rt::room!([ValueType; 5]);
        rt::temp!(t_2, ElementOfImpl<ValueType>);
        element_of_2::<ValueType>(
            t_2.p(),
            initializer_list::<ValueType> {
                __begin: {
                    t = [
                        WASM_I32.to_value_type(),
                        WASM_I64.to_value_type(),
                        WASM_F32.to_value_type(),
                        WASM_F64.to_value_type(),
                        WASM_S128.to_value_type(),
                    ];
                    &raw const t
                } as *const ValueType,
                __size: 5,
            },
        );
        struct_of_num_type(num_type_domain, t_2.live());
    }
    let _num_type_domain = rt::guard(num_type_domain);
    // valtype ::= numtype | vectype | reftype
    rt::local!(val_type_domain, MapImplNumTypeVariant);
    {
        rt::temp!(t, AggregateOfImplValueType);
        rt::temp!(t_2, MapImplNullability);
        rt::temp!(t_3, VariantOfImplNumType);
        variant_of_num_type_2(
            t_3.p(),
            {
                AggregateOfImplValueType::construct_copy(t.p(), num_type_domain);
                t.live()
            },
            {
                MapImplNullability::construct_copy(t_2.p(), ref_type_domain);
                t_2.live()
            },
        );
        constructor_of::<VariantOfImplNumType, VariantElementOfImplCorpusTypeVariantTuple>(val_type_domain, t_3.live());
    }
    let _val_type_domain = rt::guard(val_type_domain);
    // resulttype ::= [vec(valtype)]
    rt::local!(result_type_domain, SequenceContainerOfImplConstructorOfClosureValType);
    {
        rt::temp!(t, MapImplNumTypeVariant);
        MapImplNumTypeVariant::construct_copy(t.p(), val_type_domain);
        vector_of::<
            ValType,
            MapImplNumTypeVariant,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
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
        rt::temp!(t_3, AggregateOfImplValueType);
        struct_of_num_type(t_3.p(), {
            element_of_2::<ValueType>(
                t_2.p(),
                initializer_list::<ValueType> {
                    __begin: {
                        t = [WASM_I8.to_value_type(), WASM_I16.to_value_type()];
                        &raw const t
                    } as *const ValueType,
                    __size: 2,
                },
            );
            t_2.live()
        });
        constructor_of::<AggregateOfImplValueType, tuple<usize>>(packed_type_domain, t_3.live());
    }
    let _packed_type_domain = rt::guard(packed_type_domain);
    // storagetype ::= valtype | packedtype
    rt::local!(storage_type_domain, OneOfImplConstructorOfClosure);
    {
        rt::temp!(t, MapImplNumTypeVariant);
        rt::temp!(t_2, MapImplNumType);
        MapImplNumTypeVariant::construct_copy(t.p(), val_type_domain);
        one_of::<OneOfImplConstructorOfClosure, MapImplNumTypeVariant, MapImplNumType>(
            storage_type_domain,
            t.live(),
            {
                MapImplNumType::construct_copy(t_2.p(), packed_type_domain);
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
        struct_of_3::<
            FieldType,
            OneOfImplConstructorOfClosure,
            ArbitraryImplBool,
            VariantElementOfImplCorpusTypeTupleTuple,
            bool,
        >(field_type_domain, t.live(), /* mutability */ {
            arbitrary_bool(t_2.p());
            t_2.live()
        });
    }
    let _field_type_domain = rt::guard(field_type_domain);
    // structtype ::= fieldtype*
    rt::local!(struct_type_domain, AggregateOfImplFieldTypeVectorSequenceContainerOfImpl);
    {
        rt::temp!(t, AggregateOfImplConstructorOfClosure);
        rt::temp!(t_2, SequenceContainerOfImplFieldType);
        vector_of::<
            FieldType,
            AggregateOfImplConstructorOfClosure,
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            bool,
            optional<bool>,
        >(t_2.p(), {
            AggregateOfImplConstructorOfClosure::construct_copy(t.p(), field_type_domain);
            t.live()
        });
        struct_of::<
            StructType,
            SequenceContainerOfImplFieldType,
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
        >(struct_type_domain, t_2.live());
    }
    let _struct_type_domain = rt::guard(struct_type_domain);
    // arraytype ::= fieldtype
    rt::local!(array_type_domain, AggregateOfImplFieldTypeAggregateOfImpl);
    {
        rt::temp!(t, AggregateOfImplConstructorOfClosure);
        AggregateOfImplConstructorOfClosure::construct_copy(t.p(), field_type_domain);
        struct_of::<
            ArrayType,
            AggregateOfImplConstructorOfClosure,
            tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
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
        rt::temp!(t_2, AggregateOfImplFieldTypeVectorSequenceContainerOfImpl);
        rt::temp!(t_3, AggregateOfImplFieldTypeAggregateOfImpl);
        AggregateOfImplValType::construct_copy(t.p(), function_type_domain);
        variant_of_function_type(
            comptype_domain,
            t.live(),
            {
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl::construct_copy(t_2.p(), struct_type_domain);
                t_2.live()
            },
            {
                AggregateOfImplFieldTypeAggregateOfImpl::construct_copy(t_3.p(), array_type_domain);
                t_3.live()
            },
        );
    }
    let _comptype_domain = rt::guard(comptype_domain);
    // subtype ::= sub final? typeidx* comptype
    // supertype
    rt::local!(subtype_domain, MapImplU32);
    {
        rt::temp!(t, VariantOfImplFunctionType);
        rt::temp!(t_2, ArbitraryImplBool);
        rt::temp!(t_3, ElementOfImpl<u32>);
        rt::temp!(t_4, InRangeImpl<u32>);
        rt::temp!(t_5, OneOfImplU32);
        VariantOfImplFunctionType::construct_copy(t.p(), comptype_domain);
        constructor_of_sub_type(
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
                        just::<u32, VectorU32Allocator>(t_3.p(), NO_SUPER_TYPE.base.index);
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
        rt::temp!(t, MapImplU32);
        rt::temp!(t_2, SequenceContainerOfImplConstructorOfClosureSubType);
        rt::temp!(t_3, SequenceContainerOfImplConstructorOfClosureSubType);
        rt::temp!(t_4, ElementOfImpl<bool, VectorBoolAllocator>);
        rt::temp!(t_5, AggregateOfImplSubType);
        rt::temp!(t_6, MapImplU32);
        rt::temp!(t_7, SequenceContainerOfImplConstructorOfClosureSubType);
        rt::temp!(t_8, ElementOfImpl<bool, VectorBoolAllocator>);
        rt::temp!(t_9, AggregateOfImplSubType);
        struct_of_3::<
            RecursionGroup,
            SequenceContainerOfImplConstructorOfClosureSubType,
            ElementOfImpl<bool, VectorBoolAllocator>,
            ListVariant,
            ElementOfImplCorpusType,
        >(
            t_5.p(),
            {
                SequenceContainerOfImplConstructorOfClosureSubType::construct_copy(
                    t_3.p(),
                    ContainerOfImplBaseSubType::with_size(
                        {
                            vector_of::<SubType, MapImplU32, ListVariant, bool, optional<bool>>(t_2.p(), {
                                MapImplU32::construct_copy(t.p(), subtype_domain);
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
                just::<bool, VectorBoolAllocator>(t_4.p(), true);
                t_4.live()
            },
        );
        one_of::<OneOfImplRecursionGroup, AggregateOfImplSubType, AggregateOfImplSubType>(
            recgroup_domain,
            t_5.live(),
            {
                struct_of_3::<
                    RecursionGroup,
                    SequenceContainerOfImplConstructorOfClosureSubType,
                    ElementOfImpl<bool, VectorBoolAllocator>,
                    ListVariant,
                    ElementOfImplCorpusType,
                >(
                    t_9.p(),
                    {
                        vector_of::<SubType, MapImplU32, ListVariant, bool, optional<bool>>(t_7.p(), {
                            MapImplU32::construct_copy(t_6.p(), subtype_domain);
                            t_6.live()
                        });
                        t_7.live()
                    },
                    {
                        just::<bool, VectorBoolAllocator>(t_8.p(), false);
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
        vector_of::<RecursionGroup, OneOfImplRecursionGroup, ListTuple, bool, optional<bool>>(t_2.p(), {
            OneOfImplRecursionGroup::construct_copy(t.p(), recgroup_domain);
            t.live()
        });
        struct_of::<Module, SequenceContainerOfImplRecursionGroup, ListTuple>(module_domain, t_2.live());
    }
    let _module_domain = rt::guard(module_domain);
    *ret = Domain::<Module>::new::<DomainBaseModuleAggregateOfImpl, AggregateOfImplRecursionGroup>(
        module_domain as *mut DomainBaseModuleAggregateOfImpl,
    );
}

impl TypeCanonicalizerTest {
    // Fuzz tests.

    pub unsafe fn test_canonicalization(this: *mut Self, test_modules: *const VectorModuleAllocator) {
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
        let mut begin = VectorModuleAllocator::begin_const(test_modules);
        let end = VectorModuleAllocator::end_const(test_modules);
        while !eq_wrap_iter_wrap_iter::<Module>(begin, end) {
            {
                rt::object!(test_module = Module::construct_copy(begin.deref()));
                // The `canonical_indexes` vector will be populated when processing the
                // individual rec groups. It contains the canonical IDs of all previously
                // processed types.
                // Note: This vector is pretty identical to
                // `WasmModule::isorecursive_canonical_type_ids`, but
                // 1) it's filled rec-group by rec-group, and
                // 2) we want to avoid relying on `WasmModule` internals.
                rt::scoped!(VectorU32Allocator, canonical_indexes = VectorU32Allocator::new());
                // After module generation by the fuzzer, fix up ref types and supertypes
                // to restrict indexes to the valid index space and ensure valid subtyping.
                Module::fixup(test_module);
                rt::object!(builder = WasmModuleBuilder::construct(&raw mut (*this).zone));
                Module::build_types(test_module, &raw mut (*this).zone, builder);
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
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = Message::shl_string(
                                t.live(),
                                WasmError::message(Result::<shared_ptr<WasmModule>>::error(result)),
                            ) as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::FatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                    __size: 59,
                                    _of: std::marker::PhantomData,
                                },
                                801,
                                <basic_string<i8>>::to_string_view({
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
                    module = <shared_ptr<WasmModule>>::new_move(Result::<shared_ptr<WasmModule>>::value_mut(result))
                );
                let mut total_types: usize = 0;
                for rec_group in rt::each(
                    VectorRecursionGroupAllocator::begin(&raw mut (*test_module).rec_groups).__i,
                    VectorRecursionGroupAllocator::end(&raw mut (*test_module).rec_groups).__i,
                ) {
                    total_types = total_types.wrapping_add(VectorSubTypeAllocator::size(&raw const (*rec_group).types));
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"module->types.size()".as_ptr(),
                        c"total_types".as_ptr(),
                        &VectorTypeDefinition::size(&raw const (*module.arrow()).types),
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
                    VectorRecursionGroupAllocator::begin(&raw mut (*test_module).rec_groups).__i,
                    VectorRecursionGroupAllocator::end(&raw mut (*test_module).rec_groups).__i,
                ) {
                    // Skip empty recursion groups; they do not get a canonical ID assigned,
                    // so we cannot check anything for them (except that they do not confuse
                    // canonicalization of surrounding types or groups).
                    if VectorSubTypeAllocator::empty(&raw const (*rec_group).types) {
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
                    num_previous_types =
                        num_previous_types.wrapping_add(VectorSubTypeAllocator::size(&raw const (*rec_group).types));
                    let mut first_canonical_id = WasmModule::canonical_type_id(module.arrow(), first_type_id);
                    let mut i: u32 = 1;
                    while (i as usize) < VectorSubTypeAllocator::size(&raw const (*rec_group).types) {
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
                    while (i as usize) < VectorSubTypeAllocator::size(&raw const (*rec_group).types) {
                        let canonical_id = CanonicalTypeIndex {
                            base: TypeIndex { index: first_canonical_id.base.index.wrapping_add(i) },
                        };
                        // This canonical ID can be used by successive recgroups.
                        VectorU32Allocator::push_back(&raw mut canonical_indexes, canonical_id.base.index);
                        // Verify that the canonicalized subtype is recognized as a heap subtype
                        // of its canonical supertype (and not vice versa).
                        let subtype =
                            VectorSubTypeAllocator::index(&raw mut (*rec_group).types, i as usize) as *const SubType;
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
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc"
                                                    .as_ptr(),
                                                __size: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            849,
                                            <basic_string<i8>>::to_string_view({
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
                                        rt::temp!(t_2, basic_string<i8>);
                                        rt::temp!(t_3, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct_string_view(
                                            t_3.p(),
                                            TestPartResultType::FatalFailure,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc"
                                                    .as_ptr(),
                                                __size: 59,
                                                _of: std::marker::PhantomData,
                                            },
                                            851,
                                            <basic_string<i8>>::to_string_view({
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
                    let mut recgroup_str = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t, basic_ostringstream);
                        basic_ostringstream::construct(t.p());
                        basic_ostringstream::str_mut(
                            &raw mut recgroup_str,
                            shl_2::<basic_ostringstream, *const RecursionGroup, RecursionGroup>(t.live(), rec_group),
                        );
                    }
                    let _recgroup_str = rt::guard(&raw mut recgroup_str);
                    let PairStringValueTypeTreeIteratorMapIteratorCanonicalTypeIndex { first: it, second: added } = {
                        rt::temp!(t, PairStringBasicStringConstCanonicalTypeIndex);
                        make_pair_string::<CanonicalTypeIndex>(
                            t.p(),
                            &raw mut recgroup_str,
                            &raw mut first_canonical_id,
                        );
                        MapCanonicalTypeIndex::insert(canonical_types, t.live())
                    };
                    if added {
                        // If this is a new recgroup, check that it gets a unique canonical ID
                        // (we do not accidentally canonicalize different types).
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(
                                        UnorderedSetCanonicalTypeIndex::insert_x(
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
                                    rt::temp!(t_4, basic_string<i8>);
                                    rt::temp!(t_5, AssertHelper);
                                    Message::construct(t_2.p());
                                    let a = Message::shl_3::<*const PrintRecgroupsWithSameId>(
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
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc"
                                                .as_ptr(),
                                            __size: 59,
                                            _of: std::marker::PhantomData,
                                        },
                                        860,
                                        <basic_string<i8>>::to_string_view({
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
                                &raw const (*__map_iterator::<TreeIteratorCanonicalTypeIndex>::arrow(&raw const it))
                                    .second,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationModuleVectorDefaultRegistrationBase);
        rt::temp!(t_5, Domain<Module>);
        rt::temp!(t_6, SequenceContainerOfImplModule);
        rt::temp!(t_7, RegistrationModuleVectorRegistrationWithDomainsBase);
        *RegistrationToken::assign_module(&mut RegistrationToken { _empty: 0 }, {
            RegistrationModuleVectorDefaultRegistrationBase::with_domains_move::<
                SequenceContainerOfImplModule,
                ListCopyableAny,
            >(
                t_7.p(),
                {
                    get_registration_with_fixture::<
                        TypeCanonicalizerTest,
                        DefaultRegistrationBase_2<VectorModuleAllocator>,
                    >(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"TypeCanonicalizerTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"TestCanonicalization".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/wasm/type-canonicalization-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        876,
                        rt::MemberFn::new(
                            TypeCanonicalizerTest::test_canonicalization
                                as unsafe fn(*mut TypeCanonicalizerTest, *const VectorModuleAllocator),
                        ),
                    );
                    t_2.live()
                },
                {
                    vector_of_domain::<
                        Module,
                        unsafe fn(*mut Module, *mut TypedDomainConceptVtable<Module>, BitGenRef),
                        unsafe fn(*mut Module, *const TypedDomainConceptVtable<Module>, *const CopyableAny),
                        AggregateOfImplRecursionGroup,
                    >(t_6.p(), {
                        arbitrary_module(t_5.p());
                        t_5.live()
                    });
                    t_6.live()
                },
            );
            t_7.live()
        })
    };
}
