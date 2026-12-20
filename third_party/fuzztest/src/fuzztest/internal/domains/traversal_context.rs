// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h

use crate::experimental::fuzztests::modules_fuzztest::DefaultExportKind;
use crate::imports::ctor_i8_ptr_i32_i8_ptr;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_BigO, vector_FuzzBinopOp, vector_JsType, vector_string, vector_u16,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::json::value::Value;
use crate::lib::map::map_string_Value;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::check_op::Check_GTImpl;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::str_format_internal_FormatSpecTemplate_19611;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::lib::variant::variant_i8_ElementOfImplCorpusType;
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_string_view;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::ResourceExhaustedError_string_void;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind, ElementOfImpl_GenericKind, ElementOfImpl_OpKind,
    ElementOfImpl_SyntheticModuleKind, ElementOfImpl_ThenSettleKind, ElementOfImpl_WasmOpcode,
    ElementOfImpl_WrapperKind,
};
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytes_Lambda;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    DomainBuilder_IndirectDomain_Value, DomainBuilder_OwningDomain_Value,
};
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
    ArbitraryImpl, ArbitraryImpl_bool, ArbitraryImpl_f64,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl_Flag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32, SequenceContainerOfImpl,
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::UntypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImpl_SharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::InGrammarImpl_PatternNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_06ff, MapImpl_Lambda_1679, MapImpl_Lambda_3383, MapImpl_Lambda_3ac6, MapImpl_Lambda_4042,
    MapImpl_Lambda_5faa, MapImpl_Lambda_8872, MapImpl_Lambda_ArbitraryImpl_bool, MapImpl_Lambda_ArbitraryImpl_f64,
    MapImpl_Lambda_ArbitraryImpl_string, MapImpl_Lambda_InRangeImpl_i32, MapImpl_Lambda_e246, MapImpl_Lambda_e38c,
    MapImpl_fn_9d1d, MapImpl_fn_Domain_Value, MapImpl_fn_fb3d, ReversibleMapImpl_Lambda_Lambda_6b8c,
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, internal_MapImpl_1f82f,
    internal_MapImpl_Lambda_InRangeImpl_i8_69b67, internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_2538, OneOfImpl_2674, OneOfImpl_8399, OneOfImpl_9a48, OneOfImpl_9ab7, OneOfImpl_9f26,
    OneOfImpl_Domain_Value_48b3, OneOfImpl_Domain_Value_566e, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    OneOfImpl_a0e3, OneOfImpl_bebd,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_8c94, VariantOfImpl_fd79,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    GetTypeName_00ee, GetTypeName_0a8a, GetTypeName_0b2a, GetTypeName_0ff6, GetTypeName_13ad, GetTypeName_13e2,
    GetTypeName_1b0d, GetTypeName_1f41, GetTypeName_22b2, GetTypeName_22df, GetTypeName_2a2e, GetTypeName_2b1b,
    GetTypeName_2f93, GetTypeName_3711, GetTypeName_3766, GetTypeName_3828, GetTypeName_3b7b, GetTypeName_40f7,
    GetTypeName_414c, GetTypeName_4889, GetTypeName_4c19, GetTypeName_4d7a, GetTypeName_4ee3, GetTypeName_50cb,
    GetTypeName_554c, GetTypeName_572e, GetTypeName_590a, GetTypeName_599d, GetTypeName_5c0a, GetTypeName_5e56,
    GetTypeName_6411, GetTypeName_6606, GetTypeName_673f, GetTypeName_6abe, GetTypeName_6b0e, GetTypeName_6f6c,
    GetTypeName_74c9, GetTypeName_74f9, GetTypeName_7c70, GetTypeName_7d29, GetTypeName_8081, GetTypeName_840c,
    GetTypeName_8517, GetTypeName_8f71, GetTypeName_9311, GetTypeName_947d, GetTypeName_978e, GetTypeName_9a74,
    GetTypeName_9aad, GetTypeName_9b97, GetTypeName_9b9d, GetTypeName_9d98, GetTypeName_ArbitraryImpl_bool,
    GetTypeName_ArbitraryImpl_f64, GetTypeName_ArbitraryImpl_i32, GetTypeName_ArbitraryImpl_i8,
    GetTypeName_ArbitraryImpl_u16, GetTypeName_ArbitraryImpl_u32, GetTypeName_ArbitraryImpl_u8,
    GetTypeName_BitFlagCombinationOfImpl_Flag, GetTypeName_Domain_Flags, GetTypeName_Domain_Float32,
    GetTypeName_Domain_FuzzBinopOp, GetTypeName_Domain_FuzzExtMulPairwiseTree, GetTypeName_Domain_Module,
    GetTypeName_Domain_Simd128, GetTypeName_Domain_Value, GetTypeName_Domain_vector_FuzzBinopOp,
    GetTypeName_Domain_vector_u16, GetTypeName_Domain_vector_u8, GetTypeName_ElementOfImpl_DefaultExportKind,
    GetTypeName_ElementOfImpl_DriverActionKind, GetTypeName_ElementOfImpl_EdgeKind,
    GetTypeName_ElementOfImpl_GenericKind, GetTypeName_ElementOfImpl_Nullability, GetTypeName_ElementOfImpl_OpKind,
    GetTypeName_ElementOfImpl_SharedFlag, GetTypeName_ElementOfImpl_ThenSettleKind, GetTypeName_ElementOfImpl_Value,
    GetTypeName_ElementOfImpl_ValueType, GetTypeName_ElementOfImpl_WasmOpcode, GetTypeName_ElementOfImpl_WrapperKind,
    GetTypeName_ElementOfImpl_bool, GetTypeName_ElementOfImpl_i32, GetTypeName_ElementOfImpl_i8,
    GetTypeName_ElementOfImpl_u32, GetTypeName_ElementOfImpl_vector_u16, GetTypeName_ElementOfImpl_vector_u8,
    GetTypeName_FilterImpl_Flags, GetTypeName_FilterImpl_vector_FuzzBinopOp, GetTypeName_InGrammarImpl_PatternNode,
    GetTypeName_InRangeImpl_i32, GetTypeName_InRangeImpl_i8, GetTypeName_InRangeImpl_u32, GetTypeName_InRangeImpl_u8,
    GetTypeName_InRegexpImpl, GetTypeName_IndirectDomain_Value, GetTypeName_MapImpl_Lambda_ArbitraryImpl_f64,
    GetTypeName_MapImpl_Lambda_InRangeImpl_i32, GetTypeName_MapImpl_fn_Domain_Value, GetTypeName_OwningDomain_Value,
    GetTypeName_UntypedDomainConcept, GetTypeName_a144, GetTypeName_a4a2, GetTypeName_a618, GetTypeName_a8c4,
    GetTypeName_a996, GetTypeName_aca0, GetTypeName_ad32, GetTypeName_b0e5, GetTypeName_b1a4, GetTypeName_b217,
    GetTypeName_b710, GetTypeName_baf9, GetTypeName_bc18, GetTypeName_bd72, GetTypeName_bf56, GetTypeName_c117,
    GetTypeName_c29a, GetTypeName_c9f3, GetTypeName_ce2d, GetTypeName_cf9c, GetTypeName_d407, GetTypeName_d476,
    GetTypeName_d6c6, GetTypeName_dc59, GetTypeName_ddab, GetTypeName_dee8, GetTypeName_e239, GetTypeName_e2c7,
    GetTypeName_e473, GetTypeName_e534, GetTypeName_e681, GetTypeName_ed42, GetTypeName_f495, GetTypeName_f5dc,
    GetTypeName_f8e1, GetTypeName_f9cb, GetTypeName_f9e3, GetTypeName_fc50,
    type_support_internal_GetTypeName_111_57439, type_support_internal_GetTypeName_111_79c3f,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalState {
    /// The maximum node depth during domain initialization and mutation.
    pub depth_budget: i32,
    /// The maximum number of added nodes during domain initialization.
    pub init_budget: i32,
    pub status: Status,
    pub error_trace: vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext<DomainType> {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
    pub _of: std::marker::PhantomData<DomainType>,
}

pub type TraversalContext_Domain_Flags = TraversalContext<Domain<Flags<i32>>>;

pub type TraversalContext_377a = TraversalContext<AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>;

pub type TraversalContext_ElementOfImpl_bool = TraversalContext<ElementOfImpl<bool, vector_bool>>;

pub type TraversalContext_ElementOfImpl_u32 = TraversalContext<ElementOfImpl<u32, vector_BigO>>;

pub type TraversalContext_ElementOfImpl_DefaultExportKind =
    TraversalContext<ElementOfImpl<DefaultExportKind, vector_JsType>>;

pub type TraversalContext_FilterImpl_Flags = TraversalContext<FilterImpl<Flags<i32>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_PassthroughTag<DomainType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<DomainType>,
}

pub type TraversalContext_377a_PassthroughTag =
    TraversalContext_PassthroughTag<AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>;

pub type TraversalContext_ElementOfImpl_bool_PassthroughTag =
    TraversalContext_PassthroughTag<ElementOfImpl<bool, vector_bool>>;

pub type TraversalContext_ElementOfImpl_u32_PassthroughTag =
    TraversalContext_PassthroughTag<ElementOfImpl<u32, vector_BigO>>;

pub type TraversalContext_ElementOfImpl_DefaultExportKind_PassthroughTag =
    TraversalContext_PassthroughTag<ElementOfImpl<DefaultExportKind, vector_JsType>>;

pub type TraversalContext_FilterImpl_Flags_PassthroughTag = TraversalContext_PassthroughTag<FilterImpl<Flags<i32>>>;

