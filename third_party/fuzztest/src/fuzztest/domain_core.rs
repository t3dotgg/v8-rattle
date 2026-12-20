// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/domain_core.h

use crate::imports::{Json_ctor_Value_ref_6eaf1, ctor_i8_ptr_i32_i8_ptr, op_shl_string_view};
use crate::lib::__utility::in_place::in_place;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2, integral_constant_usize_3,
    integral_constant_usize_4,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_ValueType, vector_i32, vector_i8, vector_u32, vector_u8, vector_vector_u16,
    vector_vector_u8,
};
use crate::src::copies::lib::initializer_list::{
    initializer_list_ValueType, initializer_list_bool, initializer_list_i32, initializer_list_i8, initializer_list_u32,
    initializer_list_vector_u8,
};
use crate::src::wasm::value_type::Nullability;
use crate::test_::shared::copies::lib::initializer_list::initializer_list_vector_u16;
use crate::test_::unittests::copies::lib::__functional::function::{__Cr_function_fn_1504a, __Cr_function_fn_34486};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::shared_ptr_e5d8;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3b85_73b85, make_unique_0d73, make_unique_MoveOnlyAny_0, op_eq_6323, op_eq_MoveOnlyAny_a377,
    unique_ptr_MoveOnlyAny,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_CopyableAny;
use crate::test_::unittests::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_10, integral_constant_usize_11, integral_constant_usize_12, integral_constant_usize_13,
    integral_constant_usize_14, integral_constant_usize_15, integral_constant_usize_5, integral_constant_usize_6,
    integral_constant_usize_7, integral_constant_usize_8, integral_constant_usize_9,
};
use crate::test_::unittests::copies::lib::__utility::in_place::in_place_type_Domain_Value;
use crate::test_::unittests::copies::lib::__utility::pair::pair_const_string_f1fd;
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_DefaultExportKind, vector_DriverActionKind, vector_EdgeKind,
    vector_FuzzExtMulPairwiseTree, vector_GenericKind, vector_Nullability, vector_OpKind, vector_SharedFlag,
    vector_SyntheticModuleKind, vector_ThenSettleKind, vector_WasmOpcode, vector_WrapperKind,
};
use crate::test_::unittests::copies::lib::array::{
    array_GenericKind_12, array_WasmOpcode_1, array_WasmOpcode_10, array_WasmOpcode_11, array_WasmOpcode_117,
    array_WasmOpcode_12, array_WasmOpcode_2, array_WasmOpcode_3, array_WasmOpcode_4, array_WasmOpcode_50,
    array_WasmOpcode_7, array_WasmOpcode_8,
};
use crate::test_::unittests::copies::lib::initializer_list::{
    initializer_list_DefaultExportKind, initializer_list_DriverActionKind, initializer_list_EdgeKind,
    initializer_list_Flag, initializer_list_FuzzExtMulPairwiseTree, initializer_list_Nullability,
    initializer_list_OpKind, initializer_list_SharedFlag, initializer_list_SyntheticModuleKind,
    initializer_list_ThenSettleKind, initializer_list_WrapperKind, std__initializer_list_Value_a2e39,
};
use crate::test_::unittests::copies::lib::map::map_string_Value;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::MakeSpan_const_Flag;
use crate::test_::unittests::copies::lib::variant::{
    variant_FunctionType_a37b, variant_GenericKind_u32, variant_NumType_RefType,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_string_f9bb;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_bef9;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_6d12a, raw_hash_set_79d1, raw_hash_set_79d1_iterator,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOr_CopyableAny;
use crate::test_::unittests::json::json_unittest::{
    ArbitraryJsonPrimitive_bool_Lambda, ArbitraryJsonPrimitive_f64_Lambda, ArbitraryJsonPrimitive_string_Lambda,
};
use crate::test_::unittests::regexp::regexp_fuzzer::{
    ArbitraryBytes_u16_Lambda, ArbitraryBytes_u8_Lambda, ArbitraryFlags_Lambda_54, ArbitraryFlags_Lambda_58,
};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    ArbitraryFloat32_Lambda_277, ArbitraryFloat32_Lambda_279,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructure_Lambda, ArbitrarySimd_Lambda_651, ArbitrarySimd_Lambda_653, ExtMulPairwiseTree_Lambda,
    FuzzBinopOp, FuzzExtMulPairwiseTree, Lambda,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{NumType, RefType, SubType, ValType};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::any::{AnyBase, CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_0512, AggregateOfImpl_0700, AggregateOfImpl_0be6, AggregateOfImpl_0eec, AggregateOfImpl_22b7,
    AggregateOfImpl_501d, AggregateOfImpl_6a30, AggregateOfImpl_85b5, AggregateOfImpl_860a,
    AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_DriverActionSpec_3f17, AggregateOfImpl_EdgeSpec_1_4dbe,
    AggregateOfImpl_FieldType_1_661c, AggregateOfImpl_FunctionType_1_8b68, AggregateOfImpl_ModuleGraphSpec_b23a,
    AggregateOfImpl_Module_1_7774, AggregateOfImpl_NumType_1_7ad2, AggregateOfImpl_RecursionGroup_1_5817,
    AggregateOfImpl_SourceModuleSpec_d111, AggregateOfImpl_StmtSpec_1_041e, AggregateOfImpl_StructType_1_323a,
    AggregateOfImpl_ThenExportSpec_1_e32b, AggregateOfImpl_a0e1, AggregateOfImpl_a415, AggregateOfImpl_aa58,
    AggregateOfImpl_array_Simd128_2_fa4c, AggregateOfImpl_array_Simd128_3_fe02, AggregateOfImpl_array_Simd128_4_f915,
    AggregateOfImpl_array_i32_4_0_8b08, AggregateOfImpl_array_u8_16_0_89f1, AggregateOfImpl_c116, AggregateOfImpl_daa3,
    AggregateOfImpl_ef16, AggregateOfImpl_fd18, AggregateOfImpl_fdc7, AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    AggregateOfImpl_tuple_string_0_4be0, AggregateOfImpl_tuple_string_0_cf4a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_i32, ArbitraryImpl_string, ArbitraryImpl_u16,
    ArbitraryImpl_u32, ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl_Flag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_map_string_Value_0029, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    SequenceContainerOfImpl_0fef, SequenceContainerOfImpl_4edc, SequenceContainerOfImpl_6df2,
    SequenceContainerOfImpl_a678, SequenceContainerOfImpl_cccd, SequenceContainerOfImpl_string_ArbitraryImpl_i8,
    SequenceContainerOfImpl_string_InRangeImpl_i8, SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    SequenceContainerOfImpl_vector_FieldType_ad7d, SequenceContainerOfImpl_vector_Module_Domain_Module,
    SequenceContainerOfImpl_vector_StmtSpec_3667, SequenceContainerOfImpl_vector_SubType_db79,
    SequenceContainerOfImpl_vector_ValType_dc8a, SequenceContainerOfImpl_vector_Value_Domain_Value,
    SequenceContainerOfImpl_vector_i32_InRangeImpl_i32, SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    SequenceContainerOfImpl_vector_u16_fa3a, SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u8_7bbb, SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_Flags, Domain_Float32, Domain_FuzzBinopOp, Domain_FuzzExtMulPairwiseTree, Domain_Module, Domain_Simd128,
    Domain_Value, Domain_vector_FuzzBinopOp, Domain_vector_u16, Domain_vector_u8, GenericPrinter,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_57a8, DomainBase_5c71, DomainBase_8c57, DomainBase_ArbitraryImpl_bool_bool,
    DomainBase_ArbitraryImpl_f64_f64, domain_implementor_DomainBase_0147_00147,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_DefaultExportKind, ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind,
    ElementOfImpl_FuzzExtMulPairwiseTree, ElementOfImpl_GenericKind, ElementOfImpl_Nullability, ElementOfImpl_OpKind,
    ElementOfImpl_SharedFlag, ElementOfImpl_SyntheticModuleKind, ElementOfImpl_ThenSettleKind, ElementOfImpl_Value,
    ElementOfImpl_ValueType, ElementOfImpl_WasmOpcode, ElementOfImpl_WrapperKind, ElementOfImpl_bool,
    ElementOfImpl_i32, ElementOfImpl_i8, ElementOfImpl_u32, ElementOfImpl_vector_u16, ElementOfImpl_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::{
    FilterImpl_Flags, FilterImpl_vector_FuzzBinopOp,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::InGrammarImpl_PatternNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::{
    InRangeImpl_i32, InRangeImpl_i8, InRangeImpl_u32, InRangeImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_06ff, MapImpl_Lambda_1679, MapImpl_Lambda_3383, MapImpl_Lambda_3ac6, MapImpl_Lambda_4042,
    MapImpl_Lambda_5faa, MapImpl_Lambda_8872, MapImpl_Lambda_ArbitraryImpl_bool, MapImpl_Lambda_ArbitraryImpl_f64,
    MapImpl_Lambda_ArbitraryImpl_string, MapImpl_Lambda_InRangeImpl_i32, MapImpl_Lambda_e246, MapImpl_Lambda_e38c,
    MapImpl_fn_9d1d, MapImpl_fn_Domain_Value, MapImpl_fn_fb3d, NamedMap_Lambda_1ce7, NamedMap_Lambda_4846,
    NamedMap_Lambda_6c1e, NamedMap_Lambda_9382, NamedMap_Lambda_f65c, ReversibleMapImpl_Lambda_Lambda_6b8c,
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_2538, OneOfImpl_2674, OneOfImpl_8399, OneOfImpl_9a48, OneOfImpl_9ab7, OneOfImpl_9f26,
    OneOfImpl_Domain_Value_48b3, OneOfImpl_Domain_Value_566e, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    OneOfImpl_a0e3, OneOfImpl_bebd,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext_Domain_Value, InitTraversalContext_IndirectDomain_Value,
    InitTraversalContext_OwningDomain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_8c94, VariantOfImpl_fd79,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    internal_ApplyIndex_16_Lambda_Lambda_54_3bc64, internal_ApplyIndex_2_Lambda_Lambda_54_1b2e5,
    internal_ApplyIndex_3_Lambda_Lambda_54_64f27, internal_ApplyIndex_4_Lambda_Lambda_54_3f9a2,
    internal_ApplyIndex_4_Lambda_Lambda_54_fecc0,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    GetTypeName_FuzzBinopOp, GetTypeName_RefType, GetTypeName_SubType, GetTypeName_ValType,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBuilder {
    pub domain_lookup_table_: __Cr_unique_ptr_3b85_73b85,
}

impl rt::Destroy for DomainBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainBuilder) { DomainBuilder::dtor(this) }
}

impl DomainBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_3b85_73b85::dtor(&raw mut (*this).domain_lookup_table_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { domain_lookup_table_: make_unique_0d73() } }

    // Return a domain referred by `name`. Such a domain doesn't know what type of
    // values it can handle until we call Set on the name.
    #[inline]
    pub unsafe fn Get_Value(ret: *mut Domain_Value, this: *mut Self, name: string_view) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_6323((*this).domain_lookup_table_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    89,
                    c"domain_lookup_table_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_28(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Finalize() has been called!".as_ptr() as *const [i8; 28],
                ));
            }
        }
        *ret = {
            Domain_Value::new_IndirectDomain_Value_CopyableAny(
                &mut rt::scoped(DomainBuilder_IndirectDomain_Value::new(Self::GetIndirect_Value(this, name))).0.base,
            )
        };
    }

    #[inline]
    pub unsafe fn Set_Value(this: *mut Self, name: string_view, domain: *const Domain_Value) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_6323((*this).domain_lookup_table_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    96,
                    c"domain_lookup_table_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_28(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Finalize() has been called!".as_ptr() as *const [i8; 28],
                ));
            }
        }
        let indirect = Self::GetIndirect_Value(this, name);
        {
            rt::temp!(t_2, LogMessageFatal);
            if AnyBase::has_value(indirect as *const AnyBase) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    99,
                    c"!indirect->has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_34(
                    LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                    c"Cannot set the same domain twice!".as_ptr() as *const [i8; 34],
                ));
            }
        }
        MoveOnlyAny::op_assign(
            indirect,
            &mut rt::scoped(MoveOnlyAny::new_Domain_Value_Domain_Value_ref(in_place_type_Domain_Value, domain)).0,
        );
    }

    // Return the top level domain that is used for generating and mutating
    // values. This is also the only domain that a user should actually use. We
    // should set every named domain in the builder before we call Finalize. And
    // after calling it, the domain builder is invalidated and cannot be used
    // anymore.
    #[inline]
    pub unsafe fn Finalize_Value(ret: *mut Domain_Value, this: *mut Self, name: string_view) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if op_eq_6323((*this).domain_lookup_table_, std::ptr::null_mut::<rt::c_void>()) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    111,
                    c"domain_lookup_table_ != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_28(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Finalize() has been called!".as_ptr() as *const [i8; 28],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if !AnyBase::has_value(Self::GetIndirect_Value(this, name) as *const AnyBase) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    113,
                    c"GetIndirect<T>(name)->has_value()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                    LogMessage::op_shl_50(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"Finalize() has been called with an unknown name: ".as_ptr() as *const [i8; 50],
                    ),
                    name,
                ));
            }
        }
        let range_1: *mut flat_hash_map_string_f9bb = (*this).domain_lookup_table_.op_deref_a820();
        let mut begin_1 = raw_hash_set_79d1::begin(&raw mut (*range_1).base.base);
        let end_1 = raw_hash_set_79d1::end(&raw mut (*range_1).base.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_6d12a(&raw const begin_1, &raw const end_1) {
            let iter: *mut pair_const_string_f1fd = raw_hash_set_79d1_iterator::op_deref(&raw const begin_1);
            {
                rt::temp!(t_3, LogMessageFatal);
                if !(!op_eq_MoveOnlyAny_a377((*iter).second, std::ptr::null_mut::<rt::c_void>())
                    && AnyBase::has_value((*iter).second.op_arrow() as *const AnyBase))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_3.p(),
                        c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                        116,
                        c"iter.second != nullptr && iter.second->has_value()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_28(
                        LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                        c"Some domain is not set yet!".as_ptr() as *const [i8; 28],
                    ));
                }
            }
            raw_hash_set_79d1_iterator::op_inc(&raw mut begin_1);
        }
        let mut domain = rt::room!(Domain_Value);
        Domain_Value::ctor(
            &raw mut domain,
            AnyBase::GetAs_Domain_Value(Self::GetIndirect_Value(this, name) as *mut AnyBase),
        );
        let _domain = rt::guard(&raw mut domain);
        *ret = {
            rt::large_temp!(t_4, DomainBuilder_OwningDomain_Value);
            DomainBuilder_OwningDomain_Value::ctor_Domain_Value_ref(
                t_4.p(),
                &raw const domain,
                __Cr_unique_ptr_3b85_73b85::new(&raw mut (*this).domain_lookup_table_),
            );
            Domain_Value::new_OwningDomain_Value_CopyableAny(t_4.live() as *mut DomainBase_57a8)
        };
    }

    // Return the raw pointer of the indirections.
    #[inline]
    pub unsafe fn GetIndirect_Value(this: *mut Self, name: string_view) -> *mut MoveOnlyAny {
        // Cast `name` to absl::string_view for platforms where this type is not
        // the same as std::string_view.
        let indirection: *mut unique_ptr_MoveOnlyAny = raw_hash_map_bef9::op_index_string_view_f086(
            (*this).domain_lookup_table_.op_deref_a820() as *mut raw_hash_map_bef9,
            &mut string_view::new_i8_ptr_usize(name.__Cr_data_const_6cc5d(), name.__Cr_size_const_ed89c()),
        );
        if !(*indirection).to_bool() {
            unique_ptr_MoveOnlyAny::op_assign(indirection, &mut rt::scoped(make_unique_MoveOnlyAny_0()).0);
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(!AnyBase::has_value((*indirection).op_arrow() as *const AnyBase)
                || AnyBase::Has_Domain_Value((*indirection).op_arrow() as *const AnyBase))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/domain_core.h".as_ptr(),
                    141,
                    c"!indirection->has_value() || indirection->Has<Domain<T>>()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_66(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"The indirection must either be empty or hold a value of Domain<T>".as_ptr() as *const [i8; 66],
                ));
            }
        }
        (*indirection).get()
    }
}