impl<DomainType: Copy> TraversalContext<DomainType> {
    #[inline]
    pub unsafe fn new_TraversalState_ref(
        state: *mut TraversalState,
        p2: TraversalContext_PassthroughTag<DomainType>,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const TraversalContext<OtherDomain>) -> Self {
        let mut this = Self {
            state_: TraversalContext::<OtherDomain>::state(other),
            enter_ok_: false,
            entered_: false,
            _of: std::marker::PhantomData,
        };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }

    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }

    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                (*(*this).state_).depth_budget,
                i32::MIN,
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    absl_log_internal_check_op_result,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext<Domain<Value>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e36e5(this: *mut Self) { Self::domain_implementor_Exit_d619b(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_d619b(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_Value(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<vector_JsType>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c121f(this: *mut Self) { Self::domain_implementor_Exit_14dc0(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_14dc0(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_vector_u8(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<vector_u16>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_600e6(this: *mut Self) { Self::domain_implementor_Exit_8e854(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_8e854(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_vector_u16(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<vector_FuzzBinopOp>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0dc96(this: *mut Self) { Self::domain_implementor_Exit_20b9d(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_20b9d(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_vector_FuzzBinopOp(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d57e2(this: *mut Self) { Self::domain_implementor_Exit_4c40a(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_4c40a(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_Flags(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<Float32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0c1d4(this: *mut Self) { Self::domain_implementor_Exit_4b764(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_4b764(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_Float32(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<Simd128>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_7ee2e(this: *mut Self) { Self::domain_implementor_Exit_2d2ef(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_2d2ef(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_Simd128(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<FuzzBinopOp>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0d262(this: *mut Self) { Self::domain_implementor_Exit_b7994(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_b7994(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_FuzzBinopOp(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<FuzzExtMulPairwiseTree>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_3b16c(this: *mut Self) { Self::domain_implementor_Exit_7c15d(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_7c15d(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_FuzzExtMulPairwiseTree(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<Module>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_697e6(this: *mut Self) { Self::domain_implementor_Exit_188e2(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_188e2(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_Module(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<DomainBuilder_IndirectDomain_Value> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_954fc(this: *mut Self) { Self::domain_implementor_Exit_8ee08(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_8ee08(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_IndirectDomain_Value(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<DomainBuilder_OwningDomain_Value> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8dbcc(this: *mut Self) { Self::domain_implementor_Exit_23a54(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_23a54(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_OwningDomain_Value(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_array_i32_4_0_8b08> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0f6b5(this: *mut Self) { Self::domain_implementor_Exit_45073(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_45073(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_b217(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_array_u8_16_0_89f1> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f11ac(this: *mut Self) { Self::domain_implementor_Exit_2011b(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_2011b(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_9a74(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_array_Simd128_2_fa4c> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_2b0d5(this: *mut Self) { Self::domain_implementor_Exit_f102a(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_f102a(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_f9cb(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_array_Simd128_3_fe02> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c94c4(this: *mut Self) { Self::domain_implementor_Exit_f8d1b(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_f8d1b(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_2a2e(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_array_Simd128_4_f915> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5dc6a(this: *mut Self) { Self::domain_implementor_Exit_11bad(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_11bad(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_7c70(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_22b7> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_1377a(this: *mut Self) { Self::domain_implementor_Exit_e10a6(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_e10a6(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_dee8(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_a415> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_77c75(this: *mut Self) { Self::domain_implementor_Exit_ef339(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_ef339(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_f8e1(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_daa3> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_3a67a(this: *mut Self) { Self::domain_implementor_Exit_37324(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_37324(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_3828(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_tuple_i32_0_InRangeImpl_i32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_00ddf(this: *mut Self) { Self::domain_implementor_Exit_a5a10(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_a5a10(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_947d(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_0eec> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e1790(this: *mut Self) { Self::domain_implementor_Exit_6dc78(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_6dc78(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_a8c4(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_0700> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_4663b(this: *mut Self) { Self::domain_implementor_Exit_b2e4d(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_b2e4d(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_d6c6(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_ef16> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_a4452(this: *mut Self) { Self::domain_implementor_Exit_5db9a(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_5db9a(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_a144(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_fd18> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_9fe23(this: *mut Self) { Self::domain_implementor_Exit_dd189(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_dd189(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_b710(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_6a30> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_79377(this: *mut Self) { Self::domain_implementor_Exit_c2ff1(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_c2ff1(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_6f6c(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_tuple_string_0_cf4a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ae2ba(this: *mut Self) { Self::domain_implementor_Exit_d9aa5(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_d9aa5(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_3b7b(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_tuple_string_0_4be0> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_2a918(this: *mut Self) { Self::domain_implementor_Exit_8df88(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_8df88(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_8f71(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_85b5> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_864a7(this: *mut Self) { Self::domain_implementor_Exit_44625(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_44625(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_599d(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_0512> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_166b4(this: *mut Self) { Self::domain_implementor_Exit_d72b5(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_d72b5(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_f9e3(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_c116> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ae727(this: *mut Self) { Self::domain_implementor_Exit_46570(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_46570(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_ddab(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_a0e1> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ee826(this: *mut Self) { Self::domain_implementor_Exit_e1616(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_e1616(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_40f7(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_fdc7> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f107e(this: *mut Self) { Self::domain_implementor_Exit_3f3a1(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_3f3a1(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_9b97(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_501d> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_1058f(this: *mut Self) { Self::domain_implementor_Exit_20683(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_20683(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_3711(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_860a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_74df7(this: *mut Self) { Self::domain_implementor_Exit_59543(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_59543(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_a618(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_aa58> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_2e9fc(this: *mut Self) { Self::domain_implementor_Exit_41afb(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_41afb(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_bc18(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_0be6> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c180c(this: *mut Self) { Self::domain_implementor_Exit_3f3dc(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_3f3dc(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_6606(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_DriverActionSpec_3f17> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_69b70(this: *mut Self) { Self::domain_implementor_Exit_1c0c2(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_1c0c2(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_b1a4(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_EdgeSpec_1_4dbe> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5da46(this: *mut Self) { Self::domain_implementor_Exit_d69ba(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_d69ba(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_554c(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_ModuleGraphSpec_b23a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_018cb(this: *mut Self) { Self::domain_implementor_Exit_35ff6(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_35ff6(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_0b2a(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_SourceModuleSpec_d111> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f4ff2(this: *mut Self) { Self::domain_implementor_Exit_8268b(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_8268b(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_e534(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_StmtSpec_1_041e> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_fe793(this: *mut Self) { Self::domain_implementor_Exit_6a833(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_6a833(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_2f93(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_ThenExportSpec_1_e32b> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_2be47(this: *mut Self) { Self::domain_implementor_Exit_b6abb(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_b6abb(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_22df(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_ArrayType_1_e6c3> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_16ef0(this: *mut Self) { Self::domain_implementor_Exit_fbf97(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_fbf97(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_5c0a(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_FieldType_1_661c> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_17fdd(this: *mut Self) { Self::domain_implementor_Exit_513c6(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_513c6(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_9b9d(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_FunctionType_1_8b68> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e1a6e(this: *mut Self) { Self::domain_implementor_Exit_1ce82(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_1ce82(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_e2c7(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_Module_1_7774> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_68a59(this: *mut Self) { Self::domain_implementor_Exit_a347a(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_a347a(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_4889(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_NumType_1_7ad2> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_14fd1(this: *mut Self) { Self::domain_implementor_Exit_73617(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_73617(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_6411(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_RecursionGroup_1_5817> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_1c643(this: *mut Self) { Self::domain_implementor_Exit_ae6fd(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_ae6fd(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_74f9(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImpl_StructType_1_323a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f3487(this: *mut Self) { Self::domain_implementor_Exit_9e9ae(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_9e9ae(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_fc50(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl_bool> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_3263e(this: *mut Self) { Self::domain_implementor_Exit_43333(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_43333(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ArbitraryImpl_bool(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<i8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0f0d6(this: *mut Self) { Self::domain_implementor_Exit_6c527(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_6c527(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ArbitraryImpl_i8(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl_f64> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_53884(this: *mut Self) { Self::domain_implementor_Exit_b4aec(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_b4aec(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ArbitraryImpl_f64(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<i32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6a436(this: *mut Self) { Self::domain_implementor_Exit_b6bc4(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_b6bc4(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ArbitraryImpl_i32(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<u8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_73908(this: *mut Self) { Self::domain_implementor_Exit_cb22f(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_cb22f(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ArbitraryImpl_u8(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<u32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c4018(this: *mut Self) { Self::domain_implementor_Exit_9b349(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_9b349(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ArbitraryImpl_u32(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<u16>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_b5797(this: *mut Self) { Self::domain_implementor_Exit_2b178(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_2b178(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ArbitraryImpl_u16(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_377a {
    #[inline]
    pub unsafe fn domain_implementor_dtor_1aaf6(this: *mut Self) { Self::domain_implementor_Exit_395a9(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_395a9(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_c9f3(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<AssociativeContainerOfImpl_set_i32_InRangeImpl_i32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_da047(this: *mut Self) { Self::domain_implementor_Exit_3865a(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_3865a(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_4ee3(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<BitFlagCombinationOfImpl_Flag> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_17706(this: *mut Self) { Self::domain_implementor_Exit_d7619(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_d7619(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_BitFlagCombinationOfImpl_Flag(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<Value>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_99efb(this: *mut Self) { Self::domain_implementor_Exit_fbf46(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_fbf46(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_Value(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn domain_implementor_dtor_acade(this: *mut Self) { Self::domain_implementor_Exit_ef43d(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_ef43d(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_bool(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<i8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_711dc(this: *mut Self) { Self::domain_implementor_Exit_b03fa(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_b03fa(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_i8(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<i32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6fa25(this: *mut Self) { Self::domain_implementor_Exit_c7c11(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_c7c11(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_i32(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<vector_JsType>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_80ee4(this: *mut Self) { Self::domain_implementor_Exit_fc3b6(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_fc3b6(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_vector_u8(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<vector_u16>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8129e(this: *mut Self) { Self::domain_implementor_Exit_6211c(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_6211c(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_vector_u16(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e2967(this: *mut Self) { Self::domain_implementor_Exit_826ae(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_826ae(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_u32(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn domain_implementor_dtor_a7acc(this: *mut Self) { Self::domain_implementor_Exit_0d1ec(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_0d1ec(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_DefaultExportKind(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl_DriverActionKind> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_04004(this: *mut Self) { Self::domain_implementor_Exit_1d5e6(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_1d5e6(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_DriverActionKind(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl_EdgeKind> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_60183(this: *mut Self) { Self::domain_implementor_Exit_07fe6(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_07fe6(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_EdgeKind(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl_OpKind> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_969a1(this: *mut Self) { Self::domain_implementor_Exit_69276(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_69276(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_OpKind(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl_SyntheticModuleKind> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_06025(this: *mut Self) { Self::domain_implementor_Exit_60bcb(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_60bcb(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_bf56(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl_ThenSettleKind> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_03ef9(this: *mut Self) { Self::domain_implementor_Exit_5092f(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_5092f(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_ThenSettleKind(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl_WrapperKind> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8241f(this: *mut Self) { Self::domain_implementor_Exit_11016(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_11016(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_WrapperKind(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl_SharedFlag> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_bbc05(this: *mut Self) { Self::domain_implementor_Exit_87b73(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_87b73(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_SharedFlag(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<FuzzExtMulPairwiseTree>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_10ae4(this: *mut Self) { Self::domain_implementor_Exit_8e90a(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_8e90a(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_a996(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl_GenericKind> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8eb70(this: *mut Self) { Self::domain_implementor_Exit_bc72e(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_bc72e(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_GenericKind(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<Nullability>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ff0c6(this: *mut Self) { Self::domain_implementor_Exit_a5826(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_a5826(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_Nullability(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<ValueType>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f7444(this: *mut Self) { Self::domain_implementor_Exit_91f59(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_91f59(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_ValueType(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl_WasmOpcode> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_fec32(this: *mut Self) { Self::domain_implementor_Exit_01f4c(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_01f4c(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_WasmOpcode(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<FilterImpl<vector_FuzzBinopOp>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f06a3(this: *mut Self) { Self::domain_implementor_Exit_fc757(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_fc757(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_FilterImpl_vector_FuzzBinopOp(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_FilterImpl_Flags {
    #[inline]
    pub unsafe fn domain_implementor_dtor_4f835(this: *mut Self) { Self::domain_implementor_Exit_9b262(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_9b262(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_FilterImpl_Flags(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<InRangeImpl<i8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_029a8(this: *mut Self) { Self::domain_implementor_Exit_882ed(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_882ed(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_InRangeImpl_i8(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<InRangeImpl<i32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_23761(this: *mut Self) { Self::domain_implementor_Exit_89bc2(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_89bc2(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_InRangeImpl_i32(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_9dfaa(this: *mut Self) { Self::domain_implementor_Exit_9cc9b(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_9cc9b(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_InRangeImpl_u8(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<InRangeImpl<u32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_09ac4(this: *mut Self) { Self::domain_implementor_Exit_fbd3f(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_fbd3f(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_InRangeImpl_u32(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<InRegexpImpl> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8d43f(this: *mut Self) { Self::domain_implementor_Exit_81f2c(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_81f2c(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_InRegexpImpl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_ArbitraryImpl_bool> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_7c100(this: *mut Self) { Self::domain_implementor_Exit_ac27f(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_ac27f(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_d407(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_ArbitraryImpl_f64> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_b2c1f(this: *mut Self) { Self::domain_implementor_Exit_2bedb(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_2bedb(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_MapImpl_Lambda_ArbitraryImpl_f64(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_ArbitraryImpl_string> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6d02d(this: *mut Self) { Self::domain_implementor_Exit_e46f1(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_e46f1(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_baf9(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_1679> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_dd16f(this: *mut Self) { Self::domain_implementor_Exit_5f1a2(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_5f1a2(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_6abe(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl<T: Copy>
    TraversalContext<
        internal_MapImpl_1f82f<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>, T, i8, __Cr_vector_a38e9<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn domain_implementor_dtor_c927b(this: *mut Self) { Self::domain_implementor_Exit_3d8fd(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_3d8fd(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        type_support_internal_GetTypeName_111_57439(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl<T: Copy>
    TraversalContext<
        internal_MapImpl_1f82f<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            T,
            variant_i8_ElementOfImplCorpusType,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn domain_implementor_dtor_4c77d(this: *mut Self) { Self::domain_implementor_Exit_cb3a9(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_cb3a9(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        type_support_internal_GetTypeName_111_79c3f(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_InRangeImpl_i32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_3e5f1(this: *mut Self) { Self::domain_implementor_Exit_8dd74(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_8dd74(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_MapImpl_Lambda_InRangeImpl_i32(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_e246> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ce183(this: *mut Self) { Self::domain_implementor_Exit_39848(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_39848(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_9d98(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_e38c> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_edd9a(this: *mut Self) { Self::domain_implementor_Exit_22a68(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_22a68(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_6b0e(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_8872> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d9f5c(this: *mut Self) { Self::domain_implementor_Exit_daa5c(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_daa5c(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_5e56(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_3383> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6c50f(this: *mut Self) { Self::domain_implementor_Exit_6afcb(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_6afcb(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_f5dc(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_4042> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_470fc(this: *mut Self) { Self::domain_implementor_Exit_24fe5(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_24fe5(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_e239(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_Lambda_5faa> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ea285(this: *mut Self) { Self::domain_implementor_Exit_710c8(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_710c8(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_c29a(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_fn_9d1d> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_7dc25(this: *mut Self) { Self::domain_implementor_Exit_5bfc9(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_5bfc9(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_1f41(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_fn_fb3d> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_16377(this: *mut Self) { Self::domain_implementor_Exit_3e0b5(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_3e0b5(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_978e(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImpl_fn_Domain_Value> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_cb5a1(this: *mut Self) { Self::domain_implementor_Exit_66c73(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_66c73(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_MapImpl_fn_Domain_Value(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_Domain_Value_566e> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_3a9ca(this: *mut Self) { Self::domain_implementor_Exit_1b9ae(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_1b9ae(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_8517(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_Domain_Value_48b3> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_899cc(this: *mut Self) { Self::domain_implementor_Exit_fcffb(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_fcffb(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_1b0d(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_8399> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e9869(this: *mut Self) { Self::domain_implementor_Exit_cd7bf(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_cd7bf(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_22b2(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_9ab7> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ac5c6(this: *mut Self) { Self::domain_implementor_Exit_49eaa(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_49eaa(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_aca0(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_2538> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_7bb45(this: *mut Self) { Self::domain_implementor_Exit_4e4c6(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_4e4c6(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_f495(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_9a48> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_65770(this: *mut Self) { Self::domain_implementor_Exit_9828d(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_9828d(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_9aad(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_2674> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_11a83(this: *mut Self) { Self::domain_implementor_Exit_47464(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_47464(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_13e2(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_bebd> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d710a(this: *mut Self) { Self::domain_implementor_Exit_24701(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_24701(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_840c(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_9f26> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_1ddbd(this: *mut Self) { Self::domain_implementor_Exit_07489(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_07489(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_bd72(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5482d(this: *mut Self) { Self::domain_implementor_Exit_578f7(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_578f7(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_572e(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImpl_a0e3> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f2a43(this: *mut Self) { Self::domain_implementor_Exit_11576(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_11576(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_c117(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d18ba(this: *mut Self) { Self::domain_implementor_Exit_0588f(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_0588f(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_00ee(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<ReversibleMapImpl_Lambda_Lambda_6b8c> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d8137(this: *mut Self) { Self::domain_implementor_Exit_a588d(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_a588d(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_4c19(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_7d89c(this: *mut Self) { Self::domain_implementor_Exit_46c0c(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_5344e(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_ce2d();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_46c0c(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_ce2d(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_adf93(this: *mut Self) { Self::domain_implementor_Exit_1b3ff(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_0dcfb(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_cf9c();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_1b3ff(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_cf9c(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_03922(this: *mut Self) { Self::domain_implementor_Exit_c5d4a(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_3f616(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_dc59();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_c5d4a(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_dc59(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_4199e(this: *mut Self) { Self::domain_implementor_Exit_cdaba(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_87779(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_0a8a();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_cdaba(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_0a8a(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_67175(this: *mut Self) { Self::domain_implementor_Exit_007d3(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_c94f6(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_a4a2();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_007d3(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_a4a2(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_u8_7bbb> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_35dc4(this: *mut Self) { Self::domain_implementor_Exit_2dac9(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_fcdc0(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_13ad();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_2dac9(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_13ad(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_u8_8317> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d1803(this: *mut Self) { Self::domain_implementor_Exit_2f1cc(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_aeab8(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_e473();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_2f1cc(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_e473(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_55c00(this: *mut Self) { Self::domain_implementor_Exit_59034(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_aadc5(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_414c();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_59034(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_414c(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_u16_fd77> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_14b72(this: *mut Self) { Self::domain_implementor_Exit_2165a(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_227f3(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_673f();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_2165a(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_673f(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_u16_fa3a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6bb19(this: *mut Self) { Self::domain_implementor_Exit_b7ad9(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_dde4e(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_e681();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_b7ad9(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_e681(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_cccd> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_70c59(this: *mut Self) { Self::domain_implementor_Exit_1df96(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_dce73(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_74c9();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_1df96(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_74c9(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_81e1c(this: *mut Self) { Self::domain_implementor_Exit_38473(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_e020e(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_ed42();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_38473(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_ed42(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_4edc> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_95a29(this: *mut Self) { Self::domain_implementor_Exit_44c3c(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_30e87(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_8081();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_44c3c(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_8081(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_eab17(this: *mut Self) { Self::domain_implementor_Exit_4a7fe(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_62cfa(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_4d7a();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_4a7fe(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_4d7a(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_0fef> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_89bbd(this: *mut Self) { Self::domain_implementor_Exit_574b5(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_bfef8(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_2b1b();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_574b5(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_2b1b(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_a678> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_999a0(this: *mut Self) { Self::domain_implementor_Exit_3ed7f(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_decc0(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_ad32();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_3ed7f(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_ad32(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_44f95(this: *mut Self) { Self::domain_implementor_Exit_0352d(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_286d0(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_b0e5();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_0352d(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_b0e5(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_a4447(this: *mut Self) { Self::domain_implementor_Exit_81a21(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_07b21(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_d476();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_81a21(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_d476(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_6df2> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e3b58(this: *mut Self) { Self::domain_implementor_Exit_1a07b(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_a2086(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_3766();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_1a07b(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_3766(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_SubType_db79> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_65a49(this: *mut Self) { Self::domain_implementor_Exit_e347f(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_0b2cf(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_50cb();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_e347f(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_50cb(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_af20b(this: *mut Self) { Self::domain_implementor_Exit_a047e(this); }

    #[inline]
    pub unsafe fn domain_implementor_FailWithBudgetExceeded_03559(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524292>);
                let mut t_4 = rt::room!(basic_string_view<i8, char_traits_i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = str_format_internal_FormatSpecTemplate_19611::<524292>::new(
                                        c"Traversal budget exceeded at %s".as_ptr(),
                                    );
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_9311();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn domain_implementor_Exit_a047e(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_9311(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<UntypedDomainConcept> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d02cb(this: *mut Self) { Self::domain_implementor_Exit_a1811(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_a1811(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_UntypedDomainConcept(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<VariantOfImpl_53a7> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0837f(this: *mut Self) { Self::domain_implementor_Exit_d74ae(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_d74ae(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_0ff6(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<VariantOfImpl_fd79> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5ba27(this: *mut Self) { Self::domain_implementor_Exit_5aa55(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_5aa55(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_7d29(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<VariantOfImpl_8c94> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_604c7(this: *mut Self) { Self::domain_implementor_Exit_cae5d(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_cae5d(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(t_1.p(), GetTypeName_590a(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext<InGrammarImpl_PatternNode> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_96708(this: *mut Self) { Self::domain_implementor_Exit_79799(this); }

    #[inline]
    pub unsafe fn domain_implementor_Exit_79799(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_InGrammarImpl_PatternNode(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> TraversalContext<SequenceContainerOfImpl<T, U, V, W, X>> {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext<DomainType> {
    pub base: TraversalContext<DomainType>,
    pub _of: std::marker::PhantomData<DomainType>,
}

impl rt::Destroy for InitTraversalContext<Domain<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<Domain<Value>>) {
        InitTraversalContext::<Domain<Value>>::domain_implementor_dtor_1e29d(this)
    }
}

impl<DomainType: Copy> InitTraversalContext<DomainType> {
    #[inline]
    pub unsafe fn new_TraversalState_ref(
        p1: *mut TraversalState,
        p2: TraversalContext_PassthroughTag<DomainType>,
    ) -> Self {
        Self { base: TraversalContext::<DomainType>::new_TraversalState_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Passthrough<OtherDomain: Copy>(ret: *mut Self, other: *const InitTraversalContext<OtherDomain>) {
        *ret = Self::new_TraversalState_ref(
            TraversalContext::<OtherDomain>::state(other as *const TraversalContext<OtherDomain>),
            TraversalContext_PassthroughTag::<DomainType> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const InitTraversalContext<OtherDomain>) -> Self {
        let mut this = Self {
            base: TraversalContext::<DomainType>::new::<OtherDomain>(other as *const TraversalContext<OtherDomain>),
            _of: std::marker::PhantomData,
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext<Domain<Value>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_1e29d(this: *mut Self) {
        TraversalContext::<Domain<Value>>::domain_implementor_dtor_e36e5(this as *mut TraversalContext<Domain<Value>>);
    }
}

impl rt::Destroy for InitTraversalContext<Domain<vector_JsType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<Domain<vector_JsType>>) {
        InitTraversalContext::<Domain<vector_JsType>>::domain_implementor_dtor_ac106(this)
    }
}

impl InitTraversalContext<Domain<vector_JsType>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ac106(this: *mut Self) {
        TraversalContext::<Domain<vector_JsType>>::domain_implementor_dtor_c121f(
            this as *mut TraversalContext<Domain<vector_JsType>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<Domain<vector_u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<Domain<vector_u16>>) {
        InitTraversalContext::<Domain<vector_u16>>::domain_implementor_dtor_183a3(this)
    }
}

impl InitTraversalContext<Domain<vector_u16>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_183a3(this: *mut Self) {
        TraversalContext::<Domain<vector_u16>>::domain_implementor_dtor_600e6(
            this as *mut TraversalContext<Domain<vector_u16>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<Domain<vector_FuzzBinopOp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<Domain<vector_FuzzBinopOp>>) {
        InitTraversalContext::<Domain<vector_FuzzBinopOp>>::domain_implementor_dtor_0959c(this)
    }
}

impl InitTraversalContext<Domain<vector_FuzzBinopOp>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0959c(this: *mut Self) {
        TraversalContext::<Domain<vector_FuzzBinopOp>>::domain_implementor_dtor_0dc96(
            this as *mut TraversalContext<Domain<vector_FuzzBinopOp>>,
        );
    }
}

pub type InitTraversalContext_Domain_Flags = InitTraversalContext<Domain<Flags<i32>>>;

impl rt::Destroy for InitTraversalContext_Domain_Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_Flags) {
        InitTraversalContext_Domain_Flags::domain_implementor_dtor_5d424(this)
    }
}

impl InitTraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5d424(this: *mut Self) {
        TraversalContext_Domain_Flags::domain_implementor_dtor_d57e2(this as *mut TraversalContext_Domain_Flags);
    }
}

impl rt::Destroy for InitTraversalContext<Domain<Float32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<Domain<Float32>>) {
        InitTraversalContext::<Domain<Float32>>::domain_implementor_dtor_18ae6(this)
    }
}

impl InitTraversalContext<Domain<Float32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_18ae6(this: *mut Self) {
        TraversalContext::<Domain<Float32>>::domain_implementor_dtor_0c1d4(
            this as *mut TraversalContext<Domain<Float32>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<Domain<Simd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<Domain<Simd128>>) {
        InitTraversalContext::<Domain<Simd128>>::domain_implementor_dtor_73cc9(this)
    }
}

impl InitTraversalContext<Domain<Simd128>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_73cc9(this: *mut Self) {
        TraversalContext::<Domain<Simd128>>::domain_implementor_dtor_7ee2e(
            this as *mut TraversalContext<Domain<Simd128>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<Domain<FuzzBinopOp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<Domain<FuzzBinopOp>>) {
        InitTraversalContext::<Domain<FuzzBinopOp>>::domain_implementor_dtor_606f5(this)
    }
}

impl InitTraversalContext<Domain<FuzzBinopOp>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_606f5(this: *mut Self) {
        TraversalContext::<Domain<FuzzBinopOp>>::domain_implementor_dtor_0d262(
            this as *mut TraversalContext<Domain<FuzzBinopOp>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<Domain<FuzzExtMulPairwiseTree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<Domain<FuzzExtMulPairwiseTree>>) {
        InitTraversalContext::<Domain<FuzzExtMulPairwiseTree>>::domain_implementor_dtor_77168(this)
    }
}

impl InitTraversalContext<Domain<FuzzExtMulPairwiseTree>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_77168(this: *mut Self) {
        TraversalContext::<Domain<FuzzExtMulPairwiseTree>>::domain_implementor_dtor_3b16c(
            this as *mut TraversalContext<Domain<FuzzExtMulPairwiseTree>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<Domain<Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<Domain<Module>>) {
        InitTraversalContext::<Domain<Module>>::domain_implementor_dtor_3068c(this)
    }
}

impl InitTraversalContext<Domain<Module>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_3068c(this: *mut Self) {
        TraversalContext::<Domain<Module>>::domain_implementor_dtor_697e6(
            this as *mut TraversalContext<Domain<Module>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<DomainBuilder_IndirectDomain_Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<DomainBuilder_IndirectDomain_Value>) {
        InitTraversalContext::<DomainBuilder_IndirectDomain_Value>::domain_implementor_dtor_47644(this)
    }
}

impl InitTraversalContext<DomainBuilder_IndirectDomain_Value> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_47644(this: *mut Self) {
        TraversalContext::<DomainBuilder_IndirectDomain_Value>::domain_implementor_dtor_954fc(
            this as *mut TraversalContext<DomainBuilder_IndirectDomain_Value>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<DomainBuilder_OwningDomain_Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<DomainBuilder_OwningDomain_Value>) {
        InitTraversalContext::<DomainBuilder_OwningDomain_Value>::domain_implementor_dtor_6ebc4(this)
    }
}

impl InitTraversalContext<DomainBuilder_OwningDomain_Value> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6ebc4(this: *mut Self) {
        TraversalContext::<DomainBuilder_OwningDomain_Value>::domain_implementor_dtor_8dbcc(
            this as *mut TraversalContext<DomainBuilder_OwningDomain_Value>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_array_i32_4_0_8b08> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_array_i32_4_0_8b08>) {
        InitTraversalContext::<AggregateOfImpl_array_i32_4_0_8b08>::domain_implementor_dtor_46c0a(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_array_i32_4_0_8b08> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_46c0a(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_array_i32_4_0_8b08>::domain_implementor_dtor_0f6b5(
            this as *mut TraversalContext<AggregateOfImpl_array_i32_4_0_8b08>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_array_u8_16_0_89f1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_array_u8_16_0_89f1>) {
        InitTraversalContext::<AggregateOfImpl_array_u8_16_0_89f1>::domain_implementor_dtor_01a7c(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_array_u8_16_0_89f1> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_01a7c(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_array_u8_16_0_89f1>::domain_implementor_dtor_f11ac(
            this as *mut TraversalContext<AggregateOfImpl_array_u8_16_0_89f1>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_array_Simd128_2_fa4c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_array_Simd128_2_fa4c>) {
        InitTraversalContext::<AggregateOfImpl_array_Simd128_2_fa4c>::domain_implementor_dtor_e3174(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_array_Simd128_2_fa4c> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e3174(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_array_Simd128_2_fa4c>::domain_implementor_dtor_2b0d5(
            this as *mut TraversalContext<AggregateOfImpl_array_Simd128_2_fa4c>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_array_Simd128_3_fe02> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_array_Simd128_3_fe02>) {
        InitTraversalContext::<AggregateOfImpl_array_Simd128_3_fe02>::domain_implementor_dtor_99723(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_array_Simd128_3_fe02> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_99723(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_array_Simd128_3_fe02>::domain_implementor_dtor_c94c4(
            this as *mut TraversalContext<AggregateOfImpl_array_Simd128_3_fe02>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_array_Simd128_4_f915> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_array_Simd128_4_f915>) {
        InitTraversalContext::<AggregateOfImpl_array_Simd128_4_f915>::domain_implementor_dtor_e592b(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_array_Simd128_4_f915> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e592b(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_array_Simd128_4_f915>::domain_implementor_dtor_5dc6a(
            this as *mut TraversalContext<AggregateOfImpl_array_Simd128_4_f915>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_22b7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_22b7>) {
        InitTraversalContext::<AggregateOfImpl_22b7>::domain_implementor_dtor_6f1c9(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_22b7> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6f1c9(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_22b7>::domain_implementor_dtor_1377a(
            this as *mut TraversalContext<AggregateOfImpl_22b7>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_a415> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_a415>) {
        InitTraversalContext::<AggregateOfImpl_a415>::domain_implementor_dtor_cc385(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_a415> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_cc385(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_a415>::domain_implementor_dtor_77c75(
            this as *mut TraversalContext<AggregateOfImpl_a415>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_daa3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_daa3>) {
        InitTraversalContext::<AggregateOfImpl_daa3>::domain_implementor_dtor_5485d(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_daa3> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5485d(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_daa3>::domain_implementor_dtor_3a67a(
            this as *mut TraversalContext<AggregateOfImpl_daa3>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_tuple_i32_0_InRangeImpl_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_tuple_i32_0_InRangeImpl_i32>) {
        InitTraversalContext::<AggregateOfImpl_tuple_i32_0_InRangeImpl_i32>::domain_implementor_dtor_d263a(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_tuple_i32_0_InRangeImpl_i32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d263a(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_tuple_i32_0_InRangeImpl_i32>::domain_implementor_dtor_00ddf(
            this as *mut TraversalContext<AggregateOfImpl_tuple_i32_0_InRangeImpl_i32>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_0eec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_0eec>) {
        InitTraversalContext::<AggregateOfImpl_0eec>::domain_implementor_dtor_c729d(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_0eec> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c729d(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_0eec>::domain_implementor_dtor_e1790(
            this as *mut TraversalContext<AggregateOfImpl_0eec>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_0700> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_0700>) {
        InitTraversalContext::<AggregateOfImpl_0700>::domain_implementor_dtor_e0031(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_0700> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e0031(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_0700>::domain_implementor_dtor_4663b(
            this as *mut TraversalContext<AggregateOfImpl_0700>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_ef16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_ef16>) {
        InitTraversalContext::<AggregateOfImpl_ef16>::domain_implementor_dtor_89c45(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_ef16> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_89c45(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_ef16>::domain_implementor_dtor_a4452(
            this as *mut TraversalContext<AggregateOfImpl_ef16>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_fd18> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_fd18>) {
        InitTraversalContext::<AggregateOfImpl_fd18>::domain_implementor_dtor_86d08(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_fd18> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_86d08(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_fd18>::domain_implementor_dtor_9fe23(
            this as *mut TraversalContext<AggregateOfImpl_fd18>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_6a30> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_6a30>) {
        InitTraversalContext::<AggregateOfImpl_6a30>::domain_implementor_dtor_0f8eb(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_6a30> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0f8eb(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_6a30>::domain_implementor_dtor_79377(
            this as *mut TraversalContext<AggregateOfImpl_6a30>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_tuple_string_0_cf4a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_tuple_string_0_cf4a>) {
        InitTraversalContext::<AggregateOfImpl_tuple_string_0_cf4a>::domain_implementor_dtor_9b108(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_tuple_string_0_cf4a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_9b108(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_tuple_string_0_cf4a>::domain_implementor_dtor_ae2ba(
            this as *mut TraversalContext<AggregateOfImpl_tuple_string_0_cf4a>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_tuple_string_0_4be0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_tuple_string_0_4be0>) {
        InitTraversalContext::<AggregateOfImpl_tuple_string_0_4be0>::domain_implementor_dtor_e2c95(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_tuple_string_0_4be0> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e2c95(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_tuple_string_0_4be0>::domain_implementor_dtor_2a918(
            this as *mut TraversalContext<AggregateOfImpl_tuple_string_0_4be0>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_85b5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_85b5>) {
        InitTraversalContext::<AggregateOfImpl_85b5>::domain_implementor_dtor_056ce(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_85b5> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_056ce(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_85b5>::domain_implementor_dtor_864a7(
            this as *mut TraversalContext<AggregateOfImpl_85b5>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_0512> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_0512>) {
        InitTraversalContext::<AggregateOfImpl_0512>::domain_implementor_dtor_e0837(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_0512> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e0837(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_0512>::domain_implementor_dtor_166b4(
            this as *mut TraversalContext<AggregateOfImpl_0512>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_c116> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_c116>) {
        InitTraversalContext::<AggregateOfImpl_c116>::domain_implementor_dtor_013ec(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_c116> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_013ec(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_c116>::domain_implementor_dtor_ae727(
            this as *mut TraversalContext<AggregateOfImpl_c116>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_a0e1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_a0e1>) {
        InitTraversalContext::<AggregateOfImpl_a0e1>::domain_implementor_dtor_2972f(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_a0e1> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_2972f(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_a0e1>::domain_implementor_dtor_ee826(
            this as *mut TraversalContext<AggregateOfImpl_a0e1>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_fdc7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_fdc7>) {
        InitTraversalContext::<AggregateOfImpl_fdc7>::domain_implementor_dtor_443b5(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_fdc7> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_443b5(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_fdc7>::domain_implementor_dtor_f107e(
            this as *mut TraversalContext<AggregateOfImpl_fdc7>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_501d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_501d>) {
        InitTraversalContext::<AggregateOfImpl_501d>::domain_implementor_dtor_802d7(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_501d> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_802d7(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_501d>::domain_implementor_dtor_1058f(
            this as *mut TraversalContext<AggregateOfImpl_501d>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_860a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_860a>) {
        InitTraversalContext::<AggregateOfImpl_860a>::domain_implementor_dtor_6ea43(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_860a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6ea43(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_860a>::domain_implementor_dtor_74df7(
            this as *mut TraversalContext<AggregateOfImpl_860a>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_aa58> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_aa58>) {
        InitTraversalContext::<AggregateOfImpl_aa58>::domain_implementor_dtor_26e0c(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_aa58> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_26e0c(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_aa58>::domain_implementor_dtor_2e9fc(
            this as *mut TraversalContext<AggregateOfImpl_aa58>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_0be6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_0be6>) {
        InitTraversalContext::<AggregateOfImpl_0be6>::domain_implementor_dtor_d60c0(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_0be6> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d60c0(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_0be6>::domain_implementor_dtor_c180c(
            this as *mut TraversalContext<AggregateOfImpl_0be6>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_DriverActionSpec_3f17> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_DriverActionSpec_3f17>) {
        InitTraversalContext::<AggregateOfImpl_DriverActionSpec_3f17>::domain_implementor_dtor_be5b5(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_DriverActionSpec_3f17> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_be5b5(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_DriverActionSpec_3f17>::domain_implementor_dtor_69b70(
            this as *mut TraversalContext<AggregateOfImpl_DriverActionSpec_3f17>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_EdgeSpec_1_4dbe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_EdgeSpec_1_4dbe>) {
        InitTraversalContext::<AggregateOfImpl_EdgeSpec_1_4dbe>::domain_implementor_dtor_c4b21(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_EdgeSpec_1_4dbe> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c4b21(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_EdgeSpec_1_4dbe>::domain_implementor_dtor_5da46(
            this as *mut TraversalContext<AggregateOfImpl_EdgeSpec_1_4dbe>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_ModuleGraphSpec_b23a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_ModuleGraphSpec_b23a>) {
        InitTraversalContext::<AggregateOfImpl_ModuleGraphSpec_b23a>::domain_implementor_dtor_1fb71(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_ModuleGraphSpec_b23a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_1fb71(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_ModuleGraphSpec_b23a>::domain_implementor_dtor_018cb(
            this as *mut TraversalContext<AggregateOfImpl_ModuleGraphSpec_b23a>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_SourceModuleSpec_d111> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_SourceModuleSpec_d111>) {
        InitTraversalContext::<AggregateOfImpl_SourceModuleSpec_d111>::domain_implementor_dtor_8e44b(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_SourceModuleSpec_d111> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8e44b(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_SourceModuleSpec_d111>::domain_implementor_dtor_f4ff2(
            this as *mut TraversalContext<AggregateOfImpl_SourceModuleSpec_d111>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_StmtSpec_1_041e> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_StmtSpec_1_041e>) {
        InitTraversalContext::<AggregateOfImpl_StmtSpec_1_041e>::domain_implementor_dtor_6afb1(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_StmtSpec_1_041e> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6afb1(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_StmtSpec_1_041e>::domain_implementor_dtor_fe793(
            this as *mut TraversalContext<AggregateOfImpl_StmtSpec_1_041e>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_ThenExportSpec_1_e32b> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_ThenExportSpec_1_e32b>) {
        InitTraversalContext::<AggregateOfImpl_ThenExportSpec_1_e32b>::domain_implementor_dtor_b752e(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_ThenExportSpec_1_e32b> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_b752e(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_ThenExportSpec_1_e32b>::domain_implementor_dtor_2be47(
            this as *mut TraversalContext<AggregateOfImpl_ThenExportSpec_1_e32b>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_ArrayType_1_e6c3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_ArrayType_1_e6c3>) {
        InitTraversalContext::<AggregateOfImpl_ArrayType_1_e6c3>::domain_implementor_dtor_53dac(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_ArrayType_1_e6c3> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_53dac(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_ArrayType_1_e6c3>::domain_implementor_dtor_16ef0(
            this as *mut TraversalContext<AggregateOfImpl_ArrayType_1_e6c3>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_FieldType_1_661c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_FieldType_1_661c>) {
        InitTraversalContext::<AggregateOfImpl_FieldType_1_661c>::domain_implementor_dtor_338bd(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_FieldType_1_661c> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_338bd(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_FieldType_1_661c>::domain_implementor_dtor_17fdd(
            this as *mut TraversalContext<AggregateOfImpl_FieldType_1_661c>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_FunctionType_1_8b68> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_FunctionType_1_8b68>) {
        InitTraversalContext::<AggregateOfImpl_FunctionType_1_8b68>::domain_implementor_dtor_0a5c7(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_FunctionType_1_8b68> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0a5c7(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_FunctionType_1_8b68>::domain_implementor_dtor_e1a6e(
            this as *mut TraversalContext<AggregateOfImpl_FunctionType_1_8b68>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_Module_1_7774> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_Module_1_7774>) {
        InitTraversalContext::<AggregateOfImpl_Module_1_7774>::domain_implementor_dtor_f56fe(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_Module_1_7774> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f56fe(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_Module_1_7774>::domain_implementor_dtor_68a59(
            this as *mut TraversalContext<AggregateOfImpl_Module_1_7774>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_NumType_1_7ad2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_NumType_1_7ad2>) {
        InitTraversalContext::<AggregateOfImpl_NumType_1_7ad2>::domain_implementor_dtor_9b4a1(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_NumType_1_7ad2> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_9b4a1(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_NumType_1_7ad2>::domain_implementor_dtor_14fd1(
            this as *mut TraversalContext<AggregateOfImpl_NumType_1_7ad2>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_RecursionGroup_1_5817> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_RecursionGroup_1_5817>) {
        InitTraversalContext::<AggregateOfImpl_RecursionGroup_1_5817>::domain_implementor_dtor_35a33(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_RecursionGroup_1_5817> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_35a33(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_RecursionGroup_1_5817>::domain_implementor_dtor_1c643(
            this as *mut TraversalContext<AggregateOfImpl_RecursionGroup_1_5817>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<AggregateOfImpl_StructType_1_323a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AggregateOfImpl_StructType_1_323a>) {
        InitTraversalContext::<AggregateOfImpl_StructType_1_323a>::domain_implementor_dtor_91b5b(this)
    }
}

impl InitTraversalContext<AggregateOfImpl_StructType_1_323a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_91b5b(this: *mut Self) {
        TraversalContext::<AggregateOfImpl_StructType_1_323a>::domain_implementor_dtor_f3487(
            this as *mut TraversalContext<AggregateOfImpl_StructType_1_323a>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ArbitraryImpl_bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ArbitraryImpl_bool>) {
        InitTraversalContext::<ArbitraryImpl_bool>::domain_implementor_dtor_01a12(this)
    }
}

impl InitTraversalContext<ArbitraryImpl_bool> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_01a12(this: *mut Self) {
        TraversalContext::<ArbitraryImpl_bool>::domain_implementor_dtor_3263e(
            this as *mut TraversalContext<ArbitraryImpl_bool>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ArbitraryImpl<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ArbitraryImpl<i8>>) {
        InitTraversalContext::<ArbitraryImpl<i8>>::domain_implementor_dtor_d7fe6(this)
    }
}

impl InitTraversalContext<ArbitraryImpl<i8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d7fe6(this: *mut Self) {
        TraversalContext::<ArbitraryImpl<i8>>::domain_implementor_dtor_0f0d6(
            this as *mut TraversalContext<ArbitraryImpl<i8>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ArbitraryImpl_f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ArbitraryImpl_f64>) {
        InitTraversalContext::<ArbitraryImpl_f64>::domain_implementor_dtor_94c10(this)
    }
}

impl InitTraversalContext<ArbitraryImpl_f64> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_94c10(this: *mut Self) {
        TraversalContext::<ArbitraryImpl_f64>::domain_implementor_dtor_53884(
            this as *mut TraversalContext<ArbitraryImpl_f64>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ArbitraryImpl<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ArbitraryImpl<i32>>) {
        InitTraversalContext::<ArbitraryImpl<i32>>::domain_implementor_dtor_c46f2(this)
    }
}

impl InitTraversalContext<ArbitraryImpl<i32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c46f2(this: *mut Self) {
        TraversalContext::<ArbitraryImpl<i32>>::domain_implementor_dtor_6a436(
            this as *mut TraversalContext<ArbitraryImpl<i32>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ArbitraryImpl<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ArbitraryImpl<u8>>) {
        InitTraversalContext::<ArbitraryImpl<u8>>::domain_implementor_dtor_93d4d(this)
    }
}

impl InitTraversalContext<ArbitraryImpl<u8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_93d4d(this: *mut Self) {
        TraversalContext::<ArbitraryImpl<u8>>::domain_implementor_dtor_73908(
            this as *mut TraversalContext<ArbitraryImpl<u8>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ArbitraryImpl<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ArbitraryImpl<u32>>) {
        InitTraversalContext::<ArbitraryImpl<u32>>::domain_implementor_dtor_702d6(this)
    }
}

impl InitTraversalContext<ArbitraryImpl<u32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_702d6(this: *mut Self) {
        TraversalContext::<ArbitraryImpl<u32>>::domain_implementor_dtor_c4018(
            this as *mut TraversalContext<ArbitraryImpl<u32>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ArbitraryImpl<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ArbitraryImpl<u16>>) {
        InitTraversalContext::<ArbitraryImpl<u16>>::domain_implementor_dtor_d5312(this)
    }
}

impl InitTraversalContext<ArbitraryImpl<u16>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d5312(this: *mut Self) {
        TraversalContext::<ArbitraryImpl<u16>>::domain_implementor_dtor_b5797(
            this as *mut TraversalContext<ArbitraryImpl<u16>>,
        );
    }
}

pub type InitTraversalContext_c7b9 =
    InitTraversalContext<AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>;

impl rt::Destroy for InitTraversalContext_c7b9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_c7b9) {
        InitTraversalContext_c7b9::domain_implementor_dtor_c2b20(this)
    }
}

impl InitTraversalContext_c7b9 {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c2b20(this: *mut Self) {
        TraversalContext_377a::domain_implementor_dtor_1aaf6(this as *mut TraversalContext_377a);
    }
}

impl rt::Destroy for InitTraversalContext<AssociativeContainerOfImpl_set_i32_InRangeImpl_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<AssociativeContainerOfImpl_set_i32_InRangeImpl_i32>) {
        InitTraversalContext::<AssociativeContainerOfImpl_set_i32_InRangeImpl_i32>::domain_implementor_dtor_6e529(this)
    }
}

impl InitTraversalContext<AssociativeContainerOfImpl_set_i32_InRangeImpl_i32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6e529(this: *mut Self) {
        TraversalContext::<AssociativeContainerOfImpl_set_i32_InRangeImpl_i32>::domain_implementor_dtor_da047(
            this as *mut TraversalContext<AssociativeContainerOfImpl_set_i32_InRangeImpl_i32>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<BitFlagCombinationOfImpl_Flag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<BitFlagCombinationOfImpl_Flag>) {
        InitTraversalContext::<BitFlagCombinationOfImpl_Flag>::domain_implementor_dtor_617ef(this)
    }
}

impl InitTraversalContext<BitFlagCombinationOfImpl_Flag> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_617ef(this: *mut Self) {
        TraversalContext::<BitFlagCombinationOfImpl_Flag>::domain_implementor_dtor_17706(
            this as *mut TraversalContext<BitFlagCombinationOfImpl_Flag>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ElementOfImpl<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ElementOfImpl<Value>>) {
        InitTraversalContext::<ElementOfImpl<Value>>::domain_implementor_dtor_472d4(this)
    }
}

impl InitTraversalContext<ElementOfImpl<Value>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_472d4(this: *mut Self) {
        TraversalContext::<ElementOfImpl<Value>>::domain_implementor_dtor_99efb(
            this as *mut TraversalContext<ElementOfImpl<Value>>,
        );
    }
}

pub type InitTraversalContext_ElementOfImpl_bool = InitTraversalContext<ElementOfImpl<bool, vector_bool>>;

impl rt::Destroy for InitTraversalContext_ElementOfImpl_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_bool) {
        InitTraversalContext_ElementOfImpl_bool::domain_implementor_dtor_bd2a1(this)
    }
}

impl InitTraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn domain_implementor_dtor_bd2a1(this: *mut Self) {
        TraversalContext_ElementOfImpl_bool::domain_implementor_dtor_acade(
            this as *mut TraversalContext_ElementOfImpl_bool,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ElementOfImpl<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ElementOfImpl<i8>>) {
        InitTraversalContext::<ElementOfImpl<i8>>::domain_implementor_dtor_6e401(this)
    }
}

impl InitTraversalContext<ElementOfImpl<i8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6e401(this: *mut Self) {
        TraversalContext::<ElementOfImpl<i8>>::domain_implementor_dtor_711dc(
            this as *mut TraversalContext<ElementOfImpl<i8>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ElementOfImpl<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ElementOfImpl<i32>>) {
        InitTraversalContext::<ElementOfImpl<i32>>::domain_implementor_dtor_c5658(this)
    }
}

impl InitTraversalContext<ElementOfImpl<i32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c5658(this: *mut Self) {
        TraversalContext::<ElementOfImpl<i32>>::domain_implementor_dtor_6fa25(
            this as *mut TraversalContext<ElementOfImpl<i32>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ElementOfImpl<vector_JsType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ElementOfImpl<vector_JsType>>) {
        InitTraversalContext::<ElementOfImpl<vector_JsType>>::domain_implementor_dtor_ebc94(this)
    }
}

impl InitTraversalContext<ElementOfImpl<vector_JsType>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ebc94(this: *mut Self) {
        TraversalContext::<ElementOfImpl<vector_JsType>>::domain_implementor_dtor_80ee4(
            this as *mut TraversalContext<ElementOfImpl<vector_JsType>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ElementOfImpl<vector_u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ElementOfImpl<vector_u16>>) {
        InitTraversalContext::<ElementOfImpl<vector_u16>>::domain_implementor_dtor_5a409(this)
    }
}

impl InitTraversalContext<ElementOfImpl<vector_u16>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5a409(this: *mut Self) {
        TraversalContext::<ElementOfImpl<vector_u16>>::domain_implementor_dtor_8129e(
            this as *mut TraversalContext<ElementOfImpl<vector_u16>>,
        );
    }
}

pub type InitTraversalContext_ElementOfImpl_u32 = InitTraversalContext<ElementOfImpl<u32, vector_BigO>>;

impl rt::Destroy for InitTraversalContext_ElementOfImpl_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_u32) {
        InitTraversalContext_ElementOfImpl_u32::domain_implementor_dtor_cbb9a(this)
    }
}

impl InitTraversalContext_ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn domain_implementor_dtor_cbb9a(this: *mut Self) {
        TraversalContext_ElementOfImpl_u32::domain_implementor_dtor_e2967(
            this as *mut TraversalContext_ElementOfImpl_u32,
        );
    }
}

pub type InitTraversalContext_ElementOfImpl_DefaultExportKind =
    InitTraversalContext<ElementOfImpl<DefaultExportKind, vector_JsType>>;

impl rt::Destroy for InitTraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_DefaultExportKind) {
        InitTraversalContext_ElementOfImpl_DefaultExportKind::domain_implementor_dtor_bf982(this)
    }
}

impl InitTraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn domain_implementor_dtor_bf982(this: *mut Self) {
        TraversalContext_ElementOfImpl_DefaultExportKind::domain_implementor_dtor_a7acc(
            this as *mut TraversalContext_ElementOfImpl_DefaultExportKind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_DriverActionKind {
    pub base: TraversalContext<ElementOfImpl_DriverActionKind>,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_DriverActionKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_DriverActionKind) {
        InitTraversalContext_ElementOfImpl_DriverActionKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_PassthroughTag<ElementOfImpl_DriverActionKind>,
    ) -> Self {
        Self { base: TraversalContext::<ElementOfImpl_DriverActionKind>::new_TraversalState_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext::<ElementOfImpl_DriverActionKind>::domain_implementor_dtor_04004(
            this as *mut TraversalContext<ElementOfImpl_DriverActionKind>,
        );
    }

    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext<UntypedDomainConcept>,
    ) {
        *ret = Self::new(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContext_PassthroughTag::<ElementOfImpl_DriverActionKind> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn new_e878(other: *const InitTraversalContext<AggregateOfImpl_DriverActionSpec_3f17>) -> Self {
        let mut this = Self {
            base: TraversalContext::<ElementOfImpl_DriverActionKind>::new::<AggregateOfImpl_DriverActionSpec_3f17>(
                other as *const TraversalContext<AggregateOfImpl_DriverActionSpec_3f17>,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_EdgeKind {
    pub base: TraversalContext<ElementOfImpl_EdgeKind>,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_EdgeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_EdgeKind) {
        InitTraversalContext_ElementOfImpl_EdgeKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_PassthroughTag<ElementOfImpl_EdgeKind>) -> Self {
        Self { base: TraversalContext::<ElementOfImpl_EdgeKind>::new_TraversalState_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext::<ElementOfImpl_EdgeKind>::domain_implementor_dtor_60183(
            this as *mut TraversalContext<ElementOfImpl_EdgeKind>,
        );
    }

    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext<UntypedDomainConcept>,
    ) {
        *ret = Self::new(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContext_PassthroughTag::<ElementOfImpl_EdgeKind> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn new_69f5(other: *const InitTraversalContext<AggregateOfImpl_EdgeSpec_1_4dbe>) -> Self {
        let mut this = Self {
            base: TraversalContext::<ElementOfImpl_EdgeKind>::new::<AggregateOfImpl_EdgeSpec_1_4dbe>(
                other as *const TraversalContext<AggregateOfImpl_EdgeSpec_1_4dbe>,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_OpKind {
    pub base: TraversalContext<ElementOfImpl_OpKind>,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_OpKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_OpKind) {
        InitTraversalContext_ElementOfImpl_OpKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn new_TraversalState_ref(
        p1: *mut TraversalState,
        p2: TraversalContext_PassthroughTag<ElementOfImpl_OpKind>,
    ) -> Self {
        Self { base: TraversalContext::<ElementOfImpl_OpKind>::new_TraversalState_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext::<ElementOfImpl_OpKind>::domain_implementor_dtor_969a1(
            this as *mut TraversalContext<ElementOfImpl_OpKind>,
        );
    }

    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext<UntypedDomainConcept>,
    ) {
        *ret = Self::new_TraversalState_ref(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContext_PassthroughTag::<ElementOfImpl_OpKind> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const InitTraversalContext<OtherDomain>) -> Self {
        let mut this = Self {
            base: TraversalContext::<ElementOfImpl_OpKind>::new::<OtherDomain>(
                other as *const TraversalContext<OtherDomain>,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_5a64 {
    pub base: TraversalContext<ElementOfImpl_SyntheticModuleKind>,
}

impl rt::Destroy for InitTraversalContext_5a64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_5a64) { InitTraversalContext_5a64::dtor(this) }
}

impl InitTraversalContext_5a64 {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_PassthroughTag<ElementOfImpl_SyntheticModuleKind>,
    ) -> Self {
        Self { base: TraversalContext::<ElementOfImpl_SyntheticModuleKind>::new_TraversalState_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext::<ElementOfImpl_SyntheticModuleKind>::domain_implementor_dtor_06025(
            this as *mut TraversalContext<ElementOfImpl_SyntheticModuleKind>,
        );
    }

    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext<UntypedDomainConcept>,
    ) {
        *ret = Self::new(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContext_PassthroughTag::<ElementOfImpl_SyntheticModuleKind> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn new_2951(other: *const InitTraversalContext<SequenceContainerOfImpl_0fef>) -> Self {
        let mut this = Self {
            base: TraversalContext::<ElementOfImpl_SyntheticModuleKind>::new::<SequenceContainerOfImpl_0fef>(
                other as *const TraversalContext<SequenceContainerOfImpl_0fef>,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_ThenSettleKind {
    pub base: TraversalContext<ElementOfImpl_ThenSettleKind>,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_ThenSettleKind) {
        InitTraversalContext_ElementOfImpl_ThenSettleKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_PassthroughTag<ElementOfImpl_ThenSettleKind>,
    ) -> Self {
        Self { base: TraversalContext::<ElementOfImpl_ThenSettleKind>::new_TraversalState_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext::<ElementOfImpl_ThenSettleKind>::domain_implementor_dtor_03ef9(
            this as *mut TraversalContext<ElementOfImpl_ThenSettleKind>,
        );
    }

    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext<UntypedDomainConcept>,
    ) {
        *ret = Self::new(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContext_PassthroughTag::<ElementOfImpl_ThenSettleKind> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn new_028a(other: *const InitTraversalContext<AggregateOfImpl_ThenExportSpec_1_e32b>) -> Self {
        let mut this = Self {
            base: TraversalContext::<ElementOfImpl_ThenSettleKind>::new::<AggregateOfImpl_ThenExportSpec_1_e32b>(
                other as *const TraversalContext<AggregateOfImpl_ThenExportSpec_1_e32b>,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_WrapperKind {
    pub base: TraversalContext<ElementOfImpl_WrapperKind>,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_WrapperKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_WrapperKind) {
        InitTraversalContext_ElementOfImpl_WrapperKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_PassthroughTag<ElementOfImpl_WrapperKind>) -> Self {
        Self { base: TraversalContext::<ElementOfImpl_WrapperKind>::new_TraversalState_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext::<ElementOfImpl_WrapperKind>::domain_implementor_dtor_8241f(
            this as *mut TraversalContext<ElementOfImpl_WrapperKind>,
        );
    }

    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext<UntypedDomainConcept>,
    ) {
        *ret = Self::new(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContext_PassthroughTag::<ElementOfImpl_WrapperKind> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn new_495b(other: *const InitTraversalContext<AggregateOfImpl_StmtSpec_1_041e>) -> Self {
        let mut this = Self {
            base: TraversalContext::<ElementOfImpl_WrapperKind>::new::<AggregateOfImpl_StmtSpec_1_041e>(
                other as *const TraversalContext<AggregateOfImpl_StmtSpec_1_041e>,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl rt::Destroy for InitTraversalContext<ElementOfImpl_SharedFlag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ElementOfImpl_SharedFlag>) {
        InitTraversalContext::<ElementOfImpl_SharedFlag>::domain_implementor_dtor_09476(this)
    }
}

impl InitTraversalContext<ElementOfImpl_SharedFlag> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_09476(this: *mut Self) {
        TraversalContext::<ElementOfImpl_SharedFlag>::domain_implementor_dtor_bbc05(
            this as *mut TraversalContext<ElementOfImpl_SharedFlag>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ElementOfImpl<FuzzExtMulPairwiseTree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ElementOfImpl<FuzzExtMulPairwiseTree>>) {
        InitTraversalContext::<ElementOfImpl<FuzzExtMulPairwiseTree>>::domain_implementor_dtor_cb7cf(this)
    }
}

impl InitTraversalContext<ElementOfImpl<FuzzExtMulPairwiseTree>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_cb7cf(this: *mut Self) {
        TraversalContext::<ElementOfImpl<FuzzExtMulPairwiseTree>>::domain_implementor_dtor_10ae4(
            this as *mut TraversalContext<ElementOfImpl<FuzzExtMulPairwiseTree>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_GenericKind {
    pub base: TraversalContext<ElementOfImpl_GenericKind>,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_GenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_GenericKind) {
        InitTraversalContext_ElementOfImpl_GenericKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_PassthroughTag<ElementOfImpl_GenericKind>) -> Self {
        Self { base: TraversalContext::<ElementOfImpl_GenericKind>::new_TraversalState_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext::<ElementOfImpl_GenericKind>::domain_implementor_dtor_8eb70(
            this as *mut TraversalContext<ElementOfImpl_GenericKind>,
        );
    }

    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext<UntypedDomainConcept>,
    ) {
        *ret = Self::new(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContext_PassthroughTag::<ElementOfImpl_GenericKind> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl rt::Destroy for InitTraversalContext<ElementOfImpl<Nullability>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ElementOfImpl<Nullability>>) {
        InitTraversalContext::<ElementOfImpl<Nullability>>::domain_implementor_dtor_5bf76(this)
    }
}

impl InitTraversalContext<ElementOfImpl<Nullability>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5bf76(this: *mut Self) {
        TraversalContext::<ElementOfImpl<Nullability>>::domain_implementor_dtor_ff0c6(
            this as *mut TraversalContext<ElementOfImpl<Nullability>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ElementOfImpl<ValueType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ElementOfImpl<ValueType>>) {
        InitTraversalContext::<ElementOfImpl<ValueType>>::domain_implementor_dtor_f222e(this)
    }
}

impl InitTraversalContext<ElementOfImpl<ValueType>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f222e(this: *mut Self) {
        TraversalContext::<ElementOfImpl<ValueType>>::domain_implementor_dtor_f7444(
            this as *mut TraversalContext<ElementOfImpl<ValueType>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_WasmOpcode {
    pub base: TraversalContext<ElementOfImpl_WasmOpcode>,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_WasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_WasmOpcode) {
        InitTraversalContext_ElementOfImpl_WasmOpcode::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn new_TraversalState_ref(
        p1: *mut TraversalState,
        p2: TraversalContext_PassthroughTag<ElementOfImpl_WasmOpcode>,
    ) -> Self {
        Self { base: TraversalContext::<ElementOfImpl_WasmOpcode>::new_TraversalState_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext::<ElementOfImpl_WasmOpcode>::domain_implementor_dtor_fec32(
            this as *mut TraversalContext<ElementOfImpl_WasmOpcode>,
        );
    }

    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext<UntypedDomainConcept>,
    ) {
        *ret = Self::new_TraversalState_ref(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContext_PassthroughTag::<ElementOfImpl_WasmOpcode> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const InitTraversalContext<OtherDomain>) -> Self {
        let mut this = Self {
            base: TraversalContext::<ElementOfImpl_WasmOpcode>::new::<OtherDomain>(
                other as *const TraversalContext<OtherDomain>,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl rt::Destroy for InitTraversalContext<FilterImpl<vector_FuzzBinopOp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<FilterImpl<vector_FuzzBinopOp>>) {
        InitTraversalContext::<FilterImpl<vector_FuzzBinopOp>>::domain_implementor_dtor_14b89(this)
    }
}

impl InitTraversalContext<FilterImpl<vector_FuzzBinopOp>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_14b89(this: *mut Self) {
        TraversalContext::<FilterImpl<vector_FuzzBinopOp>>::domain_implementor_dtor_f06a3(
            this as *mut TraversalContext<FilterImpl<vector_FuzzBinopOp>>,
        );
    }
}

pub type InitTraversalContext_FilterImpl_Flags = InitTraversalContext<FilterImpl<Flags<i32>>>;

impl rt::Destroy for InitTraversalContext_FilterImpl_Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_FilterImpl_Flags) {
        InitTraversalContext_FilterImpl_Flags::domain_implementor_dtor_13304(this)
    }
}

impl InitTraversalContext_FilterImpl_Flags {
    #[inline]
    pub unsafe fn domain_implementor_dtor_13304(this: *mut Self) {
        TraversalContext_FilterImpl_Flags::domain_implementor_dtor_4f835(
            this as *mut TraversalContext_FilterImpl_Flags,
        );
    }
}

impl rt::Destroy for InitTraversalContext<InRangeImpl<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<InRangeImpl<i8>>) {
        InitTraversalContext::<InRangeImpl<i8>>::domain_implementor_dtor_3ecc9(this)
    }
}

impl InitTraversalContext<InRangeImpl<i8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_3ecc9(this: *mut Self) {
        TraversalContext::<InRangeImpl<i8>>::domain_implementor_dtor_029a8(
            this as *mut TraversalContext<InRangeImpl<i8>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<InRangeImpl<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<InRangeImpl<i32>>) {
        InitTraversalContext::<InRangeImpl<i32>>::domain_implementor_dtor_faa27(this)
    }
}

impl InitTraversalContext<InRangeImpl<i32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_faa27(this: *mut Self) {
        TraversalContext::<InRangeImpl<i32>>::domain_implementor_dtor_23761(
            this as *mut TraversalContext<InRangeImpl<i32>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<InRangeImpl<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<InRangeImpl<u8>>) {
        InitTraversalContext::<InRangeImpl<u8>>::domain_implementor_dtor_011ca(this)
    }
}

impl InitTraversalContext<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_011ca(this: *mut Self) {
        TraversalContext::<InRangeImpl<u8>>::domain_implementor_dtor_9dfaa(
            this as *mut TraversalContext<InRangeImpl<u8>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<InRangeImpl<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<InRangeImpl<u32>>) {
        InitTraversalContext::<InRangeImpl<u32>>::domain_implementor_dtor_5d0b8(this)
    }
}

impl InitTraversalContext<InRangeImpl<u32>> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5d0b8(this: *mut Self) {
        TraversalContext::<InRangeImpl<u32>>::domain_implementor_dtor_09ac4(
            this as *mut TraversalContext<InRangeImpl<u32>>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<InRegexpImpl> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<InRegexpImpl>) {
        InitTraversalContext::<InRegexpImpl>::domain_implementor_dtor_25404(this)
    }
}

impl InitTraversalContext<InRegexpImpl> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_25404(this: *mut Self) {
        TraversalContext::<InRegexpImpl>::domain_implementor_dtor_8d43f(this as *mut TraversalContext<InRegexpImpl>);
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_ArbitraryImpl_bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_ArbitraryImpl_bool>) {
        InitTraversalContext::<MapImpl_Lambda_ArbitraryImpl_bool>::domain_implementor_dtor_0b40a(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_ArbitraryImpl_bool> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0b40a(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_ArbitraryImpl_bool>::domain_implementor_dtor_7c100(
            this as *mut TraversalContext<MapImpl_Lambda_ArbitraryImpl_bool>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_ArbitraryImpl_f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_ArbitraryImpl_f64>) {
        InitTraversalContext::<MapImpl_Lambda_ArbitraryImpl_f64>::domain_implementor_dtor_0f4b5(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_ArbitraryImpl_f64> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0f4b5(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_ArbitraryImpl_f64>::domain_implementor_dtor_b2c1f(
            this as *mut TraversalContext<MapImpl_Lambda_ArbitraryImpl_f64>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_ArbitraryImpl_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_ArbitraryImpl_string>) {
        InitTraversalContext::<MapImpl_Lambda_ArbitraryImpl_string>::domain_implementor_dtor_72c1a(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_ArbitraryImpl_string> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_72c1a(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_ArbitraryImpl_string>::domain_implementor_dtor_6d02d(
            this as *mut TraversalContext<MapImpl_Lambda_ArbitraryImpl_string>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_1679> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_1679>) {
        InitTraversalContext::<MapImpl_Lambda_1679>::domain_implementor_dtor_ced1f(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_1679> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ced1f(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_1679>::domain_implementor_dtor_dd16f(
            this as *mut TraversalContext<MapImpl_Lambda_1679>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<internal_MapImpl_Lambda_InRangeImpl_i8_ff510> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<internal_MapImpl_Lambda_InRangeImpl_i8_ff510>) {
        InitTraversalContext::<internal_MapImpl_Lambda_InRangeImpl_i8_ff510>::domain_implementor_dtor_0f3f7(this)
    }
}

impl rt::Destroy for InitTraversalContext<internal_MapImpl_Lambda_InRangeImpl_i8_69b67> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<internal_MapImpl_Lambda_InRangeImpl_i8_69b67>) {
        InitTraversalContext::<internal_MapImpl_Lambda_InRangeImpl_i8_69b67>::domain_implementor_dtor_0f3f7(this)
    }
}

impl<T: Copy>
    InitTraversalContext<
        internal_MapImpl_1f82f<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>, T, i8, __Cr_vector_a38e9<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn domain_implementor_dtor_0f3f7(this: *mut Self) {
        TraversalContext::<
            internal_MapImpl_1f82f<
                ArbitraryBytes_Lambda<T>,
                InRangeImpl<i8>,
                T,
                i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
        >::domain_implementor_dtor_c927b(
            this as *mut TraversalContext<
                internal_MapImpl_1f82f<
                    ArbitraryBytes_Lambda<T>,
                    InRangeImpl<i8>,
                    T,
                    i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
            >,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_3ac6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_3ac6>) {
        InitTraversalContext::<MapImpl_Lambda_3ac6>::domain_implementor_dtor_a55e3(this)
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_06ff> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_06ff>) {
        InitTraversalContext::<MapImpl_Lambda_06ff>::domain_implementor_dtor_a55e3(this)
    }
}

impl<T: Copy>
    InitTraversalContext<
        internal_MapImpl_1f82f<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            T,
            variant_i8_ElementOfImplCorpusType,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn domain_implementor_dtor_a55e3(this: *mut Self) {
        TraversalContext::<
            internal_MapImpl_1f82f<
                ArbitraryBytes_Lambda<T>,
                OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
                T,
                variant_i8_ElementOfImplCorpusType,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
        >::domain_implementor_dtor_4c77d(
            this as *mut TraversalContext<
                internal_MapImpl_1f82f<
                    ArbitraryBytes_Lambda<T>,
                    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
                    T,
                    variant_i8_ElementOfImplCorpusType,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
            >,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_InRangeImpl_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_InRangeImpl_i32>) {
        InitTraversalContext::<MapImpl_Lambda_InRangeImpl_i32>::domain_implementor_dtor_7b3f3(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_InRangeImpl_i32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_7b3f3(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_InRangeImpl_i32>::domain_implementor_dtor_3e5f1(
            this as *mut TraversalContext<MapImpl_Lambda_InRangeImpl_i32>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_e246> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_e246>) {
        InitTraversalContext::<MapImpl_Lambda_e246>::domain_implementor_dtor_40bee(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_e246> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_40bee(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_e246>::domain_implementor_dtor_ce183(
            this as *mut TraversalContext<MapImpl_Lambda_e246>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_e38c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_e38c>) {
        InitTraversalContext::<MapImpl_Lambda_e38c>::domain_implementor_dtor_b3d95(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_e38c> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_b3d95(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_e38c>::domain_implementor_dtor_edd9a(
            this as *mut TraversalContext<MapImpl_Lambda_e38c>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_8872> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_8872>) {
        InitTraversalContext::<MapImpl_Lambda_8872>::domain_implementor_dtor_3c50f(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_8872> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_3c50f(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_8872>::domain_implementor_dtor_d9f5c(
            this as *mut TraversalContext<MapImpl_Lambda_8872>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_3383> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_3383>) {
        InitTraversalContext::<MapImpl_Lambda_3383>::domain_implementor_dtor_edc31(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_3383> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_edc31(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_3383>::domain_implementor_dtor_6c50f(
            this as *mut TraversalContext<MapImpl_Lambda_3383>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_4042> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_4042>) {
        InitTraversalContext::<MapImpl_Lambda_4042>::domain_implementor_dtor_fdbbc(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_4042> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_fdbbc(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_4042>::domain_implementor_dtor_470fc(
            this as *mut TraversalContext<MapImpl_Lambda_4042>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_Lambda_5faa> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_Lambda_5faa>) {
        InitTraversalContext::<MapImpl_Lambda_5faa>::domain_implementor_dtor_39983(this)
    }
}

impl InitTraversalContext<MapImpl_Lambda_5faa> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_39983(this: *mut Self) {
        TraversalContext::<MapImpl_Lambda_5faa>::domain_implementor_dtor_ea285(
            this as *mut TraversalContext<MapImpl_Lambda_5faa>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_fn_9d1d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_fn_9d1d>) {
        InitTraversalContext::<MapImpl_fn_9d1d>::domain_implementor_dtor_67f95(this)
    }
}

impl InitTraversalContext<MapImpl_fn_9d1d> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_67f95(this: *mut Self) {
        TraversalContext::<MapImpl_fn_9d1d>::domain_implementor_dtor_7dc25(
            this as *mut TraversalContext<MapImpl_fn_9d1d>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_fn_fb3d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_fn_fb3d>) {
        InitTraversalContext::<MapImpl_fn_fb3d>::domain_implementor_dtor_2913c(this)
    }
}

impl InitTraversalContext<MapImpl_fn_fb3d> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_2913c(this: *mut Self) {
        TraversalContext::<MapImpl_fn_fb3d>::domain_implementor_dtor_16377(
            this as *mut TraversalContext<MapImpl_fn_fb3d>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<MapImpl_fn_Domain_Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<MapImpl_fn_Domain_Value>) {
        InitTraversalContext::<MapImpl_fn_Domain_Value>::domain_implementor_dtor_fe4ee(this)
    }
}

impl InitTraversalContext<MapImpl_fn_Domain_Value> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_fe4ee(this: *mut Self) {
        TraversalContext::<MapImpl_fn_Domain_Value>::domain_implementor_dtor_cb5a1(
            this as *mut TraversalContext<MapImpl_fn_Domain_Value>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_Domain_Value_566e> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_Domain_Value_566e>) {
        InitTraversalContext::<OneOfImpl_Domain_Value_566e>::domain_implementor_dtor_aceb6(this)
    }
}

impl InitTraversalContext<OneOfImpl_Domain_Value_566e> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_aceb6(this: *mut Self) {
        TraversalContext::<OneOfImpl_Domain_Value_566e>::domain_implementor_dtor_3a9ca(
            this as *mut TraversalContext<OneOfImpl_Domain_Value_566e>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_Domain_Value_48b3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_Domain_Value_48b3>) {
        InitTraversalContext::<OneOfImpl_Domain_Value_48b3>::domain_implementor_dtor_95db7(this)
    }
}

impl InitTraversalContext<OneOfImpl_Domain_Value_48b3> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_95db7(this: *mut Self) {
        TraversalContext::<OneOfImpl_Domain_Value_48b3>::domain_implementor_dtor_899cc(
            this as *mut TraversalContext<OneOfImpl_Domain_Value_48b3>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_8399> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_8399>) {
        InitTraversalContext::<OneOfImpl_8399>::domain_implementor_dtor_8d0b8(this)
    }
}

impl InitTraversalContext<OneOfImpl_8399> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8d0b8(this: *mut Self) {
        TraversalContext::<OneOfImpl_8399>::domain_implementor_dtor_e9869(
            this as *mut TraversalContext<OneOfImpl_8399>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_9ab7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_9ab7>) {
        InitTraversalContext::<OneOfImpl_9ab7>::domain_implementor_dtor_ec648(this)
    }
}

impl InitTraversalContext<OneOfImpl_9ab7> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ec648(this: *mut Self) {
        TraversalContext::<OneOfImpl_9ab7>::domain_implementor_dtor_ac5c6(
            this as *mut TraversalContext<OneOfImpl_9ab7>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_2538> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_2538>) {
        InitTraversalContext::<OneOfImpl_2538>::domain_implementor_dtor_3b25f(this)
    }
}

impl InitTraversalContext<OneOfImpl_2538> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_3b25f(this: *mut Self) {
        TraversalContext::<OneOfImpl_2538>::domain_implementor_dtor_7bb45(
            this as *mut TraversalContext<OneOfImpl_2538>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_9a48> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_9a48>) {
        InitTraversalContext::<OneOfImpl_9a48>::domain_implementor_dtor_8a760(this)
    }
}

impl InitTraversalContext<OneOfImpl_9a48> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8a760(this: *mut Self) {
        TraversalContext::<OneOfImpl_9a48>::domain_implementor_dtor_65770(
            this as *mut TraversalContext<OneOfImpl_9a48>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_2674> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_2674>) {
        InitTraversalContext::<OneOfImpl_2674>::domain_implementor_dtor_48fdf(this)
    }
}

impl InitTraversalContext<OneOfImpl_2674> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_48fdf(this: *mut Self) {
        TraversalContext::<OneOfImpl_2674>::domain_implementor_dtor_11a83(
            this as *mut TraversalContext<OneOfImpl_2674>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_bebd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_bebd>) {
        InitTraversalContext::<OneOfImpl_bebd>::domain_implementor_dtor_d34bd(this)
    }
}

impl InitTraversalContext<OneOfImpl_bebd> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_d34bd(this: *mut Self) {
        TraversalContext::<OneOfImpl_bebd>::domain_implementor_dtor_d710a(
            this as *mut TraversalContext<OneOfImpl_bebd>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_9f26> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_9f26>) {
        InitTraversalContext::<OneOfImpl_9f26>::domain_implementor_dtor_8aa06(this)
    }
}

impl InitTraversalContext<OneOfImpl_9f26> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8aa06(this: *mut Self) {
        TraversalContext::<OneOfImpl_9f26>::domain_implementor_dtor_1ddbd(
            this as *mut TraversalContext<OneOfImpl_9f26>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>) {
        InitTraversalContext::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::domain_implementor_dtor_0da2c(this)
    }
}

impl InitTraversalContext<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_0da2c(this: *mut Self) {
        TraversalContext::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::domain_implementor_dtor_5482d(
            this as *mut TraversalContext<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<OneOfImpl_a0e3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<OneOfImpl_a0e3>) {
        InitTraversalContext::<OneOfImpl_a0e3>::domain_implementor_dtor_81dc4(this)
    }
}

impl InitTraversalContext<OneOfImpl_a0e3> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_81dc4(this: *mut Self) {
        TraversalContext::<OneOfImpl_a0e3>::domain_implementor_dtor_f2a43(
            this as *mut TraversalContext<OneOfImpl_a0e3>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32>) {
        InitTraversalContext::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32>::domain_implementor_dtor_8d544(this)
    }
}

impl InitTraversalContext<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8d544(this: *mut Self) {
        TraversalContext::<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32>::domain_implementor_dtor_d18ba(
            this as *mut TraversalContext<ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<ReversibleMapImpl_Lambda_Lambda_6b8c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<ReversibleMapImpl_Lambda_Lambda_6b8c>) {
        InitTraversalContext::<ReversibleMapImpl_Lambda_Lambda_6b8c>::domain_implementor_dtor_4492d(this)
    }
}

impl InitTraversalContext<ReversibleMapImpl_Lambda_Lambda_6b8c> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_4492d(this: *mut Self) {
        TraversalContext::<ReversibleMapImpl_Lambda_Lambda_6b8c>::domain_implementor_dtor_d8137(
            this as *mut TraversalContext<ReversibleMapImpl_Lambda_Lambda_6b8c>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8>) {
        InitTraversalContext::<SequenceContainerOfImpl_string_ArbitraryImpl_i8>::domain_implementor_dtor_781d5(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_781d5(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_string_ArbitraryImpl_i8>::domain_implementor_dtor_7d89c(
            this as *mut TraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8>) {
        InitTraversalContext::<SequenceContainerOfImpl_string_InRangeImpl_i8>::domain_implementor_dtor_758cc(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_758cc(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_string_InRangeImpl_i8>::domain_implementor_dtor_adf93(
            this as *mut TraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_Value_Domain_Value>::domain_implementor_dtor_5a923(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_5a923(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_Value_Domain_Value>::domain_implementor_dtor_03922(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>::domain_implementor_dtor_7b317(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_7b317(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>::domain_implementor_dtor_4199e(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>::domain_implementor_dtor_f62b3(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f62b3(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>::domain_implementor_dtor_67175(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_u8_7bbb> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u8_7bbb>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_u8_7bbb>::domain_implementor_dtor_b6fa0(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_u8_7bbb> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_b6fa0(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_u8_7bbb>::domain_implementor_dtor_35dc4(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_u8_7bbb>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_u8_8317> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u8_8317>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_u8_8317>::domain_implementor_dtor_9b300(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_u8_8317> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_9b300(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_u8_8317>::domain_implementor_dtor_d1803(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_u8_8317>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>::domain_implementor_dtor_fdbb3(
            this,
        )
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_fdbb3(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>::domain_implementor_dtor_55c00(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_u16_fd77> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u16_fd77>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_u16_fd77>::domain_implementor_dtor_c61c3(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_u16_fd77> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c61c3(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_u16_fd77>::domain_implementor_dtor_14b72(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_u16_fd77>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_u16_fa3a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u16_fa3a>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_u16_fa3a>::domain_implementor_dtor_187f9(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_u16_fa3a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_187f9(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_u16_fa3a>::domain_implementor_dtor_6bb19(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_u16_fa3a>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_cccd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_cccd>) {
        InitTraversalContext::<SequenceContainerOfImpl_cccd>::domain_implementor_dtor_6d8fd(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_cccd> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_6d8fd(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_cccd>::domain_implementor_dtor_70c59(
            this as *mut TraversalContext<SequenceContainerOfImpl_cccd>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_EdgeSpec_0b25>::domain_implementor_dtor_175ef(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_175ef(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_EdgeSpec_0b25>::domain_implementor_dtor_81e1c(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_4edc> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_4edc>) {
        InitTraversalContext::<SequenceContainerOfImpl_4edc>::domain_implementor_dtor_e62c1(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_4edc> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_e62c1(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_4edc>::domain_implementor_dtor_95a29(
            this as *mut TraversalContext<SequenceContainerOfImpl_4edc>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_StmtSpec_3667>::domain_implementor_dtor_1d901(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_1d901(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_StmtSpec_3667>::domain_implementor_dtor_eab17(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_0fef> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_0fef>) {
        InitTraversalContext::<SequenceContainerOfImpl_0fef>::domain_implementor_dtor_7f7fa(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_0fef> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_7f7fa(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_0fef>::domain_implementor_dtor_89bbd(
            this as *mut TraversalContext<SequenceContainerOfImpl_0fef>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_a678> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_a678>) {
        InitTraversalContext::<SequenceContainerOfImpl_a678>::domain_implementor_dtor_7ab98(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_a678> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_7ab98(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_a678>::domain_implementor_dtor_999a0(
            this as *mut TraversalContext<SequenceContainerOfImpl_a678>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_FieldType_ad7d>::domain_implementor_dtor_301d4(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_301d4(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_FieldType_ad7d>::domain_implementor_dtor_44f95(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_Module_Domain_Module>::domain_implementor_dtor_8ab70(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8ab70(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_Module_Domain_Module>::domain_implementor_dtor_a4447(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_6df2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_6df2>) {
        InitTraversalContext::<SequenceContainerOfImpl_6df2>::domain_implementor_dtor_4a616(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_6df2> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_4a616(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_6df2>::domain_implementor_dtor_e3b58(
            this as *mut TraversalContext<SequenceContainerOfImpl_6df2>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_SubType_db79> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_SubType_db79>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_SubType_db79>::domain_implementor_dtor_c8600(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_SubType_db79> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_c8600(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_SubType_db79>::domain_implementor_dtor_65a49(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_SubType_db79>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a>) {
        InitTraversalContext::<SequenceContainerOfImpl_vector_ValType_dc8a>::domain_implementor_dtor_f0f23(this)
    }
}

impl InitTraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_f0f23(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImpl_vector_ValType_dc8a>::domain_implementor_dtor_af20b(
            this as *mut TraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<UntypedDomainConcept> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<UntypedDomainConcept>) {
        InitTraversalContext::<UntypedDomainConcept>::domain_implementor_dtor_ede57(this)
    }
}

impl InitTraversalContext<UntypedDomainConcept> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ede57(this: *mut Self) {
        TraversalContext::<UntypedDomainConcept>::domain_implementor_dtor_d02cb(
            this as *mut TraversalContext<UntypedDomainConcept>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<VariantOfImpl_53a7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<VariantOfImpl_53a7>) {
        InitTraversalContext::<VariantOfImpl_53a7>::domain_implementor_dtor_ea1dd(this)
    }
}

impl InitTraversalContext<VariantOfImpl_53a7> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ea1dd(this: *mut Self) {
        TraversalContext::<VariantOfImpl_53a7>::domain_implementor_dtor_0837f(
            this as *mut TraversalContext<VariantOfImpl_53a7>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<VariantOfImpl_fd79> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<VariantOfImpl_fd79>) {
        InitTraversalContext::<VariantOfImpl_fd79>::domain_implementor_dtor_8473e(this)
    }
}

impl InitTraversalContext<VariantOfImpl_fd79> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_8473e(this: *mut Self) {
        TraversalContext::<VariantOfImpl_fd79>::domain_implementor_dtor_5ba27(
            this as *mut TraversalContext<VariantOfImpl_fd79>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<VariantOfImpl_8c94> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<VariantOfImpl_8c94>) {
        InitTraversalContext::<VariantOfImpl_8c94>::domain_implementor_dtor_ea3f2(this)
    }
}

impl InitTraversalContext<VariantOfImpl_8c94> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_ea3f2(this: *mut Self) {
        TraversalContext::<VariantOfImpl_8c94>::domain_implementor_dtor_604c7(
            this as *mut TraversalContext<VariantOfImpl_8c94>,
        );
    }
}

impl rt::Destroy for InitTraversalContext<InGrammarImpl_PatternNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<InGrammarImpl_PatternNode>) {
        InitTraversalContext::<InGrammarImpl_PatternNode>::domain_implementor_dtor_b8287(this)
    }
}

impl InitTraversalContext<InGrammarImpl_PatternNode> {
    #[inline]
    pub unsafe fn domain_implementor_dtor_b8287(this: *mut Self) {
        TraversalContext::<InGrammarImpl_PatternNode>::domain_implementor_dtor_96708(
            this as *mut TraversalContext<InGrammarImpl_PatternNode>,
        );
    }
}