// Domains that uses a layer of indirection. This allows us to create domains
// for recursive data structures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBuilder_IndirectDomain_Value {
    pub base: DomainBase_5c71,
    pub indirect_inner_: *mut MoveOnlyAny,
}

impl rt::Destroy for DomainBuilder_IndirectDomain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainBuilder_IndirectDomain_Value) { DomainBuilder_IndirectDomain_Value::dtor(this) }
}

impl DomainBuilder_IndirectDomain_Value {
    #[inline]
    pub unsafe fn new_IndirectDomain_Value_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_5c71::new_DomainBase_5c71_ref(p1 as *mut DomainBase_5c71),
            indirect_inner_: (*p1).indirect_inner_,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        DomainBase_5c71::ctor(this as *mut DomainBase_5c71, p1 as *const DomainBase_5c71);
        (*this).indirect_inner_ = (*p1).indirect_inner_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DomainBase_5c71::dtor(this as *mut DomainBase_5c71); }

    #[inline]
    pub unsafe fn new(indirect: *mut MoveOnlyAny) -> Self {
        Self { base: DomainBase_5c71::new(), indirect_inner_: indirect }
    }

    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain_Value::Init(ret, Self::GetInnerDomain(this), prng);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_IndirectDomain_Value,
    ) {
        {
            rt::temp!(t_1, InitTraversalContext_Domain_Value);
            Domain_Value::InitWithTraversalCtx(ret, Self::GetInnerDomain(this), prng, {
                InitTraversalContext_Domain_Value::Passthrough_IndirectDomain_Value(t_1.p(), ctx);
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        Domain_Value::Mutate(Self::GetInnerDomain(this), val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain_Value::UpdateMemoryDictionary(Self::GetInnerDomain(this), val, cmp_tables);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        Domain_Value::GetPrinter(Self::GetInnerDomain(this))
    }

    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const CopyableAny) {
        Domain_Value::GetValue(ret, Self::GetInnerDomain(this), v);
    }

    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, v: *const Value) {
        Domain_Value::FromValue(ret, Self::GetInnerDomain(this), v);
    }

    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        Domain_Value::ParseCorpus(ret, Self::GetInnerDomain(this), obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain_Value::SerializeCorpus(ret, Self::GetInnerDomain(this), v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain_Value::ValidateCorpusValue(ret, Self::GetInnerDomain(this), corpus_value);
    }

    #[inline]
    pub unsafe fn GetInnerDomain(this: *const Self) -> *mut Domain_Value {
        AnyBase::GetAs_Domain_Value((*this).indirect_inner_ as *mut AnyBase)
    }
}

// Same as Domain<T>, but also holds ownership of the lookup table.
// This is for toplevel domains.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBuilder_OwningDomain_Value {
    pub base: DomainBase_57a8,
    pub inner_: Domain_Value,
    // Domains are copy constructible, so we need shared access to this table.
    pub domain_lookup_table_: shared_ptr_e5d8,
}

impl rt::Destroy for DomainBuilder_OwningDomain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainBuilder_OwningDomain_Value) { DomainBuilder_OwningDomain_Value::dtor(this) }
}

impl DomainBuilder_OwningDomain_Value {
    #[inline]
    pub unsafe fn fuzztest_ctor_OwningDomain_Value_ref_7d9e0(this: *mut Self, p1: *const Self) {
        DomainBase_57a8::ctor(this as *mut DomainBase_57a8, p1 as *const DomainBase_57a8);
        Domain_Value::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).domain_lookup_table_ = shared_ptr_e5d8::__Cr_new_shared_ptr_e5d8_ref_ef71f((*p1).domain_lookup_table_);
    }

    #[inline]
    pub unsafe fn fuzztest_ctor_OwningDomain_Value_ref_74998(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_57a8) = DomainBase_57a8::new_DomainBase_57a8_ref(p1 as *mut DomainBase_57a8);
        Domain_Value::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).domain_lookup_table_ =
            shared_ptr_e5d8::__Cr_new_shared_ptr_e5d8_ref_3a477(&raw mut (*p1).domain_lookup_table_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr_e5d8::dtor(&raw mut (*this).domain_lookup_table_);
        Domain_Value::dtor(&raw mut (*this).inner_);
        DomainBase_57a8::dtor(this as *mut DomainBase_57a8);
    }

    #[inline]
    pub unsafe fn ctor_Domain_Value_ref(
        this: *mut Self,
        inner: *const Domain_Value,
        mut domain_lookup_table: __Cr_unique_ptr_3b85_73b85,
    ) {
        let _domain_lookup_table = rt::guard(&raw mut domain_lookup_table);
        *(this as *mut DomainBase_57a8) = DomainBase_57a8::new();
        Domain_Value::ctor(&raw mut (*this).inner_, inner);
        (*this).domain_lookup_table_ = shared_ptr_e5d8::new_83d8(&raw mut domain_lookup_table);
    }

    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        Domain_Value::Init(ret, &raw mut (*this).inner_, prng);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_OwningDomain_Value,
    ) {
        {
            rt::temp!(t_1, InitTraversalContext_Domain_Value);
            InitTraversalContext_Domain_Value::Passthrough_OwningDomain_Value(t_1.p(), ctx);
            Domain_Value::InitWithTraversalCtx(ret, &raw mut (*this).inner_, prng, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        Domain_Value::Mutate(&raw mut (*this).inner_, val, prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        Domain_Value::UpdateMemoryDictionary(&raw mut (*this).inner_, val, cmp_tables);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        Domain_Value::GetPrinter(&raw const (*this).inner_)
    }

    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const CopyableAny) {
        Domain_Value::GetValue(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, v: *const Value) {
        Domain_Value::FromValue(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        Domain_Value::ParseCorpus(ret, &raw const (*this).inner_, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain_Value::SerializeCorpus(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        Domain_Value::ValidateCorpusValue(ret, &raw const (*this).inner_, corpus_value);
    }
}

// Arbitrary<T>() represents any value of type T.
//
// Example usage:
//
//   Arbitrary<int>()  // Any `int` value.
//
// The Arbitrary<T>() domain is implemented for all native C++ types and for
// protocol buffers. E.g.,:
//
//   Arbitrary<absl::flat_hash_map<uint32_t, MyProtoMessage>>()
//
pub unsafe fn Arbitrary_bool(ret: *mut ArbitraryImpl_bool) {
    *ret = ArbitraryImpl_bool { base: DomainBase_ArbitraryImpl_bool_bool::new() };
}

pub unsafe fn Arbitrary_f64(ret: *mut ArbitraryImpl_f64) {
    *ret = ArbitraryImpl_f64 { base: DomainBase_ArbitraryImpl_f64_f64::new() };
}

pub unsafe fn Arbitrary_i32(ret: *mut ArbitraryImpl_i32) { *ret = ArbitraryImpl_i32::new(); }

pub unsafe fn Arbitrary_string(ret: *mut ArbitraryImpl_string) {
    *(ret as *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8) =
        rt::zeroed!(SequenceContainerOfImpl_string_ArbitraryImpl_i8);
    SequenceContainerOfImpl_string_ArbitraryImpl_i8::ctor(ret as *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8);
}

pub unsafe fn Arbitrary_u8(ret: *mut ArbitraryImpl_u8) { *ret = ArbitraryImpl_u8::new(); }

pub unsafe fn Arbitrary_u32(ret: *mut ArbitraryImpl_u32) { *ret = ArbitraryImpl_u32::new(); }

pub unsafe fn Arbitrary_u16(ret: *mut ArbitraryImpl_u16) { *ret = ArbitraryImpl_u16::new(); }

// ElementOf(values) represents the input domain composed of the explicitly
// listed `values`.
//
// Example usage:
//
//   ElementOf({0xDEADBEEF, 0xBADDCAFE, 0xFEEDFACE})
//
pub unsafe fn ElementOf_i32(ret: *mut ElementOfImpl_i32, values: initializer_list_i32) {
    {
        rt::temp!(t_1, vector_i32);
        vector_i32::ctor_initializer_list_i32(t_1.p(), values);
        ElementOfImpl_i32::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_DefaultExportKind(
    ret: *mut ElementOfImpl_DefaultExportKind,
    values: initializer_list_DefaultExportKind,
) {
    {
        rt::temp!(t_1, vector_DefaultExportKind);
        vector_DefaultExportKind::ctor_initializer_list_DefaultExportKind(t_1.p(), values);
        ElementOfImpl_DefaultExportKind::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_DriverActionKind(
    ret: *mut ElementOfImpl_DriverActionKind,
    values: initializer_list_DriverActionKind,
) {
    {
        rt::temp!(t_1, vector_DriverActionKind);
        vector_DriverActionKind::ctor_initializer_list_DriverActionKind(t_1.p(), values);
        ElementOfImpl_DriverActionKind::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_EdgeKind(ret: *mut ElementOfImpl_EdgeKind, values: initializer_list_EdgeKind) {
    {
        rt::temp!(t_1, vector_EdgeKind);
        vector_EdgeKind::ctor_initializer_list_EdgeKind(t_1.p(), values);
        ElementOfImpl_EdgeKind::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_OpKind(ret: *mut ElementOfImpl_OpKind, values: initializer_list_OpKind) {
    {
        rt::temp!(t_1, vector_OpKind);
        vector_OpKind::ctor_initializer_list_OpKind(t_1.p(), values);
        ElementOfImpl_OpKind::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_SyntheticModuleKind(
    ret: *mut ElementOfImpl_SyntheticModuleKind,
    values: initializer_list_SyntheticModuleKind,
) {
    {
        rt::temp!(t_1, vector_SyntheticModuleKind);
        vector_SyntheticModuleKind::ctor_initializer_list_SyntheticModuleKind(t_1.p(), values);
        ElementOfImpl_SyntheticModuleKind::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_ThenSettleKind(
    ret: *mut ElementOfImpl_ThenSettleKind,
    values: initializer_list_ThenSettleKind,
) {
    {
        rt::temp!(t_1, vector_ThenSettleKind);
        vector_ThenSettleKind::ctor_initializer_list_ThenSettleKind(t_1.p(), values);
        ElementOfImpl_ThenSettleKind::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WrapperKind(ret: *mut ElementOfImpl_WrapperKind, values: initializer_list_WrapperKind) {
    {
        rt::temp!(t_1, vector_WrapperKind);
        vector_WrapperKind::ctor_initializer_list_WrapperKind(t_1.p(), values);
        ElementOfImpl_WrapperKind::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_Nullability(ret: *mut ElementOfImpl_Nullability, values: initializer_list_Nullability) {
    {
        rt::temp!(t_1, vector_Nullability);
        vector_Nullability::ctor_initializer_list_Nullability(t_1.p(), values);
        ElementOfImpl_Nullability::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_ValueType(ret: *mut ElementOfImpl_ValueType, values: initializer_list_ValueType) {
    {
        rt::temp!(t_1, vector_ValueType);
        vector_ValueType::ctor_initializer_list_ValueType(t_1.p(), values);
        ElementOfImpl_ValueType::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_GenericKind_12(ret: *mut ElementOfImpl_GenericKind, mut values: array_GenericKind_12) {
    {
        rt::temp!(t_1, vector_GenericKind);
        vector_GenericKind::ctor___wrap_iter_GenericKind_ptr_0(
            t_1.p(),
            array_GenericKind_12::begin(&raw mut values),
            array_GenericKind_12::end(&raw mut values),
        );
        ElementOfImpl_GenericKind::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_10(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_10) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_10::begin(&raw mut values),
            array_WasmOpcode_10::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_117(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_117) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_117::begin(&raw mut values),
            array_WasmOpcode_117::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_11(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_11) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_11::begin(&raw mut values),
            array_WasmOpcode_11::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_12(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_12) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_12::begin(&raw mut values),
            array_WasmOpcode_12::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_1(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_1) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_1::begin(&raw mut values),
            array_WasmOpcode_1::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_2(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_2) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_2::begin(&raw mut values),
            array_WasmOpcode_2::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_3(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_3) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_3::begin(&raw mut values),
            array_WasmOpcode_3::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_4(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_4) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_4::begin(&raw mut values),
            array_WasmOpcode_4::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_50(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_50) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_50::begin(&raw mut values),
            array_WasmOpcode_50::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_7(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_7) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_7::begin(&raw mut values),
            array_WasmOpcode_7::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn ElementOf_WasmOpcode_8(ret: *mut ElementOfImpl_WasmOpcode, mut values: array_WasmOpcode_8) {
    {
        rt::temp!(t_1, vector_WasmOpcode);
        vector_WasmOpcode::ctor___wrap_iter_WasmOpcode_ptr_0(
            t_1.p(),
            array_WasmOpcode_8::begin(&raw mut values),
            array_WasmOpcode_8::end(&raw mut values),
        );
        ElementOfImpl_WasmOpcode::ctor(ret, t_1.live());
    }
}

pub unsafe fn Just_Value(ret: *mut ElementOfImpl_Value, val: *mut Value) {
    {
        rt::temp!(t_2, [Value; 1]);
        rt::temp!(t_1, __Cr_vector_Value_e452e);
        __Cr_vector_Value_e452e::ctor_initializer_list_Value(
            t_1.p(),
            std__initializer_list_Value_a2e39 {
                __begin_: {
                    let a_3 = t_2.p() as *mut Value;
                    Json_ctor_Value_ref_6eaf1(a_3, val);
                    t_2.live()
                } as *const Value,
                __size_: 1,
            },
        );
        ElementOfImpl_Value::ctor(ret, t_1.live());
    }
}

pub unsafe fn Just_bool(ret: *mut ElementOfImpl_bool, val: bool) {
    {
        let mut t_2 = rt::room!([bool; 1]);
        rt::temp!(t_1, vector_bool);
        vector_bool::ctor_initializer_list_bool(
            t_1.p(),
            initializer_list_bool {
                __begin_: {
                    t_2 = [val];
                    &raw const t_2
                } as *const bool,
                __size_: 1,
            },
        );
        ElementOfImpl_bool::ctor(ret, t_1.live());
    }
}

pub unsafe fn Just_i8(ret: *mut ElementOfImpl_i8, val: i8) {
    {
        let mut t_2 = rt::room!([i8; 1]);
        rt::temp!(t_1, vector_i8);
        vector_i8::ctor_initializer_list_i8(
            t_1.p(),
            initializer_list_i8 {
                __begin_: {
                    t_2 = [val];
                    &raw const t_2
                } as *const i8,
                __size_: 1,
            },
        );
        ElementOfImpl_i8::ctor(ret, t_1.live());
    }
}

pub unsafe fn Just_vector_u8(ret: *mut ElementOfImpl_vector_u8, val: *mut vector_u8) {
    {
        rt::temp!(t_2, [vector_u8; 1]);
        rt::temp!(t_1, vector_vector_u8);
        vector_vector_u8::ctor_initializer_list_vector_u8(
            t_1.p(),
            initializer_list_vector_u8 {
                __begin_: {
                    *t_2.p() = [vector_u8::new_vector_u8_ref(val)];
                    t_2.live()
                } as *const [vector_u8; 1] as *const vector_u8,
                __size_: 1,
            },
        );
        ElementOfImpl_vector_u8::ctor(ret, t_1.live());
    }
}

pub unsafe fn Just_vector_u16(ret: *mut ElementOfImpl_vector_u16, val: *mut __Cr_vector_u16_afb8d) {
    {
        rt::temp!(t_2, [__Cr_vector_u16_afb8d; 1]);
        rt::temp!(t_1, vector_vector_u16);
        vector_vector_u16::ctor_initializer_list_vector_u16(
            t_1.p(),
            initializer_list_vector_u16 {
                __begin_: {
                    *t_2.p() = [__Cr_vector_u16_afb8d::new_vector_u16_ref(val)];
                    t_2.live()
                } as *const [__Cr_vector_u16_afb8d; 1] as *const __Cr_vector_u16_afb8d,
                __size_: 1,
            },
        );
        ElementOfImpl_vector_u16::ctor(ret, t_1.live());
    }
}

pub unsafe fn Just_u32(ret: *mut ElementOfImpl_u32, val: u32) {
    {
        let mut t_2 = rt::room!([u32; 1]);
        rt::temp!(t_1, vector_u32);
        vector_u32::ctor_initializer_list_u32(
            t_1.p(),
            initializer_list_u32 {
                __begin_: {
                    t_2 = [val];
                    &raw const t_2
                } as *const u32,
                __size_: 1,
            },
        );
        ElementOfImpl_u32::ctor(ret, t_1.live());
    }
}

pub unsafe fn Just_SharedFlag(ret: *mut ElementOfImpl_SharedFlag, val: SharedFlag) {
    {
        let mut t_2 = rt::room!([SharedFlag; 1]);
        rt::temp!(t_1, vector_SharedFlag);
        vector_SharedFlag::ctor_initializer_list_SharedFlag(
            t_1.p(),
            initializer_list_SharedFlag {
                __begin_: {
                    t_2 = [val];
                    &raw const t_2
                } as *const SharedFlag,
                __size_: 1,
            },
        );
        ElementOfImpl_SharedFlag::ctor(ret, t_1.live());
    }
}

pub unsafe fn Just_FuzzExtMulPairwiseTree(ret: *mut ElementOfImpl_FuzzExtMulPairwiseTree, val: FuzzExtMulPairwiseTree) {
    {
        let mut t_2 = rt::room!([FuzzExtMulPairwiseTree; 1]);
        rt::temp!(t_1, vector_FuzzExtMulPairwiseTree);
        vector_FuzzExtMulPairwiseTree::ctor_initializer_list_FuzzExtMulPairwiseTree(
            t_1.p(),
            initializer_list_FuzzExtMulPairwiseTree {
                __begin_: {
                    t_2 = [val];
                    &raw const t_2
                } as *const FuzzExtMulPairwiseTree,
                __size_: 1,
            },
        );
        ElementOfImpl_FuzzExtMulPairwiseTree::ctor(ret, t_1.live());
    }
}

pub unsafe fn OneOf_Domain_Value_8c65(
    ret: *mut OneOfImpl_Domain_Value_566e,
    domains: *mut Domain_Value,
    domains_2: *mut Domain_Value,
    domains_3: *mut Domain_Value,
    domains_4: *mut Domain_Value,
) {
    {
        rt::temp!(t_1, Domain_Value);
        rt::temp!(t_2, Domain_Value);
        rt::temp!(t_3, Domain_Value);
        rt::temp!(t_4, Domain_Value);
        Domain_Value::ctor(t_1.p(), domains);
        OneOfImpl_Domain_Value_566e::ctor_Domain_Value(
            ret,
            t_1.live(),
            {
                Domain_Value::ctor(t_2.p(), domains_2);
                t_2.live()
            },
            {
                Domain_Value::ctor(t_3.p(), domains_3);
                t_3.live()
            },
            {
                Domain_Value::ctor(t_4.p(), domains_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn OneOf_Domain_Value_4686(
    ret: *mut OneOfImpl_Domain_Value_48b3,
    domains: *mut Domain_Value,
    domains_2: *mut MapImpl_fn_fb3d,
    domains_3: *mut MapImpl_fn_9d1d,
) {
    {
        rt::temp!(t_1, Domain_Value);
        rt::large_temp!(t_2, MapImpl_fn_fb3d);
        rt::large_temp!(t_3, MapImpl_fn_9d1d);
        Domain_Value::ctor(t_1.p(), domains);
        OneOfImpl_Domain_Value_48b3::ctor_Domain_Value(
            ret,
            t_1.live(),
            {
                MapImpl_fn_fb3d::internal_ctor_MapImpl_fn_fb3d_ref_cf7c1(t_2.p(), domains_2);
                t_2.live()
            },
            {
                MapImpl_fn_9d1d::internal_ctor_MapImpl_fn_9d1d_ref_9c187(t_3.p(), domains_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn OneOf_aaa3(
    ret: *mut OneOfImpl_8399,
    domains: *mut AggregateOfImpl_RecursionGroup_1_5817,
    domains_2: *mut AggregateOfImpl_RecursionGroup_1_5817,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_RecursionGroup_1_5817);
        rt::large_temp!(t_2, AggregateOfImpl_RecursionGroup_1_5817);
        AggregateOfImpl_RecursionGroup_1_5817::internal_ctor_AggregateOfImpl_RecursionGroup_1_5817_ref_39567(
            t_1.p(),
            domains,
        );
        OneOfImpl_8399::ctor_AggregateOfImpl_RecursionGroup_1_5817(ret, t_1.live(), {
            AggregateOfImpl_RecursionGroup_1_5817::internal_ctor_AggregateOfImpl_RecursionGroup_1_5817_ref_39567(
                t_2.p(),
                domains_2,
            );
            t_2.live()
        });
    }
}

pub unsafe fn OneOf_4c51(
    ret: *mut OneOfImpl_9ab7,
    domains: *mut BitFlagCombinationOfImpl_Flag,
    domains_2: *mut BitFlagCombinationOfImpl_Flag,
) {
    OneOfImpl_9ab7::ctor_BitFlagCombinationOfImpl_Flag(
        ret,
        &mut rt::scoped(BitFlagCombinationOfImpl_Flag::new(domains)).0,
        &mut rt::scoped(BitFlagCombinationOfImpl_Flag::new(domains_2)).0,
    );
}

pub unsafe fn OneOf_c717(ret: *mut OneOfImpl_2538, domains: *mut ElementOfImpl_i32, domains_2: *mut ArbitraryImpl_i32) {
    OneOfImpl_2538::ctor_ElementOfImpl_i32(
        ret,
        &mut rt::scoped(ElementOfImpl_i32::new(domains)).0,
        &mut rt::scoped(ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(domains_2)).0,
    );
}

pub unsafe fn OneOf_8c3d(
    ret: *mut OneOfImpl_9a48,
    domains: *mut ElementOfImpl_vector_u8,
    domains_2: *mut SequenceContainerOfImpl_vector_u8_8317,
    domains_3: *mut SequenceContainerOfImpl_vector_u8_7bbb,
    domains_4: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
) {
    {
        rt::temp!(t_4, ElementOfImpl_vector_u8);
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_u8_8317);
        rt::large_temp!(t_2, SequenceContainerOfImpl_vector_u8_7bbb);
        rt::large_temp!(t_3, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        *t_4.p() = ElementOfImpl_vector_u8::new(domains);
        OneOfImpl_9a48::ctor_ElementOfImpl_vector_u8(
            ret,
            t_4.live(),
            {
                SequenceContainerOfImpl_vector_u8_8317::internal_ctor_SequenceContainerOfImpl_vector_u8_8317_ref_f304c(
                    t_1.p(),
                    domains_2,
                );
                t_1.live()
            },
            {
                SequenceContainerOfImpl_vector_u8_7bbb::internal_ctor_SequenceContainerOfImpl_vector_u8_7bbb_ref_2ded2(
                    t_2.p(),
                    domains_3,
                );
                t_2.live()
            },
            {
                SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_2bbb5(t_3.p(), domains_4);
                t_3.live()
            },
        );
    }
}

pub unsafe fn OneOf_097b(
    ret: *mut OneOfImpl_2674,
    domains: *mut ElementOfImpl_vector_u16,
    domains_2: *mut SequenceContainerOfImpl_vector_u16_fa3a,
    domains_3: *mut SequenceContainerOfImpl_vector_u16_fd77,
    domains_4: *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
) {
    {
        rt::temp!(t_4, ElementOfImpl_vector_u16);
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_u16_fa3a);
        rt::large_temp!(t_2, SequenceContainerOfImpl_vector_u16_fd77);
        rt::large_temp!(t_3, SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16);
        *t_4.p() = ElementOfImpl_vector_u16::new(domains);
        OneOfImpl_2674::ctor_ElementOfImpl_vector_u16(
            ret,
            t_4.live(),
            {
                SequenceContainerOfImpl_vector_u16_fa3a::internal_ctor_SequenceContainerOfImpl_vector_u16_fa3a_ref_c50e8(t_1.p(), domains_2);
                t_1.live()
            },
            {
                SequenceContainerOfImpl_vector_u16_fd77::internal_ctor_SequenceContainerOfImpl_vector_u16_fd77_ref_f7284(t_2.p(), domains_3);
                t_2.live()
            },
            {
                SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16::internal_ctor_SequenceContainerOfImpl_vector_u16_ArbitraryImp_7b59b(t_3.p(), domains_4);
                t_3.live()
            },
        );
    }
}

pub unsafe fn OneOf_e146(ret: *mut OneOfImpl_bebd, domains: *mut ElementOfImpl_u32, domains_2: *mut InRangeImpl_u32) {
    {
        rt::temp!(t_2, ElementOfImpl_u32);
        rt::large_temp!(t_1, InRangeImpl_u32);
        *t_2.p() = ElementOfImpl_u32::new(domains);
        OneOfImpl_bebd::ctor_ElementOfImpl_u32(ret, t_2.live(), {
            InRangeImpl_u32::internal_ctor_InRangeImpl_u32_ref_f1f7b(t_1.p(), domains_2);
            t_1.live()
        });
    }
}

pub unsafe fn OneOf_a98b(
    ret: *mut OneOfImpl_9f26,
    domains: *mut ElementOfImpl_FuzzExtMulPairwiseTree,
    domains_2: *mut ElementOfImpl_FuzzExtMulPairwiseTree,
    domains_3: *mut MapImpl_Lambda_e246,
) {
    {
        rt::temp!(t_2, ElementOfImpl_FuzzExtMulPairwiseTree);
        rt::temp!(t_3, ElementOfImpl_FuzzExtMulPairwiseTree);
        rt::large_temp!(t_1, MapImpl_Lambda_e246);
        *t_2.p() = ElementOfImpl_FuzzExtMulPairwiseTree::new(domains);
        OneOfImpl_9f26::ctor_ElementOfImpl_FuzzExtMulPairwiseTree(
            ret,
            t_2.live(),
            {
                *t_3.p() = ElementOfImpl_FuzzExtMulPairwiseTree::new(domains_2);
                t_3.live()
            },
            {
                MapImpl_Lambda_e246::internal_ctor_MapImpl_Lambda_e246_ref_afbb1(t_1.p(), domains_3);
                t_1.live()
            },
        );
    }
}

pub unsafe fn OneOf_InRangeImpl_i8_ElementOfImpl_i8(
    ret: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    domains: *mut InRangeImpl_i8,
    domains_2: *mut ElementOfImpl_i8,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i8);
        rt::temp!(t_2, ElementOfImpl_i8);
        InRangeImpl_i8::internal_ctor_InRangeImpl_i8_ref_d4002(t_1.p(), domains);
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::ctor_InRangeImpl_i8(ret, t_1.live(), {
            *t_2.p() = ElementOfImpl_i8::new(domains_2);
            t_2.live()
        });
    }
}

pub unsafe fn OneOf_aafc(
    ret: *mut OneOfImpl_a0e3,
    domains: *mut MapImpl_Lambda_5faa,
    domains_2: *mut MapImpl_Lambda_e38c,
) {
    {
        rt::large_temp!(t_1, MapImpl_Lambda_5faa);
        rt::large_temp!(t_2, MapImpl_Lambda_e38c);
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_79ced(t_1.p(), domains);
        OneOfImpl_a0e3::ctor_MapImpl_Lambda_5faa(ret, t_1.live(), {
            MapImpl_Lambda_e38c::internal_ctor_MapImpl_Lambda_e38c_ref_e4223(t_2.p(), domains_2);
            t_2.live()
        });
    }
}

// Filter(predicate, inner) combinator creates a domain that filters out values
// with `predicate` from an `inner` domain.
//
// IMPORTANT: Use this only to filter out a small subset of the original domain,
// otherwise fuzzing won't be effective.
//
// Example usage:
//
//   Filter([](int x) { return x != kSentinel; }, Arbitrary<int>())
//
pub unsafe fn Filter_30de(
    ret: *mut FilterImpl_Flags,
    predicate: ArbitraryFlags_Lambda_58,
    inner: *mut MapImpl_Lambda_1679,
) {
    {
        rt::large_temp!(t_1, __Cr_function_fn_34486);
        rt::temp!(t_2, Domain_Flags);
        __Cr_function_fn_34486::ctor_Lambda_void(t_1.p(), predicate);
        FilterImpl_Flags::ctor_function_fn(ret, t_1.live(), {
            *t_2.p() = Domain_Flags::new_5caa(inner as *mut DomainBase_8c57);
            t_2.live()
        });
    }
}

pub unsafe fn Filter_94d8(
    ret: *mut FilterImpl_vector_FuzzBinopOp,
    predicate: Lambda,
    inner: *mut SequenceContainerOfImpl_a678,
) {
    {
        rt::large_temp!(t_1, __Cr_function_fn_1504a);
        rt::temp!(t_2, Domain_vector_FuzzBinopOp);
        __Cr_function_fn_1504a::ctor_Lambda_void(t_1.p(), predicate);
        FilterImpl_vector_FuzzBinopOp::ctor_function_fn(ret, t_1.live(), {
            *t_2.p() = Domain_vector_FuzzBinopOp::new_6f0a(inner as *mut domain_implementor_DomainBase_0147_00147);
            t_2.live()
        });
    }
}

// InRange(min, max) represents any value between [min, max], closed interval.
// Supports integral and floating point types.
//
// Example usage:
//
//   InRange(0.0, 1.0)  // Any probability value.
//
pub unsafe fn InRange_i8(ret: *mut InRangeImpl_i8, min: i8, max: i8) { InRangeImpl_i8::ctor_i8(ret, min, max); }

pub unsafe fn InRange_i32(ret: *mut InRangeImpl_i32, min: i32, max: i32) { InRangeImpl_i32::ctor_i32(ret, min, max); }

pub unsafe fn InRange_u8(ret: *mut InRangeImpl_u8, min: u8, max: u8) { InRangeImpl_u8::ctor_u8(ret, min, max); }

pub unsafe fn InRange_u32(ret: *mut InRangeImpl_u32, min: u32, max: u32) { InRangeImpl_u32::ctor_u32(ret, min, max); }

// BitFlagCombinationOf(flags) represents any combination of binary `flags` via
// bitwise operations.
//
// Example usage:
//
//   enum Options {
//     kFirst  = 1 << 0,
//     kSecond = 1 << 1,
//     kThird  = 1 << 2,
//   };
//
//   BitFlagCombinationOf({kFirst, kThird})
//
// will includes {0, kFirst, kThird,  kFirst | kThird}.
pub unsafe fn BitFlagCombinationOf_Flag(ret: *mut BitFlagCombinationOfImpl_Flag, flags: initializer_list_Flag) {
    BitFlagCombinationOfImpl_Flag::ctor(ret, MakeSpan_const_Flag(flags.begin(), flags.end()));
}

// ContainerOf<T>(inner) combinator creates a domain for a container T (eg, a
// std::vector, std::set, etc) where elements are created from `inner`.
//
// Example usage:
//
//   ContainerOf<std::vector<int>>(InRange(1, 2021))
//
// The domain also supports customizing the minimum and maximum size via the
// `WithSize`, `WithMinSize` and `WithMaxSize` functions. Eg:
//
//   ContainerOf<std::vector<int>>(Arbitrary<int>()).WithMaxSize(5)
//
pub unsafe fn ContainerOf_map_string_Value_30a9(
    ret: *mut AssociativeContainerOfImpl_map_string_Value_0029,
    inner: *mut AggregateOfImpl_22b7,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_22b7);
        AggregateOfImpl_22b7::internal_ctor_AggregateOfImpl_22b7_ref_2f0f4(t_1.p(), inner);
        AssociativeContainerOfImpl_map_string_Value_0029::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_set_i32_InRangeImpl_i32(
    ret: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    inner: *mut InRangeImpl_i32,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i32);
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_string_InRangeImpl_i8(
    ret: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
    inner: *mut InRangeImpl_i8,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i8);
        InRangeImpl_i8::internal_ctor_InRangeImpl_i8_ref_d4002(t_1.p(), inner);
        SequenceContainerOfImpl_string_InRangeImpl_i8::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_Value_Domain_Value(
    ret: *mut SequenceContainerOfImpl_vector_Value_Domain_Value,
    inner: *mut Domain_Value,
) {
    {
        rt::temp!(t_1, Domain_Value);
        Domain_Value::ctor(t_1.p(), inner);
        SequenceContainerOfImpl_vector_Value_Domain_Value::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_i32_InRangeImpl_i32(
    ret: *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    inner: *mut InRangeImpl_i32,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i32);
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
        SequenceContainerOfImpl_vector_i32_InRangeImpl_i32::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_u8_ArbitraryImpl_u8(
    ret: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    inner: *mut ArbitraryImpl_u8,
) {
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::ctor(
        ret,
        &mut rt::scoped(ArbitraryImpl_u8::new_ArbitraryImpl_u8_ref(inner)).0,
    );
}

pub unsafe fn ContainerOf_vector_u8_9783(
    ret: *mut SequenceContainerOfImpl_vector_u8_7bbb,
    inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
) {
    {
        rt::large_temp!(t_1, internal_MapImpl_Lambda_InRangeImpl_i8_69b67);
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_be131(
            t_1.p(),
            inner,
        );
        SequenceContainerOfImpl_vector_u8_7bbb::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_u8_f342(
    ret: *mut SequenceContainerOfImpl_vector_u8_8317,
    inner: *mut MapImpl_Lambda_06ff,
) {
    {
        rt::large_temp!(t_1, MapImpl_Lambda_06ff);
        MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_a0542(t_1.p(), inner);
        SequenceContainerOfImpl_vector_u8_8317::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_u16_ArbitraryImpl_u16(
    ret: *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    inner: *mut ArbitraryImpl_u16,
) {
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16::ctor(
        ret,
        &mut rt::scoped(ArbitraryImpl_u16::new_ArbitraryImpl_u16_ref(inner)).0,
    );
}

pub unsafe fn ContainerOf_vector_u16_0b78(
    ret: *mut SequenceContainerOfImpl_vector_u16_fd77,
    inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
) {
    {
        rt::large_temp!(t_1, internal_MapImpl_Lambda_InRangeImpl_i8_ff510);
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_b0f9d(
            t_1.p(),
            inner,
        );
        SequenceContainerOfImpl_vector_u16_fd77::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_u16_5646(
    ret: *mut SequenceContainerOfImpl_vector_u16_fa3a,
    inner: *mut MapImpl_Lambda_3ac6,
) {
    {
        rt::large_temp!(t_1, MapImpl_Lambda_3ac6);
        MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_2a47f(t_1.p(), inner);
        SequenceContainerOfImpl_vector_u16_fa3a::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_24f2(
    ret: *mut SequenceContainerOfImpl_cccd,
    inner: *mut AggregateOfImpl_DriverActionSpec_3f17,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_DriverActionSpec_3f17);
        AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_eb7d8(
            t_1.p(),
            inner,
        );
        SequenceContainerOfImpl_cccd::ctor_AggregateOfImpl_DriverActionSpec_3f17(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_EdgeSpec_5e28(
    ret: *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    inner: *mut AggregateOfImpl_EdgeSpec_1_4dbe,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_EdgeSpec_1_4dbe);
        AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_415f0(t_1.p(), inner);
        SequenceContainerOfImpl_vector_EdgeSpec_0b25::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_98de(
    ret: *mut SequenceContainerOfImpl_4edc,
    inner: *mut AggregateOfImpl_SourceModuleSpec_d111,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_SourceModuleSpec_d111);
        AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_d2495(
            t_1.p(),
            inner,
        );
        SequenceContainerOfImpl_4edc::ctor_AggregateOfImpl_SourceModuleSpec_d111(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_StmtSpec_b00f(
    ret: *mut SequenceContainerOfImpl_vector_StmtSpec_3667,
    inner: *mut AggregateOfImpl_StmtSpec_1_041e,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_StmtSpec_1_041e);
        AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_de6ab(t_1.p(), inner);
        SequenceContainerOfImpl_vector_StmtSpec_3667::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_3c27(ret: *mut SequenceContainerOfImpl_0fef, inner: *mut ElementOfImpl_SyntheticModuleKind) {
    SequenceContainerOfImpl_0fef::ctor_ElementOfImpl_SyntheticModuleKind(
        ret,
        &mut rt::scoped(ElementOfImpl_SyntheticModuleKind::new(inner)).0,
    );
}

pub unsafe fn ContainerOf_1216(ret: *mut SequenceContainerOfImpl_a678, inner: *mut Domain_FuzzBinopOp) {
    {
        rt::temp!(t_1, Domain_FuzzBinopOp);
        Domain_FuzzBinopOp::ctor(t_1.p(), inner);
        SequenceContainerOfImpl_a678::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_FieldType_0e6a(
    ret: *mut SequenceContainerOfImpl_vector_FieldType_ad7d,
    inner: *mut AggregateOfImpl_FieldType_1_661c,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_FieldType_1_661c);
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_99dff(t_1.p(), inner);
        SequenceContainerOfImpl_vector_FieldType_ad7d::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_Module_Domain_Module(
    ret: *mut SequenceContainerOfImpl_vector_Module_Domain_Module,
    inner: *mut Domain_Module,
) {
    {
        rt::temp!(t_1, Domain_Module);
        Domain_Module::ctor(t_1.p(), inner);
        SequenceContainerOfImpl_vector_Module_Domain_Module::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_2efa(ret: *mut SequenceContainerOfImpl_6df2, inner: *mut OneOfImpl_8399) {
    {
        rt::large_temp!(t_1, OneOfImpl_8399);
        OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_11e0f(t_1.p(), inner);
        SequenceContainerOfImpl_6df2::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_SubType_0c69(
    ret: *mut SequenceContainerOfImpl_vector_SubType_db79,
    inner: *mut MapImpl_Lambda_4042,
) {
    {
        rt::large_temp!(t_1, MapImpl_Lambda_4042);
        MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_9cd71(t_1.p(), inner);
        SequenceContainerOfImpl_vector_SubType_db79::ctor(ret, t_1.live());
    }
}

pub unsafe fn ContainerOf_vector_ValType_d12a(
    ret: *mut SequenceContainerOfImpl_vector_ValType_dc8a,
    inner: *mut MapImpl_Lambda_5faa,
) {
    {
        rt::large_temp!(t_1, MapImpl_Lambda_5faa);
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_79ced(t_1.p(), inner);
        SequenceContainerOfImpl_vector_ValType_dc8a::ctor(ret, t_1.live());
    }
}

#[inline]
pub unsafe fn AsciiChar(ret: *mut InRangeImpl_i8) { InRange_i8(ret, 0, 127); }

#[inline]
pub unsafe fn PrintableAsciiChar(ret: *mut InRangeImpl_i8) { InRange_i8(ret, 32, 126); }

// StringOf(inner) combinator creates a `std::string` domain with characters of
// the `inner` domain.
//
// Example usage:
//
//   StringOf(AsciiChar())
//
#[inline]
pub unsafe fn StringOf_InRangeImpl_i8(
    ret: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
    inner: *mut InRangeImpl_i8,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i8);
        InRangeImpl_i8::internal_ctor_InRangeImpl_i8_ref_d4002(t_1.p(), inner);
        ContainerOf_string_InRangeImpl_i8(ret, t_1.live());
    }
}

// AsciiString() represents `std::string`-s composed of ASCII characters.
#[inline]
pub unsafe fn AsciiString(ret: *mut SequenceContainerOfImpl_string_InRangeImpl_i8) {
    {
        rt::large_temp!(t_1, InRangeImpl_i8);
        AsciiChar(t_1.p());
        StringOf_InRangeImpl_i8(ret, t_1.live());
    }
}

// StructOf<T>(inner...) combinator creates a user-defined type `T` domain with
// fields of the `inner...` domains.
//
// Example usage:
//
//   struct Thing {
//     int id;
//     std::string name;
//   };
//
//   StructOf<MyType>(InRange(0, 10), Arbitrary<std::string>())
//
pub unsafe fn StructOf_DriverActionSpec_0600(
    ret: *mut AggregateOfImpl_DriverActionSpec_3f17,
    inner: *mut ElementOfImpl_DriverActionKind,
    inner_2: *mut ArbitraryImpl_u8,
) {
    AggregateOfImpl_DriverActionSpec_3f17::ctor_in_place_t(
        ret,
        in_place,
        &mut rt::scoped(ElementOfImpl_DriverActionKind::new(inner)).0,
        &mut rt::scoped(ArbitraryImpl_u8::new_ArbitraryImpl_u8_ref(inner_2)).0,
    );
}

pub unsafe fn StructOf_EdgeSpec_4b49(
    ret: *mut AggregateOfImpl_EdgeSpec_1_4dbe,
    inner: *mut ArbitraryImpl_u8,
    inner_2: *mut ElementOfImpl_EdgeKind,
) {
    AggregateOfImpl_EdgeSpec_1_4dbe::ctor_in_place_t(
        ret,
        in_place,
        &mut rt::scoped(ArbitraryImpl_u8::new_ArbitraryImpl_u8_ref(inner)).0,
        &mut rt::scoped(ElementOfImpl_EdgeKind::new(inner_2)).0,
    );
}

pub unsafe fn StructOf_ModuleGraphSpec_5663(
    ret: *mut AggregateOfImpl_ModuleGraphSpec_b23a,
    inner: *mut SequenceContainerOfImpl_4edc,
    inner_2: *mut SequenceContainerOfImpl_0fef,
    inner_3: *mut SequenceContainerOfImpl_cccd,
) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_4edc);
        rt::large_temp!(t_2, SequenceContainerOfImpl_0fef);
        rt::large_temp!(t_3, SequenceContainerOfImpl_cccd);
        SequenceContainerOfImpl_4edc::internal_ctor_SequenceContainerOfImpl_4edc_ref_c61fb(t_1.p(), inner);
        AggregateOfImpl_ModuleGraphSpec_b23a::ctor_in_place_t(
            ret,
            in_place,
            t_1.live(),
            {
                SequenceContainerOfImpl_0fef::internal_ctor_SequenceContainerOfImpl_0fef_ref_9ac2b(t_2.p(), inner_2);
                t_2.live()
            },
            {
                SequenceContainerOfImpl_cccd::internal_ctor_SequenceContainerOfImpl_cccd_ref_939a1(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn StructOf_SourceModuleSpec_cd3f(
    ret: *mut AggregateOfImpl_SourceModuleSpec_d111,
    inner: *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    inner_2: *mut ElementOfImpl_DefaultExportKind,
    inner_3: *mut InRangeImpl_u8,
    inner_4: *mut AggregateOfImpl_ThenExportSpec_1_e32b,
    inner_5: *mut SequenceContainerOfImpl_vector_StmtSpec_3667,
) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_EdgeSpec_0b25);
        rt::temp!(t_5, ElementOfImpl_DefaultExportKind);
        rt::large_temp!(t_2, InRangeImpl_u8);
        rt::large_temp!(t_3, AggregateOfImpl_ThenExportSpec_1_e32b);
        rt::large_temp!(t_4, SequenceContainerOfImpl_vector_StmtSpec_3667);
        SequenceContainerOfImpl_vector_EdgeSpec_0b25::internal_ctor_SequenceContainerOfImpl_vector_EdgeSpec_0b25_re_971c6(t_1.p(), inner);
        AggregateOfImpl_SourceModuleSpec_d111::ctor_in_place_t(
            ret,
            in_place,
            t_1.live(),
            {
                *t_5.p() = ElementOfImpl_DefaultExportKind::new(inner_2);
                t_5.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_2.p(), inner_3);
                t_2.live()
            },
            {
                AggregateOfImpl_ThenExportSpec_1_e32b::internal_ctor_AggregateOfImpl_ThenExportSpec_1_e32b_ref_7dd68(
                    t_3.p(),
                    inner_4,
                );
                t_3.live()
            },
            {
                SequenceContainerOfImpl_vector_StmtSpec_3667::internal_ctor_SequenceContainerOfImpl_vector_StmtSpec_3667_re_91110(t_4.p(), inner_5);
                t_4.live()
            },
        );
    }
}

pub unsafe fn StructOf_StmtSpec_cab9(
    ret: *mut AggregateOfImpl_StmtSpec_1_041e,
    inner: *mut ElementOfImpl_WrapperKind,
    inner_2: *mut ElementOfImpl_OpKind,
    inner_3: *mut ElementOfImpl_OpKind,
    inner_4: *mut ArbitraryImpl_u8,
) {
    AggregateOfImpl_StmtSpec_1_041e::ctor_in_place_t(
        ret,
        in_place,
        &mut rt::scoped(ElementOfImpl_WrapperKind::new(inner)).0,
        &mut rt::scoped(ElementOfImpl_OpKind::new(inner_2)).0,
        &mut rt::scoped(ElementOfImpl_OpKind::new(inner_3)).0,
        &mut rt::scoped(ArbitraryImpl_u8::new_ArbitraryImpl_u8_ref(inner_4)).0,
    );
}

pub unsafe fn StructOf_ThenExportSpec_bb3d(
    ret: *mut AggregateOfImpl_ThenExportSpec_1_e32b,
    inner: *mut ElementOfImpl_ThenSettleKind,
    inner_2: *mut ElementOfImpl_OpKind,
    inner_3: *mut ArbitraryImpl_u8,
) {
    AggregateOfImpl_ThenExportSpec_1_e32b::ctor_in_place_t(
        ret,
        in_place,
        &mut rt::scoped(ElementOfImpl_ThenSettleKind::new(inner)).0,
        &mut rt::scoped(ElementOfImpl_OpKind::new(inner_2)).0,
        &mut rt::scoped(ArbitraryImpl_u8::new_ArbitraryImpl_u8_ref(inner_3)).0,
    );
}

pub unsafe fn StructOf_ArrayType_33e4(
    ret: *mut AggregateOfImpl_ArrayType_1_e6c3,
    inner: *mut AggregateOfImpl_FieldType_1_661c,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_FieldType_1_661c);
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_99dff(t_1.p(), inner);
        AggregateOfImpl_ArrayType_1_e6c3::ctor_in_place_t(ret, in_place, t_1.live());
    }
}

pub unsafe fn StructOf_FieldType_6cef(
    ret: *mut AggregateOfImpl_FieldType_1_661c,
    inner: *mut OneOfImpl_a0e3,
    inner_2: *mut ArbitraryImpl_bool,
) {
    {
        rt::large_temp!(t_1, OneOfImpl_a0e3);
        rt::temp!(t_2, ArbitraryImpl_bool);
        OneOfImpl_a0e3::internal_ctor_OneOfImpl_a0e3_ref_2726b(t_1.p(), inner);
        AggregateOfImpl_FieldType_1_661c::ctor_in_place_t(ret, in_place, t_1.live(), {
            *t_2.p() = ArbitraryImpl_bool::new(inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn StructOf_FunctionType_cc7a(
    ret: *mut AggregateOfImpl_FunctionType_1_8b68,
    inner: *mut SequenceContainerOfImpl_vector_ValType_dc8a,
    inner_2: *mut SequenceContainerOfImpl_vector_ValType_dc8a,
) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_ValType_dc8a);
        rt::large_temp!(t_2, SequenceContainerOfImpl_vector_ValType_dc8a);
        SequenceContainerOfImpl_vector_ValType_dc8a::internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_37cd0(t_1.p(), inner);
        AggregateOfImpl_FunctionType_1_8b68::ctor_in_place_t(ret, in_place, t_1.live(), {
            SequenceContainerOfImpl_vector_ValType_dc8a::internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_37cd0(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn StructOf_Module_456c(ret: *mut AggregateOfImpl_Module_1_7774, inner: *mut SequenceContainerOfImpl_6df2) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_6df2);
        SequenceContainerOfImpl_6df2::internal_ctor_SequenceContainerOfImpl_6df2_ref_e9c87(t_1.p(), inner);
        AggregateOfImpl_Module_1_7774::ctor_in_place_t(ret, in_place, t_1.live());
    }
}

pub unsafe fn StructOf_NumType_ElementOfImpl_ValueType(
    ret: *mut AggregateOfImpl_NumType_1_7ad2,
    inner: *mut ElementOfImpl_ValueType,
) {
    AggregateOfImpl_NumType_1_7ad2::ctor_in_place_t(
        ret,
        in_place,
        &mut rt::scoped(ElementOfImpl_ValueType::new(inner)).0,
    );
}

pub unsafe fn StructOf_RecursionGroup_5901(
    ret: *mut AggregateOfImpl_RecursionGroup_1_5817,
    inner: *mut SequenceContainerOfImpl_vector_SubType_db79,
    inner_2: *mut ElementOfImpl_bool,
) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_SubType_db79);
        rt::temp!(t_2, ElementOfImpl_bool);
        SequenceContainerOfImpl_vector_SubType_db79::internal_ctor_SequenceContainerOfImpl_vector_SubType_db79_ref_2f364(t_1.p(), inner);
        AggregateOfImpl_RecursionGroup_1_5817::ctor_in_place_t(ret, in_place, t_1.live(), {
            *t_2.p() = ElementOfImpl_bool::new(inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn StructOf_StructType_adc6(
    ret: *mut AggregateOfImpl_StructType_1_323a,
    inner: *mut SequenceContainerOfImpl_vector_FieldType_ad7d,
) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_FieldType_ad7d);
        SequenceContainerOfImpl_vector_FieldType_ad7d::internal_ctor_SequenceContainerOfImpl_vector_FieldType_ad7d_r_af885(t_1.p(), inner);
        AggregateOfImpl_StructType_1_323a::ctor_in_place_t(ret, in_place, t_1.live());
    }
}

// PairOf(inner1, inner2) combinator creates a `std::pair` domain where the
// first element is of `inner1` domain, and the second element is of `inner2`
// domain.
//
// Example usage:
//
//   PairOf(InRange(0, 10), Arbitrary<std::string>())
//
pub unsafe fn PairOf_fa21(
    ret: *mut AggregateOfImpl_22b7,
    inner1: *mut ArbitraryImpl_string,
    inner2: *mut Domain_Value,
) {
    {
        rt::large_temp!(t_1, ArbitraryImpl_string);
        rt::temp!(t_2, Domain_Value);
        ArbitraryImpl_string::internal_ctor_ArbitraryImpl_string_ref_0463f(t_1.p(), inner1);
        AggregateOfImpl_22b7::ctor_in_place_t(ret, in_place, t_1.live(), {
            Domain_Value::ctor(t_2.p(), inner2);
            t_2.live()
        });
    }
}

// TupleOf(inner...) combinator creates a `std::tuple` domain with elements of
// `inner...` domains.
//
// Example usage:
//
//   TupleOf(InRange(0, 10), Arbitrary<std::string>())
//
pub unsafe fn TupleOf_6a69(
    ret: *mut AggregateOfImpl_0eec,
    inner: *mut AggregateOfImpl_array_Simd128_4_f915,
    inner_2: *mut Domain_FuzzExtMulPairwiseTree,
    inner_3: *mut InRangeImpl_i32,
    inner_4: *mut ArbitraryImpl_bool,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_array_Simd128_4_f915);
        rt::temp!(t_2, Domain_FuzzExtMulPairwiseTree);
        rt::large_temp!(t_3, InRangeImpl_i32);
        rt::temp!(t_4, ArbitraryImpl_bool);
        AggregateOfImpl_array_Simd128_4_f915::internal_ctor_AggregateOfImpl_array_Simd128_4_f915_ref_dc144(
            t_1.p(),
            inner,
        );
        AggregateOfImpl_0eec::ctor_in_place_t(
            ret,
            in_place,
            t_1.live(),
            {
                Domain_FuzzExtMulPairwiseTree::ctor(t_2.p(), inner_2);
                t_2.live()
            },
            {
                InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_3.p(), inner_3);
                t_3.live()
            },
            {
                *t_4.p() = ArbitraryImpl_bool::new(inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn TupleOf_5da3(ret: *mut AggregateOfImpl_c116, inner: *mut AggregateOfImpl_ModuleGraphSpec_b23a) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_ModuleGraphSpec_b23a);
        AggregateOfImpl_ModuleGraphSpec_b23a::internal_ctor_AggregateOfImpl_ModuleGraphSpec_b23a_ref_f7b50(
            t_1.p(),
            inner,
        );
        AggregateOfImpl_c116::ctor_in_place_t(ret, in_place, t_1.live());
    }
}

pub unsafe fn TupleOf_64ad(
    ret: *mut AggregateOfImpl_a415,
    inner: *mut ArbitraryImpl_i32,
    inner_2: *mut ArbitraryImpl_i32,
    inner_3: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    inner_4: *mut ArbitraryImpl_bool,
) {
    {
        rt::temp!(t_2, ArbitraryImpl_i32);
        rt::temp!(t_3, ArbitraryImpl_i32);
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        rt::temp!(t_4, ArbitraryImpl_bool);
        *t_2.p() = ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(inner);
        AggregateOfImpl_a415::ctor_in_place_t(
            ret,
            in_place,
            t_2.live(),
            {
                *t_3.p() = ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(inner_2);
                t_3.live()
            },
            {
                SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_2bbb5(t_1.p(), inner_3);
                t_1.live()
            },
            {
                *t_4.p() = ArbitraryImpl_bool::new(inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn TupleOf_fba5(
    ret: *mut AggregateOfImpl_daa3,
    inner: *mut ArbitraryImpl_i32,
    inner_2: *mut ArbitraryImpl_i32,
    inner_3: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
) {
    {
        rt::temp!(t_2, ArbitraryImpl_i32);
        rt::temp!(t_3, ArbitraryImpl_i32);
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
        *t_2.p() = ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(inner);
        AggregateOfImpl_daa3::ctor_in_place_t(
            ret,
            in_place,
            t_2.live(),
            {
                *t_3.p() = ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(inner_2);
                t_3.live()
            },
            {
                SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_2bbb5(t_1.p(), inner_3);
                t_1.live()
            },
        );
    }
}

pub unsafe fn TupleOf_ArbitraryImpl_string(
    ret: *mut AggregateOfImpl_tuple_string_0_cf4a,
    inner: *mut ArbitraryImpl_string,
) {
    {
        rt::large_temp!(t_1, ArbitraryImpl_string);
        ArbitraryImpl_string::internal_ctor_ArbitraryImpl_string_ref_0463f(t_1.p(), inner);
        AggregateOfImpl_tuple_string_0_cf4a::ctor_in_place_t(ret, in_place, t_1.live());
    }
}

pub unsafe fn TupleOf_eacd(
    ret: *mut AggregateOfImpl_0700,
    inner: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    inner_2: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
) {
    {
        rt::large_temp!(t_1, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32);
        rt::large_temp!(t_2, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32);
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__110f8(t_1.p(), inner);
        AggregateOfImpl_0700::ctor_in_place_t(ret, in_place, t_1.live(), {
            AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__110f8(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn TupleOf_adfa(
    ret: *mut AggregateOfImpl_fdc7,
    inner: *mut ElementOfImpl_WasmOpcode,
    inner_2: *mut Domain_Float32,
    inner_3: *mut Domain_Float32,
) {
    {
        rt::temp!(t_3, ElementOfImpl_WasmOpcode);
        rt::temp!(t_1, Domain_Float32);
        rt::temp!(t_2, Domain_Float32);
        *t_3.p() = ElementOfImpl_WasmOpcode::new(inner);
        AggregateOfImpl_fdc7::ctor_in_place_t(
            ret,
            in_place,
            t_3.live(),
            {
                Domain_Float32::ctor(t_1.p(), inner_2);
                t_1.live()
            },
            {
                Domain_Float32::ctor(t_2.p(), inner_3);
                t_2.live()
            },
        );
    }
}

pub unsafe fn TupleOf_c1b0(
    ret: *mut AggregateOfImpl_501d,
    inner: *mut ElementOfImpl_WasmOpcode,
    inner_2: *mut Domain_Float32,
) {
    {
        rt::temp!(t_2, ElementOfImpl_WasmOpcode);
        rt::temp!(t_1, Domain_Float32);
        *t_2.p() = ElementOfImpl_WasmOpcode::new(inner);
        AggregateOfImpl_501d::ctor_in_place_t(ret, in_place, t_2.live(), {
            Domain_Float32::ctor(t_1.p(), inner_2);
            t_1.live()
        });
    }
}

pub unsafe fn TupleOf_793c(
    ret: *mut AggregateOfImpl_a0e1,
    inner: *mut ElementOfImpl_WasmOpcode,
    inner_2: *mut AggregateOfImpl_array_Simd128_3_fe02,
    inner_3: *mut InRangeImpl_i32,
    inner_4: *mut ArbitraryImpl_bool,
) {
    {
        rt::temp!(t_3, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_1, AggregateOfImpl_array_Simd128_3_fe02);
        rt::large_temp!(t_2, InRangeImpl_i32);
        rt::temp!(t_4, ArbitraryImpl_bool);
        *t_3.p() = ElementOfImpl_WasmOpcode::new(inner);
        AggregateOfImpl_a0e1::ctor_in_place_t(
            ret,
            in_place,
            t_3.live(),
            {
                AggregateOfImpl_array_Simd128_3_fe02::internal_ctor_AggregateOfImpl_array_Simd128_3_fe02_ref_40604(
                    t_1.p(),
                    inner_2,
                );
                t_1.live()
            },
            {
                InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_2.p(), inner_3);
                t_2.live()
            },
            {
                *t_4.p() = ArbitraryImpl_bool::new(inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn TupleOf_6ddc(
    ret: *mut AggregateOfImpl_860a,
    inner: *mut ElementOfImpl_WasmOpcode,
    inner_2: *mut ElementOfImpl_WasmOpcode,
    inner_3: *mut Domain_Simd128,
    inner_4: *mut FilterImpl_vector_FuzzBinopOp,
) {
    {
        rt::temp!(t_3, ElementOfImpl_WasmOpcode);
        rt::temp!(t_4, ElementOfImpl_WasmOpcode);
        rt::temp!(t_1, Domain_Simd128);
        rt::large_temp!(t_2, FilterImpl_vector_FuzzBinopOp);
        *t_3.p() = ElementOfImpl_WasmOpcode::new(inner);
        AggregateOfImpl_860a::ctor_in_place_t(
            ret,
            in_place,
            t_3.live(),
            {
                *t_4.p() = ElementOfImpl_WasmOpcode::new(inner_2);
                t_4.live()
            },
            {
                Domain_Simd128::ctor(t_1.p(), inner_3);
                t_1.live()
            },
            {
                FilterImpl_vector_FuzzBinopOp::internal_ctor_FilterImpl_vector_FuzzBinopOp_ref_e573e(t_2.p(), inner_4);
                t_2.live()
            },
        );
    }
}

pub unsafe fn TupleOf_5171(
    ret: *mut AggregateOfImpl_aa58,
    inner: *mut ElementOfImpl_WasmOpcode,
    inner_2: *mut ElementOfImpl_WasmOpcode,
    inner_3: *mut ElementOfImpl_WasmOpcode,
    inner_4: *mut AggregateOfImpl_array_Simd128_4_f915,
    inner_5: *mut AggregateOfImpl_array_u8_16_0_89f1,
    inner_6: *mut AggregateOfImpl_array_u8_16_0_89f1,
    inner_7: *mut AggregateOfImpl_array_u8_16_0_89f1,
    inner_8: *mut AggregateOfImpl_array_u8_16_0_89f1,
    inner_9: *mut AggregateOfImpl_array_u8_16_0_89f1,
    inner_10: *mut AggregateOfImpl_array_u8_16_0_89f1,
    inner_11: *mut InRangeImpl_i32,
    inner_12: *mut ArbitraryImpl_bool,
) {
    {
        rt::temp!(t_9, ElementOfImpl_WasmOpcode);
        rt::temp!(t_10, ElementOfImpl_WasmOpcode);
        rt::temp!(t_11, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_1, AggregateOfImpl_array_Simd128_4_f915);
        rt::large_temp!(t_2, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_3, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_4, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_5, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_6, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_7, AggregateOfImpl_array_u8_16_0_89f1);
        rt::large_temp!(t_8, InRangeImpl_i32);
        rt::temp!(t_12, ArbitraryImpl_bool);
        *t_9.p() = ElementOfImpl_WasmOpcode::new(inner);
        AggregateOfImpl_aa58::ctor_in_place_t(
            ret,
            in_place,
            t_9.live(),
            {
                *t_10.p() = ElementOfImpl_WasmOpcode::new(inner_2);
                t_10.live()
            },
            {
                *t_11.p() = ElementOfImpl_WasmOpcode::new(inner_3);
                t_11.live()
            },
            {
                AggregateOfImpl_array_Simd128_4_f915::internal_ctor_AggregateOfImpl_array_Simd128_4_f915_ref_dc144(
                    t_1.p(),
                    inner_4,
                );
                t_1.live()
            },
            {
                AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                    t_2.p(),
                    inner_5,
                );
                t_2.live()
            },
            {
                AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                    t_3.p(),
                    inner_6,
                );
                t_3.live()
            },
            {
                AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                    t_4.p(),
                    inner_7,
                );
                t_4.live()
            },
            {
                AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                    t_5.p(),
                    inner_8,
                );
                t_5.live()
            },
            {
                AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                    t_6.p(),
                    inner_9,
                );
                t_6.live()
            },
            {
                AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                    t_7.p(),
                    inner_10,
                );
                t_7.live()
            },
            {
                InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_8.p(), inner_11);
                t_8.live()
            },
            {
                *t_12.p() = ArbitraryImpl_bool::new(inner_12);
                t_12.live()
            },
        );
    }
}

pub unsafe fn TupleOf_dc8a(
    ret: *mut AggregateOfImpl_0be6,
    inner: *mut ElementOfImpl_WasmOpcode,
    inner_2: *mut ElementOfImpl_WasmOpcode,
    inner_3: *mut ElementOfImpl_WasmOpcode,
    inner_4: *mut ElementOfImpl_WasmOpcode,
    inner_5: *mut AggregateOfImpl_array_Simd128_2_fa4c,
    inner_6: *mut OneOfImpl_2538,
    inner_7: *mut InRangeImpl_u8,
    inner_8: *mut InRangeImpl_i32,
    inner_9: *mut ArbitraryImpl_bool,
) {
    {
        rt::temp!(t_5, ElementOfImpl_WasmOpcode);
        rt::temp!(t_6, ElementOfImpl_WasmOpcode);
        rt::temp!(t_7, ElementOfImpl_WasmOpcode);
        rt::temp!(t_8, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_1, AggregateOfImpl_array_Simd128_2_fa4c);
        rt::large_temp!(t_2, OneOfImpl_2538);
        rt::large_temp!(t_3, InRangeImpl_u8);
        rt::large_temp!(t_4, InRangeImpl_i32);
        rt::temp!(t_9, ArbitraryImpl_bool);
        *t_5.p() = ElementOfImpl_WasmOpcode::new(inner);
        AggregateOfImpl_0be6::ctor_in_place_t(
            ret,
            in_place,
            t_5.live(),
            {
                *t_6.p() = ElementOfImpl_WasmOpcode::new(inner_2);
                t_6.live()
            },
            {
                *t_7.p() = ElementOfImpl_WasmOpcode::new(inner_3);
                t_7.live()
            },
            {
                *t_8.p() = ElementOfImpl_WasmOpcode::new(inner_4);
                t_8.live()
            },
            {
                AggregateOfImpl_array_Simd128_2_fa4c::internal_ctor_AggregateOfImpl_array_Simd128_2_fa4c_ref_52b9f(
                    t_1.p(),
                    inner_5,
                );
                t_1.live()
            },
            {
                OneOfImpl_2538::internal_ctor_OneOfImpl_2538_ref_a9894(t_2.p(), inner_6);
                t_2.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_3.p(), inner_7);
                t_3.live()
            },
            {
                InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_4.p(), inner_8);
                t_4.live()
            },
            {
                *t_9.p() = ArbitraryImpl_bool::new(inner_9);
                t_9.live()
            },
        );
    }
}

pub unsafe fn TupleOf_InRangeImpl_i32(
    ret: *mut AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    inner: *mut InRangeImpl_i32,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i32);
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
        AggregateOfImpl_tuple_i32_0_InRangeImpl_i32::ctor_in_place_t(ret, in_place, t_1.live());
    }
}

pub unsafe fn TupleOf_MapImpl_fn_Domain_Value(
    ret: *mut AggregateOfImpl_tuple_string_0_4be0,
    inner: *mut MapImpl_fn_Domain_Value,
) {
    {
        rt::large_temp!(t_1, MapImpl_fn_Domain_Value);
        MapImpl_fn_Domain_Value::internal_ctor_MapImpl_fn_Domain_Value_ref_9bf10(t_1.p(), inner);
        AggregateOfImpl_tuple_string_0_4be0::ctor_in_place_t(ret, in_place, t_1.live());
    }
}

pub unsafe fn TupleOf_16d9(
    ret: *mut AggregateOfImpl_ef16,
    inner: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
    inner_2: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_string_InRangeImpl_i8);
        rt::large_temp!(t_2, SequenceContainerOfImpl_string_InRangeImpl_i8);
        SequenceContainerOfImpl_string_InRangeImpl_i8::internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_ef42e(t_1.p(), inner);
        AggregateOfImpl_ef16::ctor_in_place_t(ret, in_place, t_1.live(), {
            SequenceContainerOfImpl_string_InRangeImpl_i8::internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_ef42e(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn TupleOf_20a3(
    ret: *mut AggregateOfImpl_85b5,
    inner: *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    inner_2: *mut InRangeImpl_i32,
) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32);
        rt::large_temp!(t_2, InRangeImpl_i32);
        SequenceContainerOfImpl_vector_i32_InRangeImpl_i32::internal_ctor_SequenceContainerOfImpl_vector_i32_InRangeImpl__777b6(t_1.p(), inner);
        AggregateOfImpl_85b5::ctor_in_place_t(ret, in_place, t_1.live(), {
            InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn TupleOf_691a(
    ret: *mut AggregateOfImpl_0512,
    inner: *mut SequenceContainerOfImpl_vector_Module_Domain_Module,
) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_Module_Domain_Module);
        SequenceContainerOfImpl_vector_Module_Domain_Module::internal_ctor_SequenceContainerOfImpl_vector_Module_Domain_Mo_7a06f(t_1.p(), inner);
        AggregateOfImpl_0512::ctor_in_place_t(ret, in_place, t_1.live());
    }
}

pub unsafe fn TupleOf_edb5(
    ret: *mut AggregateOfImpl_fd18,
    inner: *mut InGrammarImpl_PatternNode,
    inner_2: *mut Domain_Flags,
    inner_3: *mut Domain_vector_u8,
) {
    {
        rt::temp!(t_3, InGrammarImpl_PatternNode);
        rt::temp!(t_1, Domain_Flags);
        rt::temp!(t_2, Domain_vector_u8);
        *t_3.p() = InGrammarImpl_PatternNode::new_InGrammarImpl_PatternNode_ref(inner);
        AggregateOfImpl_fd18::ctor_in_place_t(
            ret,
            in_place,
            t_3.live(),
            {
                Domain_Flags::ctor(t_1.p(), inner_2);
                t_1.live()
            },
            {
                Domain_vector_u8::ctor(t_2.p(), inner_3);
                t_2.live()
            },
        );
    }
}

pub unsafe fn TupleOf_7fab(
    ret: *mut AggregateOfImpl_6a30,
    inner: *mut InGrammarImpl_PatternNode,
    inner_2: *mut Domain_Flags,
    inner_3: *mut Domain_vector_u16,
) {
    {
        rt::temp!(t_3, InGrammarImpl_PatternNode);
        rt::temp!(t_1, Domain_Flags);
        rt::temp!(t_2, Domain_vector_u16);
        *t_3.p() = InGrammarImpl_PatternNode::new_InGrammarImpl_PatternNode_ref(inner);
        AggregateOfImpl_6a30::ctor_in_place_t(
            ret,
            in_place,
            t_3.live(),
            {
                Domain_Flags::ctor(t_1.p(), inner_2);
                t_1.live()
            },
            {
                Domain_vector_u16::ctor(t_2.p(), inner_3);
                t_2.live()
            },
        );
    }
}

// VariantOf(inner...) combinator creates a `std::variant` domain with elements
// of `inner...` domains.
//
// Example usage:
//
//   VariantOf(InRange(0, 10), Arbitrary<std::string>())
//
// VariantOf<T>(inner...) allows specifying a custom variant type `T`.
//
// Example usage:
//
//   VariantOf<absl::variant<int,std::string>>(InRange(0, 10),
//                                             Arbitrary<std::string>())
//
// `T` can be an instantiation of `std::variant` or any other class that matches
// its API. E.g., `absl::variant`.
pub unsafe fn VariantOf_4f04(
    ret: *mut VariantOfImpl_53a7,
    inner: *mut ElementOfImpl_GenericKind,
    inner_2: *mut InRangeImpl_u32,
) {
    {
        rt::temp!(t_2, ElementOfImpl_GenericKind);
        rt::large_temp!(t_1, InRangeImpl_u32);
        *t_2.p() = ElementOfImpl_GenericKind::new(inner);
        VariantOfImpl_53a7::ctor_in_place_t(ret, in_place, t_2.live(), {
            InRangeImpl_u32::internal_ctor_InRangeImpl_u32_ref_f1f7b(t_1.p(), inner_2);
            t_1.live()
        });
    }
}

pub unsafe fn VariantOf_2066(
    ret: *mut VariantOfImpl_fd79,
    inner: *mut AggregateOfImpl_FunctionType_1_8b68,
    inner_2: *mut AggregateOfImpl_StructType_1_323a,
    inner_3: *mut AggregateOfImpl_ArrayType_1_e6c3,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_FunctionType_1_8b68);
        rt::large_temp!(t_2, AggregateOfImpl_StructType_1_323a);
        rt::large_temp!(t_3, AggregateOfImpl_ArrayType_1_e6c3);
        AggregateOfImpl_FunctionType_1_8b68::internal_ctor_AggregateOfImpl_FunctionType_1_8b68_ref_81e83(
            t_1.p(),
            inner,
        );
        VariantOfImpl_fd79::ctor_in_place_t(
            ret,
            in_place,
            t_1.live(),
            {
                AggregateOfImpl_StructType_1_323a::internal_ctor_AggregateOfImpl_StructType_1_323a_ref_70758(
                    t_2.p(),
                    inner_2,
                );
                t_2.live()
            },
            {
                AggregateOfImpl_ArrayType_1_e6c3::internal_ctor_AggregateOfImpl_ArrayType_1_e6c3_ref_16909(
                    t_3.p(),
                    inner_3,
                );
                t_3.live()
            },
        );
    }
}

pub unsafe fn VariantOf_a795(
    ret: *mut VariantOfImpl_8c94,
    inner: *mut AggregateOfImpl_NumType_1_7ad2,
    inner_2: *mut MapImpl_Lambda_3383,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_NumType_1_7ad2);
        rt::large_temp!(t_2, MapImpl_Lambda_3383);
        AggregateOfImpl_NumType_1_7ad2::internal_ctor_AggregateOfImpl_NumType_1_7ad2_ref_f6408(t_1.p(), inner);
        VariantOfImpl_8c94::ctor_in_place_t(ret, in_place, t_1.live(), {
            MapImpl_Lambda_3383::internal_ctor_MapImpl_Lambda_3383_ref_4bbec(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn VariantOf_35d3(
    ret: *mut VariantOfImpl_8c94,
    inner: *mut AggregateOfImpl_NumType_1_7ad2,
    inner_2: *mut MapImpl_Lambda_3383,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_NumType_1_7ad2);
        rt::large_temp!(t_2, MapImpl_Lambda_3383);
        AggregateOfImpl_NumType_1_7ad2::internal_ctor_AggregateOfImpl_NumType_1_7ad2_ref_f6408(t_1.p(), inner);
        VariantOf_a795(ret, t_1.live(), {
            MapImpl_Lambda_3383::internal_ctor_MapImpl_Lambda_3383_ref_4bbec(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn VariantOf_91ad(
    ret: *mut VariantOfImpl_53a7,
    inner: *mut ElementOfImpl_GenericKind,
    inner_2: *mut InRangeImpl_u32,
) {
    {
        rt::temp!(t_2, ElementOfImpl_GenericKind);
        rt::large_temp!(t_1, InRangeImpl_u32);
        *t_2.p() = ElementOfImpl_GenericKind::new(inner);
        VariantOf_4f04(ret, t_2.live(), {
            InRangeImpl_u32::internal_ctor_InRangeImpl_u32_ref_f1f7b(t_1.p(), inner_2);
            t_1.live()
        });
    }
}

// Map(mapper, inner...) combinator creates a domain that uses the `mapper`
// function to map the values created by the `inner...` domains.
// Example usage:
//
//   Map([](int i) { return 2 * i; }, Arbitrary<int>())
//
// Note: `Map` doesn't support seeds. See `ReversibleMap` if you needs seeds.
pub unsafe fn Map_Lambda_ArbitraryImpl_bool(
    ret: *mut MapImpl_Lambda_ArbitraryImpl_bool,
    mapper: ArbitraryJsonPrimitive_bool_Lambda,
    inner: *mut ArbitraryImpl_bool,
) {
    MapImpl_Lambda_ArbitraryImpl_bool::ctor_Lambda(ret, mapper, &mut rt::scoped(ArbitraryImpl_bool::new(inner)).0);
}

pub unsafe fn Map_Lambda_ArbitraryImpl_f64(
    ret: *mut MapImpl_Lambda_ArbitraryImpl_f64,
    mapper: ArbitraryJsonPrimitive_f64_Lambda,
    inner: *mut ArbitraryImpl_f64,
) {
    MapImpl_Lambda_ArbitraryImpl_f64::ctor_Lambda(ret, mapper, &mut rt::scoped(ArbitraryImpl_f64::new(inner)).0);
}

pub unsafe fn Map_Lambda_ArbitraryImpl_string(
    ret: *mut MapImpl_Lambda_ArbitraryImpl_string,
    mapper: ArbitraryJsonPrimitive_string_Lambda,
    inner: *mut ArbitraryImpl_string,
) {
    {
        rt::large_temp!(t_1, ArbitraryImpl_string);
        MapImpl_Lambda_ArbitraryImpl_string::ctor_Lambda(ret, mapper, {
            ArbitraryImpl_string::internal_ctor_ArbitraryImpl_string_ref_0463f(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn Map_Lambda_4254(
    ret: *mut MapImpl_Lambda_1679,
    mapper: ArbitraryFlags_Lambda_54,
    inner: *mut OneOfImpl_9ab7,
) {
    {
        rt::large_temp!(t_1, OneOfImpl_9ab7);
        MapImpl_Lambda_1679::ctor_Lambda(ret, mapper, {
            OneOfImpl_9ab7::internal_ctor_OneOfImpl_9ab7_ref_9813f(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn internal_no_adl_Map_Lambda_InRangeImpl_i8_Lambda_InRangeImpl_i8_743_e2522(
    ret: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    mapper: ArbitraryBytes_u8_Lambda,
    inner: *mut InRangeImpl_i8,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i8);
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::ctor_Lambda(ret, mapper, {
            InRangeImpl_i8::internal_ctor_InRangeImpl_i8_ref_d4002(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn internal_no_adl_Map_Lambda_InRangeImpl_i8_Lambda_InRangeImpl_i8_743_3d580(
    ret: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    mapper: ArbitraryBytes_u16_Lambda,
    inner: *mut InRangeImpl_i8,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i8);
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::ctor_Lambda(ret, mapper, {
            InRangeImpl_i8::internal_ctor_InRangeImpl_i8_ref_d4002(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn Map_Lambda_af77(
    ret: *mut MapImpl_Lambda_06ff,
    mapper: ArbitraryBytes_u8_Lambda,
    inner: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
) {
    {
        rt::large_temp!(t_1, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8);
        MapImpl_Lambda_06ff::ctor_Lambda(ret, mapper, {
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::internal_ctor_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ref_76211(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn Map_Lambda_a096(
    ret: *mut MapImpl_Lambda_3ac6,
    mapper: ArbitraryBytes_u16_Lambda,
    inner: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
) {
    {
        rt::large_temp!(t_1, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8);
        MapImpl_Lambda_3ac6::ctor_Lambda(ret, mapper, {
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::internal_ctor_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ref_76211(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn Map_Lambda_InRangeImpl_i32(
    ret: *mut MapImpl_Lambda_InRangeImpl_i32,
    mapper: ArbitraryBinopStructure_Lambda,
    inner: *mut InRangeImpl_i32,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i32);
        MapImpl_Lambda_InRangeImpl_i32::ctor_Lambda(ret, mapper, {
            InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn Map_Lambda_67b1(
    ret: *mut MapImpl_Lambda_e246,
    mapper: ExtMulPairwiseTree_Lambda,
    inner: *mut ElementOfImpl_WasmOpcode,
    inner_3: *mut ElementOfImpl_WasmOpcode,
    inner_4: *mut InRangeImpl_u8,
    inner_5: *mut InRangeImpl_u8,
    inner_6: *mut ElementOfImpl_WasmOpcode,
    inner_7: *mut ElementOfImpl_WasmOpcode,
    inner_8: *mut InRangeImpl_u8,
    inner_9: *mut InRangeImpl_u8,
    inner_10: *mut ElementOfImpl_WasmOpcode,
    inner_11: *mut InRangeImpl_u8,
    inner_12: *mut ArbitraryImpl_bool,
    inner_13: *mut ElementOfImpl_WasmOpcode,
    inner_14: *mut ArbitraryImpl_bool,
) {
    {
        rt::temp!(t_6, ElementOfImpl_WasmOpcode);
        rt::temp!(t_7, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_1, InRangeImpl_u8);
        rt::large_temp!(t_2, InRangeImpl_u8);
        rt::temp!(t_8, ElementOfImpl_WasmOpcode);
        rt::temp!(t_9, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_3, InRangeImpl_u8);
        rt::large_temp!(t_4, InRangeImpl_u8);
        rt::temp!(t_10, ElementOfImpl_WasmOpcode);
        rt::large_temp!(t_5, InRangeImpl_u8);
        rt::temp!(t_11, ArbitraryImpl_bool);
        rt::temp!(t_12, ElementOfImpl_WasmOpcode);
        rt::temp!(t_13, ArbitraryImpl_bool);
        MapImpl_Lambda_e246::ctor_Lambda(
            ret,
            mapper,
            {
                *t_6.p() = ElementOfImpl_WasmOpcode::new(inner);
                t_6.live()
            },
            {
                *t_7.p() = ElementOfImpl_WasmOpcode::new(inner_3);
                t_7.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_1.p(), inner_4);
                t_1.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_2.p(), inner_5);
                t_2.live()
            },
            {
                *t_8.p() = ElementOfImpl_WasmOpcode::new(inner_6);
                t_8.live()
            },
            {
                *t_9.p() = ElementOfImpl_WasmOpcode::new(inner_7);
                t_9.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_3.p(), inner_8);
                t_3.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_4.p(), inner_9);
                t_4.live()
            },
            {
                *t_10.p() = ElementOfImpl_WasmOpcode::new(inner_10);
                t_10.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_5.p(), inner_11);
                t_5.live()
            },
            {
                *t_11.p() = ArbitraryImpl_bool::new(inner_12);
                t_11.live()
            },
            {
                *t_12.p() = ElementOfImpl_WasmOpcode::new(inner_13);
                t_12.live()
            },
            {
                *t_13.p() = ArbitraryImpl_bool::new(inner_14);
                t_13.live()
            },
        );
    }
}

pub unsafe fn Map_fn_0f0b(
    ret: *mut MapImpl_fn_9d1d,
    mapper: Option<unsafe fn(*mut Value, *const map_string_Value)>,
    inner: *mut AssociativeContainerOfImpl_map_string_Value_0029,
) {
    {
        rt::large_temp!(t_1, AssociativeContainerOfImpl_map_string_Value_0029);
        MapImpl_fn_9d1d::ctor_fn(ret, mapper, {
            AssociativeContainerOfImpl_map_string_Value_0029::internal_ctor_AssociativeContainerOfImpl_map_string_Value_002_1b603(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn Map_fn_87f1(
    ret: *mut MapImpl_fn_fb3d,
    mapper: Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    inner: *mut SequenceContainerOfImpl_vector_Value_Domain_Value,
) {
    {
        rt::large_temp!(t_1, SequenceContainerOfImpl_vector_Value_Domain_Value);
        MapImpl_fn_fb3d::ctor_fn(ret, mapper, {
            SequenceContainerOfImpl_vector_Value_Domain_Value::internal_ctor_SequenceContainerOfImpl_vector_Value_Domain_Val_d6f69(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn Map_fn_Domain_Value(
    ret: *mut MapImpl_fn_Domain_Value,
    mapper: Option<unsafe fn(*mut string, *const Value)>,
    inner: *mut Domain_Value,
) {
    {
        rt::temp!(t_1, Domain_Value);
        MapImpl_fn_Domain_Value::ctor_fn(ret, mapper, {
            Domain_Value::ctor(t_1.p(), inner);
            t_1.live()
        });
    }
}

// ReversibleMap(mapper, inv_mapper, inner...) combinator creates a domain that
// uses the `mapper` function to map the values created by the `inner...`
// domains, and it uses the `inv_mapper` function to map the domain values back
// into the `inner...` domains. This enables seed support via the `.WithSeeds()`
// methods.
//
// The return type of `inv_mapper` should be `std::optional<std::tuple<T...>>`,
// where `T...` are the input types of `mapper`. Note that `std::tuple` is
// necessary even if `mapper` has a single parameter.
//
// Example:
//
//   ReversibleMap(
//       [](double real, double imag) {
//         return std::complex<double>{real, imag};
//       },
//       [](std::complex<double> z) {
//         return std::optional{std::tuple{z.real(), z.imag()}};
//       },
//       Arbitrary<double>(), Arbitrary<double>())
//
// The function `mapper` doesn't necessarily need to be one-to-one. If it isn't
// and it maps several inner domain tuples to the same value `y`, then
// `inv_mapper` can map `y` back to any of these inner domain tuples.
//
// Example:
//
//   ReversibleMap([](int a, int b) { return std::max(a, b); },
//                 [](int c) {
//                   return std::optional{std::tuple{c, c}};
//                 },
//                 Arbitrary<int>(), Arbitrary<int>())
//
// Importantly, if `inv_mapper` maps `y` to `std::tuple{x...}` and all values
// `x...` are in the respective inner domains, then `mapper` must map `x...` to
// `y`. By slightly abusing the notation, we can write this as
// `mapper(inv_mapper(y)) == y`.
//
// To ensure this property, `inv_mapper` may need to return `std::nullopt`.
//
// Example:
//
//   ReversibleMap(
//       [](int a, int b) {
//         return a > b ? std::pair{a, b} : std::pair{b, a};
//       },
//       [](std::pair<int, int> p) {
//         auto [a, b] = p;
//         return a >= b ? std::optional{std::tuple{a, b}} : std::nullopt;
//       },
//       Arbitrary<int>(), Arbitrary<int>())
//
// In this example, `mapper` always returns a pair `(a, b)` such that `a >= b`.
// Thus, when `a < b`, `inv_mapper` must return `std::nullopt` because there is
// no possible value it could return so that
//
//   `mapper(inv_mapper(std::pair{a, b})) == std::pair{a, b}`.
//
pub unsafe fn ReversibleMap_Lambda_Lambda_ArbitraryImpl_u32(
    ret: *mut ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32,
    mapper: ArbitraryFloat32_Lambda_277,
    inv_mapper: ArbitraryFloat32_Lambda_279,
    inner: *mut ArbitraryImpl_u32,
) {
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32::ctor_Lambda(
        ret,
        mapper,
        inv_mapper,
        &mut rt::scoped(ArbitraryImpl_u32::new_ArbitraryImpl_u32_ref(inner)).0,
    );
}

pub unsafe fn ReversibleMap_Lambda_Lambda_c53e(
    ret: *mut ReversibleMapImpl_Lambda_Lambda_6b8c,
    mapper: ArbitrarySimd_Lambda_651,
    inv_mapper: ArbitrarySimd_Lambda_653,
    inner: *mut AggregateOfImpl_array_i32_4_0_8b08,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_array_i32_4_0_8b08);
        ReversibleMapImpl_Lambda_Lambda_6b8c::ctor_Lambda(ret, mapper, inv_mapper, {
            AggregateOfImpl_array_i32_4_0_8b08::internal_ctor_AggregateOfImpl_array_i32_4_0_8b08_ref_af02d(
                t_1.p(),
                inner,
            );
            t_1.live()
        });
    }
}

// VectorOf(inner) combinator creates a `std::vector` domain with elements of
// the `inner` domain.
//
// Example usage:
//
//   VectorOf(InRange(1, 2021))  // std::vector of years.
//
pub unsafe fn VectorOf_Domain_FuzzBinopOp(ret: *mut SequenceContainerOfImpl_a678, inner: *mut Domain_FuzzBinopOp) {
    {
        rt::temp!(t_1, Domain_FuzzBinopOp);
        Domain_FuzzBinopOp::ctor(t_1.p(), inner);
        ContainerOf_1216(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_Domain_Module(
    ret: *mut SequenceContainerOfImpl_vector_Module_Domain_Module,
    inner: *mut Domain_Module,
) {
    {
        rt::temp!(t_1, Domain_Module);
        Domain_Module::ctor(t_1.p(), inner);
        ContainerOf_vector_Module_Domain_Module(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_4e3b(ret: *mut SequenceContainerOfImpl_cccd, inner: *mut AggregateOfImpl_DriverActionSpec_3f17) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_DriverActionSpec_3f17);
        AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_eb7d8(
            t_1.p(),
            inner,
        );
        ContainerOf_24f2(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_a9e5(
    ret: *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    inner: *mut AggregateOfImpl_EdgeSpec_1_4dbe,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_EdgeSpec_1_4dbe);
        AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_415f0(t_1.p(), inner);
        ContainerOf_vector_EdgeSpec_5e28(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_b75a(ret: *mut SequenceContainerOfImpl_4edc, inner: *mut AggregateOfImpl_SourceModuleSpec_d111) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_SourceModuleSpec_d111);
        AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_d2495(
            t_1.p(),
            inner,
        );
        ContainerOf_98de(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_22e2(
    ret: *mut SequenceContainerOfImpl_vector_StmtSpec_3667,
    inner: *mut AggregateOfImpl_StmtSpec_1_041e,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_StmtSpec_1_041e);
        AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_de6ab(t_1.p(), inner);
        ContainerOf_vector_StmtSpec_b00f(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_6f17(
    ret: *mut SequenceContainerOfImpl_vector_FieldType_ad7d,
    inner: *mut AggregateOfImpl_FieldType_1_661c,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_FieldType_1_661c);
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_99dff(t_1.p(), inner);
        ContainerOf_vector_FieldType_0e6a(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_ArbitraryImpl_u8(
    ret: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    inner: *mut ArbitraryImpl_u8,
) {
    ContainerOf_vector_u8_ArbitraryImpl_u8(ret, &mut rt::scoped(ArbitraryImpl_u8::new_ArbitraryImpl_u8_ref(inner)).0);
}

pub unsafe fn VectorOf_910e(ret: *mut SequenceContainerOfImpl_0fef, inner: *mut ElementOfImpl_SyntheticModuleKind) {
    ContainerOf_3c27(ret, &mut rt::scoped(ElementOfImpl_SyntheticModuleKind::new(inner)).0);
}

pub unsafe fn VectorOf_InRangeImpl_i32(
    ret: *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    inner: *mut InRangeImpl_i32,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i32);
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
        ContainerOf_vector_i32_InRangeImpl_i32(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_7f80(ret: *mut SequenceContainerOfImpl_vector_SubType_db79, inner: *mut MapImpl_Lambda_4042) {
    {
        rt::large_temp!(t_1, MapImpl_Lambda_4042);
        MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_9cd71(t_1.p(), inner);
        ContainerOf_vector_SubType_0c69(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_b376(ret: *mut SequenceContainerOfImpl_vector_ValType_dc8a, inner: *mut MapImpl_Lambda_5faa) {
    {
        rt::large_temp!(t_1, MapImpl_Lambda_5faa);
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_79ced(t_1.p(), inner);
        ContainerOf_vector_ValType_d12a(ret, t_1.live());
    }
}

pub unsafe fn VectorOf_ab0d(ret: *mut SequenceContainerOfImpl_6df2, inner: *mut OneOfImpl_8399) {
    {
        rt::large_temp!(t_1, OneOfImpl_8399);
        OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_11e0f(t_1.p(), inner);
        ContainerOf_2efa(ret, t_1.live());
    }
}

// SetOf(inner) combinator creates a `std::set` domain with elements of the
// `inner` domain.
//
// Example usage:
//
//   SetOf(InRange(1, 2021))
//
pub unsafe fn SetOf_InRangeImpl_i32(
    ret: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    inner: *mut InRangeImpl_i32,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i32);
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
        ContainerOf_set_i32_InRangeImpl_i32(ret, t_1.live());
    }
}

// MapOf(key_domain, value_domain) combinator creates a `std::map` domain with
// keys from the `key_domain` domain, and values from the `value_domain` domain.
//
// Example usage:
//
//   MapOf(InRange(1, 100), Arbitrary<std::string>())
//
pub unsafe fn MapOf_b569(
    ret: *mut AssociativeContainerOfImpl_map_string_Value_0029,
    key_domain: *mut ArbitraryImpl_string,
    value_domain: *mut Domain_Value,
) {
    {
        rt::large_temp!(t_2, ArbitraryImpl_string);
        rt::temp!(t_3, Domain_Value);
        rt::large_temp!(t_1, AggregateOfImpl_22b7);
        PairOf_fa21(
            t_1.p(),
            {
                ArbitraryImpl_string::internal_ctor_ArbitraryImpl_string_ref_0463f(t_2.p(), key_domain);
                t_2.live()
            },
            {
                Domain_Value::ctor(t_3.p(), value_domain);
                t_3.live()
            },
        );
        ContainerOf_map_string_Value_30a9(ret, t_1.live());
    }
}

// ArrayOf(inner...) combinator creates a `std::array` domain with N elements,
// one for each of the N domains of `inner...`. ArrayOf<N>(inner) is an overload
// for the case where a single domain `inner` generates values for all the `N`
// elements in the `std::array`.
//
// Example usage:
//
//   ArrayOf(InRange(1, 2021), InRange(1, 12))
//
// Generates `std::array<int, 2>` instances, where the values might represent
// year and month.
//
//   ArrayOf<3>(InRange(0.0, 1.0))
//
// Generates `std::array<double, 3>` instances, where the values might represent
// corrdinates in a unit cube.
//
pub unsafe fn ArrayOf_Domain_Simd128_5a68(
    ret: *mut AggregateOfImpl_array_Simd128_4_f915,
    inner: *mut Domain_Simd128,
    inner_2: *mut Domain_Simd128,
    inner_3: *mut Domain_Simd128,
    inner_4: *mut Domain_Simd128,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    {
        rt::temp!(t_1, Domain_Simd128);
        rt::temp!(t_2, Domain_Simd128);
        rt::temp!(t_3, Domain_Simd128);
        rt::temp!(t_4, Domain_Simd128);
        Domain_Simd128::ctor(t_1.p(), inner);
        AggregateOfImpl_array_Simd128_4_f915::ctor_in_place_t(
            ret,
            in_place,
            t_1.live(),
            {
                Domain_Simd128::ctor(t_2.p(), inner_2);
                t_2.live()
            },
            {
                Domain_Simd128::ctor(t_3.p(), inner_3);
                t_3.live()
            },
            {
                Domain_Simd128::ctor(t_4.p(), inner_4);
                t_4.live()
            },
        );
    }
}

pub unsafe fn ArrayOf_Domain_Simd128_da66(
    ret: *mut AggregateOfImpl_array_Simd128_3_fe02,
    inner: *mut Domain_Simd128,
    inner_2: *mut Domain_Simd128,
    inner_3: *mut Domain_Simd128,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    {
        rt::temp!(t_1, Domain_Simd128);
        rt::temp!(t_2, Domain_Simd128);
        rt::temp!(t_3, Domain_Simd128);
        Domain_Simd128::ctor(t_1.p(), inner);
        AggregateOfImpl_array_Simd128_3_fe02::ctor_in_place_t(
            ret,
            in_place,
            t_1.live(),
            {
                Domain_Simd128::ctor(t_2.p(), inner_2);
                t_2.live()
            },
            {
                Domain_Simd128::ctor(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn ArrayOf_Domain_Simd128_Domain_Simd128(
    ret: *mut AggregateOfImpl_array_Simd128_2_fa4c,
    inner: *mut Domain_Simd128,
    inner_2: *mut Domain_Simd128,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    {
        rt::temp!(t_1, Domain_Simd128);
        rt::temp!(t_2, Domain_Simd128);
        Domain_Simd128::ctor(t_1.p(), inner);
        AggregateOfImpl_array_Simd128_2_fa4c::ctor_in_place_t(ret, in_place, t_1.live(), {
            Domain_Simd128::ctor(t_2.p(), inner_2);
            t_2.live()
        });
    }
}

pub unsafe fn ArrayOf_5be8(
    ret: *mut AggregateOfImpl_array_i32_4_0_8b08,
    inner: *mut ArbitraryImpl_i32,
    inner_2: *mut ArbitraryImpl_i32,
    inner_3: *mut ArbitraryImpl_i32,
    inner_4: *mut ArbitraryImpl_i32,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    AggregateOfImpl_array_i32_4_0_8b08::ctor_in_place_t(
        ret,
        in_place,
        &mut rt::scoped(ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(inner)).0,
        &mut rt::scoped(ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(inner_2)).0,
        &mut rt::scoped(ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(inner_3)).0,
        &mut rt::scoped(ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(inner_4)).0,
    );
}

pub unsafe fn ArrayOf_InRangeImpl_u8_e709(
    ret: *mut AggregateOfImpl_array_u8_16_0_89f1,
    inner: *mut InRangeImpl_u8,
    inner_2: *mut InRangeImpl_u8,
    inner_3: *mut InRangeImpl_u8,
    inner_4: *mut InRangeImpl_u8,
    inner_5: *mut InRangeImpl_u8,
    inner_6: *mut InRangeImpl_u8,
    inner_7: *mut InRangeImpl_u8,
    inner_8: *mut InRangeImpl_u8,
    inner_9: *mut InRangeImpl_u8,
    inner_10: *mut InRangeImpl_u8,
    inner_11: *mut InRangeImpl_u8,
    inner_12: *mut InRangeImpl_u8,
    inner_13: *mut InRangeImpl_u8,
    inner_14: *mut InRangeImpl_u8,
    inner_15: *mut InRangeImpl_u8,
    inner_16: *mut InRangeImpl_u8,
) {
    // All value_types of inner domains must be the same, though they can have
    // different corpus_types.
    {
        rt::large_temp!(t_1, InRangeImpl_u8);
        rt::large_temp!(t_2, InRangeImpl_u8);
        rt::large_temp!(t_3, InRangeImpl_u8);
        rt::large_temp!(t_4, InRangeImpl_u8);
        rt::large_temp!(t_5, InRangeImpl_u8);
        rt::large_temp!(t_6, InRangeImpl_u8);
        rt::large_temp!(t_7, InRangeImpl_u8);
        rt::large_temp!(t_8, InRangeImpl_u8);
        rt::large_temp!(t_9, InRangeImpl_u8);
        rt::large_temp!(t_10, InRangeImpl_u8);
        rt::large_temp!(t_11, InRangeImpl_u8);
        rt::large_temp!(t_12, InRangeImpl_u8);
        rt::large_temp!(t_13, InRangeImpl_u8);
        rt::large_temp!(t_14, InRangeImpl_u8);
        rt::large_temp!(t_15, InRangeImpl_u8);
        rt::large_temp!(t_16, InRangeImpl_u8);
        InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_1.p(), inner);
        AggregateOfImpl_array_u8_16_0_89f1::ctor_in_place_t(
            ret,
            in_place,
            t_1.live(),
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_2.p(), inner_2);
                t_2.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_3.p(), inner_3);
                t_3.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_4.p(), inner_4);
                t_4.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_5.p(), inner_5);
                t_5.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_6.p(), inner_6);
                t_6.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_7.p(), inner_7);
                t_7.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_8.p(), inner_8);
                t_8.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_9.p(), inner_9);
                t_9.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_10.p(), inner_10);
                t_10.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_11.p(), inner_11);
                t_11.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_12.p(), inner_12);
                t_12.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_13.p(), inner_13);
                t_13.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_14.p(), inner_14);
                t_14.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_15.p(), inner_15);
                t_15.live()
            },
            {
                InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_16.p(), inner_16);
                t_16.live()
            },
        );
    }
}

pub unsafe fn ArrayOf_16_InRangeImpl_u8(ret: *mut AggregateOfImpl_array_u8_16_0_89f1, inner: *const InRangeImpl_u8) {
    // Use the above specialization, passing (copying) `inner` N times.
    internal_ApplyIndex_16_Lambda_Lambda_54_3bc64(ret, ArrayOf_16_InRangeImpl_u8_Lambda { inner });
}

pub unsafe fn ArrayOf_2_Domain_Simd128(ret: *mut AggregateOfImpl_array_Simd128_2_fa4c, inner: *const Domain_Simd128) {
    // Use the above specialization, passing (copying) `inner` N times.
    internal_ApplyIndex_2_Lambda_Lambda_54_1b2e5(ret, ArrayOf_2_Domain_Simd128_Lambda { inner });
}

pub unsafe fn ArrayOf_3_Domain_Simd128(ret: *mut AggregateOfImpl_array_Simd128_3_fe02, inner: *const Domain_Simd128) {
    // Use the above specialization, passing (copying) `inner` N times.
    internal_ApplyIndex_3_Lambda_Lambda_54_64f27(ret, ArrayOf_3_Domain_Simd128_Lambda { inner });
}

pub unsafe fn ArrayOf_4_Domain_Simd128(ret: *mut AggregateOfImpl_array_Simd128_4_f915, inner: *const Domain_Simd128) {
    // Use the above specialization, passing (copying) `inner` N times.
    internal_ApplyIndex_4_Lambda_Lambda_54_fecc0(ret, ArrayOf_4_Domain_Simd128_Lambda { inner });
}

pub unsafe fn ArrayOf_4_ArbitraryImpl_i32(
    ret: *mut AggregateOfImpl_array_i32_4_0_8b08,
    inner: *const ArbitraryImpl_i32,
) {
    // Use the above specialization, passing (copying) `inner` N times.
    internal_ApplyIndex_4_Lambda_Lambda_54_3f9a2(ret, ArrayOf_4_ArbitraryImpl_i32_Lambda { inner });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayOf_16_InRangeImpl_u8_Lambda {
    pub inner: *const InRangeImpl_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayOf_4_ArbitraryImpl_i32_Lambda {
    pub inner: *const ArbitraryImpl_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayOf_3_Domain_Simd128_Lambda {
    pub inner: *const Domain_Simd128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayOf_4_Domain_Simd128_Lambda {
    pub inner: *const Domain_Simd128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayOf_2_Domain_Simd128_Lambda {
    pub inner: *const Domain_Simd128,
}

impl ArrayOf_4_Domain_Simd128_Lambda {
    #[inline]
    pub unsafe fn call_b9a2(
        ret: *mut AggregateOfImpl_array_Simd128_4_f915,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::temp!(t_1, Domain_Simd128);
            rt::temp!(t_2, Domain_Simd128);
            rt::temp!(t_3, Domain_Simd128);
            rt::temp!(t_4, Domain_Simd128);
            Domain_Simd128::ctor(t_1.p(), (*this).inner);
            ArrayOf_Domain_Simd128_5a68(
                ret,
                t_1.live(),
                {
                    Domain_Simd128::ctor(t_2.p(), (*this).inner);
                    t_2.live()
                },
                {
                    Domain_Simd128::ctor(t_3.p(), (*this).inner);
                    t_3.live()
                },
                {
                    Domain_Simd128::ctor(t_4.p(), (*this).inner);
                    t_4.live()
                },
            );
        }
    }
}

impl ArrayOf_3_Domain_Simd128_Lambda {
    #[inline]
    pub unsafe fn call_b118(
        ret: *mut AggregateOfImpl_array_Simd128_3_fe02,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, Domain_Simd128);
            rt::temp!(t_2, Domain_Simd128);
            rt::temp!(t_3, Domain_Simd128);
            Domain_Simd128::ctor(t_1.p(), (*this).inner);
            ArrayOf_Domain_Simd128_da66(
                ret,
                t_1.live(),
                {
                    Domain_Simd128::ctor(t_2.p(), (*this).inner);
                    t_2.live()
                },
                {
                    Domain_Simd128::ctor(t_3.p(), (*this).inner);
                    t_3.live()
                },
            );
        }
    }
}

impl ArrayOf_2_Domain_Simd128_Lambda {
    #[inline]
    pub unsafe fn call_1ea5(
        ret: *mut AggregateOfImpl_array_Simd128_2_fa4c,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, Domain_Simd128);
            rt::temp!(t_2, Domain_Simd128);
            Domain_Simd128::ctor(t_1.p(), (*this).inner);
            ArrayOf_Domain_Simd128_Domain_Simd128(ret, t_1.live(), {
                Domain_Simd128::ctor(t_2.p(), (*this).inner);
                t_2.live()
            });
        }
    }
}

impl ArrayOf_4_ArbitraryImpl_i32_Lambda {
    #[inline]
    pub unsafe fn call_4b2e(
        ret: *mut AggregateOfImpl_array_i32_4_0_8b08,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        {
            rt::large_temp!(t_1, ArbitraryImpl_i32);
            rt::large_temp!(t_2, ArbitraryImpl_i32);
            rt::large_temp!(t_3, ArbitraryImpl_i32);
            rt::large_temp!(t_4, ArbitraryImpl_i32);
            ArbitraryImpl_i32::ctor(t_1.p(), (*this).inner);
            ArrayOf_5be8(
                ret,
                t_1.live(),
                {
                    ArbitraryImpl_i32::ctor(t_2.p(), (*this).inner);
                    t_2.live()
                },
                {
                    ArbitraryImpl_i32::ctor(t_3.p(), (*this).inner);
                    t_3.live()
                },
                {
                    ArbitraryImpl_i32::ctor(t_4.p(), (*this).inner);
                    t_4.live()
                },
            );
        }
    }
}

impl ArrayOf_16_InRangeImpl_u8_Lambda {
    #[inline]
    pub unsafe fn call_e59d(
        ret: *mut AggregateOfImpl_array_u8_16_0_89f1,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
        I_5: integral_constant_usize_4,
        I_6: integral_constant_usize_5,
        I_7: integral_constant_usize_6,
        I_8: integral_constant_usize_7,
        I_9: integral_constant_usize_8,
        I_10: integral_constant_usize_9,
        I_11: integral_constant_usize_10,
        I_12: integral_constant_usize_11,
        I_13: integral_constant_usize_12,
        I_14: integral_constant_usize_13,
        I_15: integral_constant_usize_14,
        I_16: integral_constant_usize_15,
    ) {
        {
            rt::large_temp!(t_1, InRangeImpl_u8);
            rt::large_temp!(t_2, InRangeImpl_u8);
            rt::large_temp!(t_3, InRangeImpl_u8);
            rt::large_temp!(t_4, InRangeImpl_u8);
            rt::large_temp!(t_5, InRangeImpl_u8);
            rt::large_temp!(t_6, InRangeImpl_u8);
            rt::large_temp!(t_7, InRangeImpl_u8);
            rt::large_temp!(t_8, InRangeImpl_u8);
            rt::large_temp!(t_9, InRangeImpl_u8);
            rt::large_temp!(t_10, InRangeImpl_u8);
            rt::large_temp!(t_11, InRangeImpl_u8);
            rt::large_temp!(t_12, InRangeImpl_u8);
            rt::large_temp!(t_13, InRangeImpl_u8);
            rt::large_temp!(t_14, InRangeImpl_u8);
            rt::large_temp!(t_15, InRangeImpl_u8);
            rt::large_temp!(t_16, InRangeImpl_u8);
            InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_1.p(), (*this).inner);
            ArrayOf_InRangeImpl_u8_e709(
                ret,
                t_1.live(),
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_2.p(), (*this).inner);
                    t_2.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_3.p(), (*this).inner);
                    t_3.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_4.p(), (*this).inner);
                    t_4.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_5.p(), (*this).inner);
                    t_5.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_6.p(), (*this).inner);
                    t_6.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_7.p(), (*this).inner);
                    t_7.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_8.p(), (*this).inner);
                    t_8.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_9.p(), (*this).inner);
                    t_9.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_10.p(), (*this).inner);
                    t_10.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_11.p(), (*this).inner);
                    t_11.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_12.p(), (*this).inner);
                    t_12.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_13.p(), (*this).inner);
                    t_13.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_14.p(), (*this).inner);
                    t_14.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_15.p(), (*this).inner);
                    t_15.live()
                },
                {
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_b7501(t_16.p(), (*this).inner);
                    t_16.live()
                },
            );
        }
    }
}

// ConstructorOf<T>(inner...) combinator creates a user-defined type `T` domain
// by passing values from the `inner...` domains to T's constructor.
//
// Example usage:
//
//   class Thing {
//    public:
//     Thing(int a, std::string b);
//   };
//
//   ConstructorOf<Thing>(InRange(0, 5), Arbitrary<std::string>())
//
pub unsafe fn ConstructorOf_FuzzBinopOp_6c6f(
    ret: *mut MapImpl_Lambda_8872,
    inner: *mut InRangeImpl_i32,
    inner_2: *mut InRangeImpl_i32,
    inner_3: *mut MapImpl_Lambda_InRangeImpl_i32,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::large_temp!(t_1, InRangeImpl_i32);
        rt::large_temp!(t_2, InRangeImpl_i32);
        rt::large_temp!(t_3, MapImpl_Lambda_InRangeImpl_i32);
        NamedMap_Lambda_9382(
            ret,
            GetTypeName_FuzzBinopOp(),
            ConstructorOf_FuzzBinopOp_6c6f_Lambda { _empty: 0 },
            {
                InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
                t_1.live()
            },
            {
                InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_2.p(), inner_2);
                t_2.live()
            },
            {
                MapImpl_Lambda_InRangeImpl_i32::internal_ctor_MapImpl_Lambda_InRangeImpl_i32_ref_48ab3(
                    t_3.p(),
                    inner_3,
                );
                t_3.live()
            },
        );
    }
}

pub unsafe fn ConstructorOf_RefType_d3ff(
    ret: *mut MapImpl_Lambda_3383,
    inner: *mut VariantOfImpl_53a7,
    inner_2: *mut ElementOfImpl_SharedFlag,
    inner_3: *mut ElementOfImpl_Nullability,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::large_temp!(t_1, VariantOfImpl_53a7);
        rt::temp!(t_2, ElementOfImpl_SharedFlag);
        rt::temp!(t_3, ElementOfImpl_Nullability);
        NamedMap_Lambda_6c1e(
            ret,
            GetTypeName_RefType(),
            ConstructorOf_RefType_d3ff_Lambda { _empty: 0 },
            {
                VariantOfImpl_53a7::internal_ctor_VariantOfImpl_53a7_ref_32012(t_1.p(), inner);
                t_1.live()
            },
            {
                *t_2.p() = ElementOfImpl_SharedFlag::new(inner_2);
                t_2.live()
            },
            {
                *t_3.p() = ElementOfImpl_Nullability::new(inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn ConstructorOf_SubType_ccc0(
    ret: *mut MapImpl_Lambda_4042,
    inner: *mut VariantOfImpl_fd79,
    inner_2: *mut ArbitraryImpl_bool,
    inner_3: *mut OneOfImpl_bebd,
) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::large_temp!(t_1, VariantOfImpl_fd79);
        rt::temp!(t_3, ArbitraryImpl_bool);
        rt::large_temp!(t_2, OneOfImpl_bebd);
        NamedMap_Lambda_f65c(
            ret,
            GetTypeName_SubType(),
            ConstructorOf_SubType_ccc0_Lambda { _empty: 0 },
            {
                VariantOfImpl_fd79::internal_ctor_VariantOfImpl_fd79_ref_42042(t_1.p(), inner);
                t_1.live()
            },
            {
                *t_3.p() = ArbitraryImpl_bool::new(inner_2);
                t_3.live()
            },
            {
                OneOfImpl_bebd::internal_ctor_OneOfImpl_bebd_ref_5875b(t_2.p(), inner_3);
                t_2.live()
            },
        );
    }
}

pub unsafe fn ConstructorOf_ValType_789e(ret: *mut MapImpl_Lambda_e38c, inner: *mut AggregateOfImpl_NumType_1_7ad2) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::large_temp!(t_1, AggregateOfImpl_NumType_1_7ad2);
        NamedMap_Lambda_1ce7(ret, GetTypeName_ValType(), ConstructorOf_ValType_789e_Lambda { _empty: 0 }, {
            AggregateOfImpl_NumType_1_7ad2::internal_ctor_AggregateOfImpl_NumType_1_7ad2_ref_f6408(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn ConstructorOf_ValType_d1cd(ret: *mut MapImpl_Lambda_5faa, inner: *mut VariantOfImpl_8c94) {
    // TODO(sbenzaquen): Consider using a custom impl instead of Map for better
    // diagnostics.
    {
        rt::large_temp!(t_1, VariantOfImpl_8c94);
        NamedMap_Lambda_4846(ret, GetTypeName_ValType(), ConstructorOf_ValType_d1cd_Lambda { _empty: 0 }, {
            VariantOfImpl_8c94::internal_ctor_VariantOfImpl_8c94_ref_2c6f5(t_1.p(), inner);
            t_1.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOf_FuzzBinopOp_6c6f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOf_RefType_d3ff_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOf_SubType_ccc0_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOf_ValType_789e_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOf_ValType_d1cd_Lambda {
    pub _empty: u8,
}

impl ConstructorOf_ValType_789e_Lambda {
    #[inline]
    pub unsafe fn call_NumType(this: *const Self, args: NumType) -> ValType {
        ValType::new(variant_NumType_RefType::new_NumType_0_0_0_NumType_0_0(args))
    }
}

impl ConstructorOf_FuzzBinopOp_6c6f_Lambda {
    #[inline]
    pub unsafe fn call_i32_i32_bool(this: *const Self, args: i32, args_2: i32, args_3: bool) -> FuzzBinopOp {
        let mut v_1 = rt::room!(FuzzBinopOp);
        v_1.local_lhs = args as u8;
        v_1.local_rhs = args_2 as u8;
        v_1.use_positive_opcode = args_3;
        v_1
    }
}

impl ConstructorOf_RefType_d3ff_Lambda {
    #[inline]
    pub unsafe fn call_7cf8(
        this: *const Self,
        args: variant_GenericKind_u32,
        args_2: SharedFlag,
        args_3: Nullability,
    ) -> RefType {
        RefType::new(args, args_2, args_3)
    }
}

impl ConstructorOf_SubType_ccc0_Lambda {
    #[inline]
    pub unsafe fn call_0dbb(
        ret: *mut SubType,
        this: *const Self,
        args: *mut variant_FunctionType_a37b,
        args_2: *mut bool,
        args_3: *mut u32,
    ) {
        {
            rt::temp!(t_1, variant_FunctionType_a37b);
            variant_FunctionType_a37b::__Cr_ctor_variant_FunctionType_a37b_ref_efe21(t_1.p(), args);
            SubType::ctor_variant_FunctionType_a37b(ret, t_1.live(), *args_2, *args_3);
        }
    }
}

impl ConstructorOf_ValType_d1cd_Lambda {
    #[inline]
    pub unsafe fn call_variant_NumType_RefType(this: *const Self, args: *mut variant_NumType_RefType) -> ValType {
        ValType::new(*args)
    }
}
