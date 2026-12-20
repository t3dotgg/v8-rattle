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
// From third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h

use crate::experimental::fuzztests::modules_fuzztest::{DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec};
use crate::imports::{StrCat, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum, ctor_i8_ptr_i32_i8_ptr};
use crate::lib::__algorithm::max::max_usize;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9, __policy_storage,
};
use crate::lib::__iterator::next::{__Cr_next_T_isize_28_3ffcf, __Cr_next_T_isize_28_989f9};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr___optional_move_base_b371d,
    __Cr___optional_storage_base_function_fn_3a3a3, __Cr___optional_storage_base_function_fn_eb569,
    __Cr___optional_storage_base_function_fn_f2428, __Cr___optional_storage_base_function_fn_ffc03,
    __Cr_optional_15d95, __Cr_optional_695cf, __Cr_optional_function_fn_2e6a5, __Cr_optional_function_fn_4377c,
    __Cr_optional_function_fn_4b1fc, __Cr_optional_function_fn_50f3d, __Cr_optional_function_fn_67f72,
    __Cr_optional_function_fn_69778, __Cr_optional_function_fn_75944, __Cr_optional_function_fn_77e64,
    __Cr_optional_function_fn_968e4, __Cr_optional_function_fn_b643f, __Cr_optional_function_fn_bfe17,
    __Cr_optional_function_fn_c97fa, __Cr_optional_function_fn_cc838, __Cr_optional_function_fn_d5dcc,
    __Cr_optional_function_fn_dd1ea, __Cr_optional_function_fn_ec40c, __Cr_optional_function_fn_ecb0b,
    __optional_move_base_0bb5, __optional_move_base_0cf0, __optional_move_base_193f, __optional_move_base_19ee,
    __optional_move_base_6a5a, __optional_move_base_7014, __optional_move_base_8618, __optional_move_base_8706,
    __optional_move_base_CopyableAny_0, __optional_move_base_a115, __optional_move_base_a606,
    __optional_move_base_a676, __optional_move_base_c725, __optional_move_base_e6bd, __optional_move_base_ea11,
    __optional_move_base_list_CopyableAny_0, __optional_move_base_list_ElementOfImplCorpusType_0,
    __optional_move_base_list_i32_0, __optional_move_base_list_tuple_i8_0,
    __optional_move_base_list_tuple_string_CopyableAny_0, __optional_move_base_string_0,
    __optional_move_base_tuple_string_CopyableAny_0, __optional_move_base_vector_i32_0,
    __optional_move_base_vector_u16_0, __optional_move_base_vector_u8_0,
    __optional_storage_base_DictionaryEntry_string, __optional_storage_base_DictionaryEntry_vector_i32,
    __optional_storage_base_DictionaryEntry_vector_u16, __optional_storage_base_DictionaryEntry_vector_u8,
    optional_DictionaryEntry_string, optional_DictionaryEntry_vector_i32, optional_DictionaryEntry_vector_u16,
    optional_DictionaryEntry_vector_u8, optional_a48c, optional_f4fa, optional_tuple_i8,
    optional_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_6732, __tree_const_iterator_i32_50d3,
    __tree_node_40e4,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    __Cr_vector_Value_e452e, __Cr_vector_a38e9, vector_DriverActionSpec, vector_EdgeSpec, vector_FieldType,
    vector_FuzzBinopOp, vector_IRObject, vector_JsType, vector_Module, vector_RecursionGroup, vector_SourceModuleSpec,
    vector_StmtSpec, vector_SubType, vector_ValType, vector__ConstructTransaction, vector_i32, vector_i8,
    vector_string, vector_u16, vector_vector_i32, vector_vector_u16, vector_vector_u8,
};
use crate::lib::json::value::Value;
use crate::lib::list::{
    __Cr_list_f801f, __Cr_op_ne_T_T_62e59, __Cr_op_ne_T_T_7f2bb, __list_const_iterator, __list_const_iterator_d148,
    __list_iterator, __list_iterator_c9d6, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType,
    list_c7b7, list_c801, list_db77, list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8,
    list_tuple_string_CopyableAny, list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_string_Value};
use crate::lib::set::set_i32;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Uniform_i32_BitGenRef_ref, Uniform_usize_BitGenRef_ref, Zipf_usize_BitGenRef_ref,
};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::str_format_internal_FormatSpecTemplate_9b98b;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::tuple::{
    __Cr_tuple_273e7, __Cr_tuple_39ed7, tuple_59c5, tuple_5bd2, tuple_ElementOfImplCorpusType_u8, tuple_d73d,
    tuple_f893, tuple_string_CopyableAny,
};
use crate::lib::variant::{variant_37e9, variant_i8_ElementOfImplCorpusType};
use crate::test_::unittests::copies::lib::__optional::optional::__optional_move_base_b664;
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_usize_usize;
use crate::test_::unittests::copies::lib::tuple::__tuple_impl_2842;
use crate::test_::unittests::copies::lib::variant::variant_09ab;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::StatusOrData_u8;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::InvalidArgumentError_string_void;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOr_068a;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_SyntheticModuleKind;
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytes_Lambda;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, OperatorBase_tuple_u8_ElementOfImplCorpusType,
};
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr, StatusOr_00e4, StatusOr_02d2, StatusOr_3c9e, StatusOr_47b1, StatusOr_4c5d, StatusOr_66a2, StatusOr_81aa,
    StatusOr_CopyableAny, StatusOr_ElementOfImplCorpusType, StatusOr_TimeBudgetType, StatusOr_abb4, StatusOr_bae4,
    StatusOr_bba2, StatusOr_bd8f, StatusOr_bec1, StatusOr_cd92, StatusOr_e301, StatusOr_feb7, StatusOr_i8,
    StatusOr_list_CopyableAny, StatusOr_list_ElementOfImplCorpusType, StatusOr_list_tuple_i8, StatusOr_string,
    StatusOr_tuple_ElementOfImplCorpusType_u8, StatusOr_tuple_i8, StatusOr_tuple_u8_ElementOfImplCorpusType,
    StatusOr_u16, StatusOr_vector_i32, StatusOr_vector_u16, StatusOr_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_22b7, AggregateOfImpl_DriverActionSpec_3f17, AggregateOfImpl_EdgeSpec_1_4dbe,
    AggregateOfImpl_FieldType_1_661c, AggregateOfImpl_SourceModuleSpec_d111, AggregateOfImpl_StmtSpec_1_041e,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    EraseRandomChunk, EraseRandomChunk_string, InsertRandomChunk, InsertRandomChunk_string_i8,
    MemoryDictionaryMutation_string, MemoryDictionaryMutation_vector_i32, MemoryDictionaryMutation_vector_u16,
    MemoryDictionaryMutation_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBase_0266, DomainBase_0ed8, DomainBase_1034, DomainBase_1a5a, DomainBase_1dfc, DomainBase_2aef,
    DomainBase_5831, DomainBase_5ae9, DomainBase_5dd0, DomainBase_63e2, DomainBase_70c2, DomainBase_7676,
    DomainBase_793b, DomainBase_83d0, DomainBase_861d, DomainBase_8806, DomainBase_8c62, DomainBase_9140,
    DomainBase_9756, DomainBase_97b8, DomainBase_9fdc, DomainBase_ArbitraryImpl_i8_i8,
    DomainBase_ArbitraryImpl_u16_u16, DomainBase_ArbitraryImpl_u8_u8, DomainBase_InRangeImpl_i32_i32,
    DomainBase_InRangeImpl_i8_i8, DomainBase_b453, DomainBase_b825, DomainBase_c53e, DomainBase_ca60, DomainBase_d883,
    DomainBase_e71a, DomainBase_e9ab, DomainBase_ee10, DomainBase_fff4, domain_implementor_DomainBase_0147_00147,
    has_custom_corpus_type,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_06ff, MapImpl_Lambda_3ac6, MapImpl_Lambda_4042, MapImpl_Lambda_5faa, internal_MapImpl_1f82f,
    internal_MapImpl_Lambda_InRangeImpl_i8_69b67, internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_8399, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, InitTraversalContext_5a64, TraversalContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::AbortInTest;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{is_vector_v, is_vector_v_set_i32};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ChooseOffset, ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{ContainerPrinter, StringPrinter};

// Used for ChoosePosition();
pub type IncludeEnd = i32;
pub mod include_end {
    pub const kYes: i32 = 0;
    pub const kNo: i32 = 1;
}

// Default maximum size for FuzzTest containers/lists.
pub const kDefaultContainerMaxSize: usize = 5000;

pub static kDefaultContainerMaxSize_: rt::Const<usize> = rt::Const::new(kDefaultContainerMaxSize);

// For cases where the type is a container, choose one of the elements in the
// container.
pub unsafe fn internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf<T: Copy>(
    val: *mut __Cr_list_f801f<T, allocator<T>>,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator<T> {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            __Cr_list_f801f::<T, allocator<T>>::size(val).wrapping_add(1)
        } else {
            __Cr_list_f801f::<T, allocator<T>>::size(val)
        },
    );
    __Cr_next_T_isize_28_3ffcf::<T>(__Cr_list_f801f::<T, allocator<T>>::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_aa1b(
    val: *mut list_24c3,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator<variant_37e9> {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { list_24c3::size(val).wrapping_add(1) } else { list_24c3::size(val) },
    );
    __Cr_next_T_isize_28_3ffcf::<variant_37e9>(list_24c3::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_string(
    val: *mut string,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __wrap_iter<*mut i8> {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            string::__Cr_size_const_a6eef(val).wrapping_add(1)
        } else {
            string::__Cr_size_const_a6eef(val)
        },
    );
    __Cr_next_T_isize_28_989f9::<i8>(string::__Cr_begin_97e26(val), i as isize)
}

pub unsafe fn internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_3456d<T: Copy>(
    val: *mut __Cr_vector_a38e9<T, allocator<T>>,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __wrap_iter<*mut T> {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            __Cr_vector_a38e9::<T, allocator<T>>::size(val).wrapping_add(1)
        } else {
            __Cr_vector_a38e9::<T, allocator<T>>::size(val)
        },
    );
    __Cr_next_T_isize_28_989f9::<T>(__Cr_vector_a38e9::<T, allocator<T>>::begin(val), i as isize)
}

// Common base for container domains. Provides common APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase<Derived, T, InnerDomainT, U, V, W> {
    pub base: DomainBase<Derived, T, U, __Cr_vector_a38e9<U, allocator<U>>, __Cr_vector_a38e9<T, allocator<T>>>,
    pub inner_: InnerDomainT,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: __Cr_optional_15d95<usize>,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: V,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: V,
    pub manual_dict_provider_: __Cr_optional_695cf<
        __Cr_function_703b7<*mut __Cr_vector_a38e9<T, allocator<T>>, *const __policy_storage>,
        __Cr___optional_move_base_b371d<
            __Cr_function_703b7<*mut __Cr_vector_a38e9<T, allocator<T>>, *const __policy_storage>,
            __Cr___optional_destruct_base_85709<
                __Cr_function_703b7<*mut __Cr_vector_a38e9<T, allocator<T>>, *const __policy_storage>,
            >,
        >,
    >,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: V,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: W,
    pub _of: std::marker::PhantomData<Derived>,
}

pub type ContainerOfImplBase_7ef9 = ContainerOfImplBase<
    AssociativeContainerOfImpl_map_string_Value_0029,
    map_string_Value,
    AggregateOfImpl_22b7,
    list_tuple_string_CopyableAny,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_7ef9_ref_3ac29(this: *mut Self, p1: *const Self) {
        DomainBase_83d0::ctor_DomainBase_83d0_ref(this as *mut DomainBase_83d0, p1 as *const DomainBase_83d0);
        AggregateOfImpl_22b7::internal_ctor_AggregateOfImpl_22b7_ref_df30e(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_67f72::__Cr_ctor_optional_function_fn_ref_c0db1(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_7ef9_ref_440d2(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_83d0) = DomainBase_83d0::new_DomainBase_83d0_ref(p1 as *mut DomainBase_83d0);
        AggregateOfImpl_22b7::internal_ctor_AggregateOfImpl_22b7_ref_2f0f4(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_67f72::__Cr_ctor_optional_function_fn_ref_2f473(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_d5b9f(this: *mut Self) {
        __Cr_optional_function_fn_67f72::__Cr_dtor_5a733(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_22b7::internal_dtor_20631(&raw mut (*this).inner_);
        DomainBase_83d0::domain_implementor_dtor_c4257(this as *mut DomainBase_83d0);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_22b7(this: *mut Self, inner: *mut AggregateOfImpl_22b7) {
        *(this as *mut DomainBase_83d0) = DomainBase_83d0::domain_implementor_new_65a05();
        AggregateOfImpl_22b7::internal_ctor_AggregateOfImpl_22b7_ref_2f0f4(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_67f72::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        val: *mut list_tuple_string_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_string_CopyableAny::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_string_CopyableAny::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_string_CopyableAny::size(val)
                    && list_tuple_string_CopyableAny::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_string_CopyableAny::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_tuple_string_CopyableAny::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_tuple_string_CopyableAny::size(val) < Self::max_size(this);
        let can_change = list_tuple_string_CopyableAny::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_string_CopyableAny::erase___list_const_iterator_86c4(
                    val,
                    __list_const_iterator::<tuple_string_CopyableAny>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_string_CopyableAny>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                AssociativeContainerOfImpl_map_string_Value_0029::GrowOne_list_tuple_string_CopyableAny_ref(
                    Self::Self_(this),
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                AssociativeContainerOfImpl_map_string_Value_0029::MutateElement_list_tuple_string_CopyableAny_ref(
                    Self::Self_(this),
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_string_CopyableAny>(
                        val,
                        include_end::kNo,
                        prng,
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_tuple_string_CopyableAny_ref(
        ret: *mut map_string_Value,
        this: *const Self,
        value: *const list_tuple_string_CopyableAny,
    ) {
        map_string_Value::ctor(ret);
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_string_CopyableAny::begin_const(value);
        let end_1 = list_tuple_string_CopyableAny::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_string_CopyableAny>(begin_1, end_1) {
            let v = begin_1.op_deref();
            {
                rt::temp!(t_1, pair<string, Value>);
                map_string_Value::insert_pair_string_Value_0___map_const_iterator_7e62(
                    ret,
                    __map_const_iterator::<__tree_const_iterator_6732>::__Cr_new_T_d1179(map_string_Value::end::<
                        __tree_node_40e4,
                    >(ret)),
                    {
                        AggregateOfImpl_22b7::GetValue_tuple_string_CopyableAny_ref(
                            t_1.p(),
                            &raw const (*this).inner_,
                            v,
                        );
                        t_1.live()
                    },
                );
            }
            __list_const_iterator::<tuple_string_CopyableAny>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_map_string_Value_ref(
        ret: *mut __Cr_optional_695cf<
            list_tuple_string_CopyableAny,
            __optional_move_base_list_tuple_string_CopyableAny_0,
        >,
        this: *const Self,
        value: *const map_string_Value,
    ) {
        rt::local!(copus_value, list_tuple_string_CopyableAny);
        list_tuple_string_CopyableAny::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        let mut begin_1 = map_string_Value::begin_const::<__tree_node_40e4>(value);
        let end_1 = map_string_Value::end_const::<__tree_node_40e4>(value);
        while __Cr_op_ne_T_T_02a41::<string, Value, __tree_node_40e4>(begin_1, end_1) {
            {
                let elem =
                    __map_const_iterator::<__tree_const_iterator_6732>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
                let mut inner_value = rt::room!(__Cr_optional_695cf<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>);
                {
                    rt::temp!(t_1, pair<string, Value>);
                    pair::<string, Value>::ctor_const_string_Value_0(t_1.p(), elem);
                    AggregateOfImpl_22b7::FromValue_pair_string_Value_ref(
                        &raw mut inner_value,
                        &raw const (*this).inner_,
                        t_1.live(),
                    );
                }
                let _inner_value = rt::guard(&raw mut inner_value);
                if !__Cr_optional_695cf::<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>::__Cr_to_bool_const_a5a8d(&raw const inner_value) {
                    *ret = __Cr_optional_695cf::<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                    return;
                }
                list_tuple_string_CopyableAny::__Cr_push_back_tuple_string_CopyableAny_ref_c2223(copus_value, __Cr_optional_695cf::<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>::__Cr_op_deref_a3bed(&raw mut inner_value));
            }
            __map_const_iterator::<__tree_const_iterator_6732>::op_inc(&raw mut begin_1);
        }
        __Cr_optional_695cf::<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>::__Cr_ctor_T_389_48c77(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_47558(
        ret: *mut __Cr_optional_695cf<
            list_tuple_string_CopyableAny,
            __optional_move_base_list_tuple_string_CopyableAny_0,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<
                    list_tuple_string_CopyableAny,
                    __optional_move_base_list_tuple_string_CopyableAny_0,
                >::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_tuple_string_CopyableAny);
            list_tuple_string_CopyableAny::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem = rt::room!(__Cr_optional_695cf<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>);
                    AggregateOfImpl_22b7::internal_ParseCorpus_IRObject_ref_const_9d086(
                        &raw mut parsed_elem,
                        &raw const (*this).inner_,
                        elem,
                    );
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if __Cr_optional_695cf::<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>::__Cr_to_bool_const_a5a8d(&raw const parsed_elem) {
                        list_tuple_string_CopyableAny::insert___list_const_iterator_86c4(res, __list_const_iterator::<tuple_string_CopyableAny>::__Cr_new_T_0113b(list_tuple_string_CopyableAny::end(res)), __Cr_optional_695cf::<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>::__Cr_op_deref_6c06b(&raw mut parsed_elem));
                    } else {
                        *ret = __Cr_optional_695cf::<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                        return;
                    }
                }
            }
            __Cr_optional_695cf::<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_tuple_string_CopyableAny_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list_tuple_string_CopyableAny,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_tuple_string_CopyableAny::begin_const(v);
        let end_1 = list_tuple_string_CopyableAny::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<tuple_string_CopyableAny>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_22b7::SerializeCorpus_tuple_string_CopyableAny_ref(
                    t_1.p(),
                    &raw const (*this).inner_,
                    elem,
                );
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<tuple_string_CopyableAny>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_tuple_string_CopyableAny_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_tuple_string_CopyableAny,
    ) {
        // Check size.
        if list_tuple_string_CopyableAny::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_tuple_string_CopyableAny::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_tuple_string_CopyableAny::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_tuple_string_CopyableAny::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_tuple_string_CopyableAny::begin_const(corpus_value);
        let end_1 = list_tuple_string_CopyableAny::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_string_CopyableAny>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_22b7::ValidateCorpusValue_tuple_string_CopyableAny_ref(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<tuple_string_CopyableAny>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_9389 = ContainerOfImplBase<
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    set_i32,
    InRangeImpl<i32>,
    list_i32,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_9389_ref_93fab(this: *mut Self, p1: *const Self) {
        DomainBase_ee10::ctor_DomainBase_ee10_ref(this as *mut DomainBase_ee10, p1 as *const DomainBase_ee10);
        InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_e14d0(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_69778::__Cr_ctor_optional_function_fn_ref_2f27d(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_9389_ref_416a3(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_ee10) = DomainBase_ee10::new_DomainBase_ee10_ref(p1 as *mut DomainBase_ee10);
        InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_69778::__Cr_ctor_optional_function_fn_ref_4585c(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_b0a8a(this: *mut Self) {
        __Cr_optional_function_fn_69778::__Cr_dtor_fe728(&raw mut (*this).manual_dict_provider_);
        InRangeImpl::<i32>::internal_dtor_48646(&raw mut (*this).inner_);
        DomainBase_ee10::domain_implementor_dtor_fc956(this as *mut DomainBase_ee10);
    }

    // Some container mutation only applies to vector or string types which do
    // not have a custom corpus type.
    pub const internal_is_vector_or_string_73b0b: bool =
        !DomainBase_ee10::has_custom_corpus_type && is_vector_v_set_i32;

    // The current implementation of container dictionary only supports
    // vector or string container value_type, whose InnerDomain is
    // an `ArbitraryImpl<T2>` where T2 is an integral type.
    pub const internal_container_has_memory_dict_62fd1: bool = Self::internal_is_vector_or_string_73b0b;

    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_i32_001b2(this: *mut Self, inner: *mut InRangeImpl<i32>) {
        *(this as *mut DomainBase_ee10) = DomainBase_ee10::domain_implementor_new_78b6c();
        InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_69778::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_i32_ref(
        this: *mut Self,
        val: *mut list_i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_i32::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_i32::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_i32::size(val) && list_i32::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_i32::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_i32::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_i32::size(val) < Self::max_size(this);
        let can_change = list_i32::size(val) != 0;
        let can_use_memory_dict = !only_shrink
            && Self::internal_container_has_memory_dict_62fd1
            && can_change
            && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_i32::erase(
                    val,
                    __list_const_iterator::<i32>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<i32>(val, include_end::kNo, prng),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::GrowOne(Self::Self_(this), val, prng);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::MutateElement(
                    Self::Self_(this),
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<i32>(val, include_end::kNo, prng),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_i32_ref(ret: *mut set_i32, this: *const Self, value: *const list_i32) {
        set_i32::ctor(ret);
        let _result = rt::guard(ret);
        let mut begin_1 = list_i32::begin_const(value);
        let end_1 = list_i32::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<i32>(begin_1, end_1) {
            let v = begin_1.op_deref();
            set_i32::insert___tree_const_iterator_i32_50d3(
                ret,
                set_i32::__Cr_end_f4c17::<__Cr___tree_node_51565<i32, i32>>(ret),
                &mut DomainBase_InRangeImpl_i32_i32::GetValue(
                    &raw const (*this).inner_ as *const DomainBase_InRangeImpl_i32_i32,
                    *v,
                ),
            );
            __list_const_iterator::<i32>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_set_i32_ref(
        ret: *mut __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>,
        this: *const Self,
        value: *const set_i32,
    ) {
        rt::local!(copus_value, list_i32);
        list_i32::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        let mut begin_1 = set_i32::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<i32, i32>>(value);
        let end_1 = set_i32::__Cr_end_const_3a711::<__Cr___tree_node_51565<i32, i32>>(value);
        while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32, i32>>(begin_1, end_1) {
            let elem = __tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const begin_1);
            let mut inner_value = DomainBase_InRangeImpl_i32_i32::FromValue(
                &raw const (*this).inner_ as *const DomainBase_InRangeImpl_i32_i32,
                *elem,
            );
            if !inner_value.__Cr_to_bool_const_b2e93() {
                *ret =
                    __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_i32::__Cr_push_back_i32_ref_5a43b(
                copus_value,
                __Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut inner_value),
            );
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_1);
        }
        __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_ctor_T_389_48c77(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_b5fb0(
        ret: *mut __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret =
                    __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_i32);
            list_i32::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem =
                    DomainBase_InRangeImpl_i32_i32::domain_implementor_ParseCorpus_IRObject_ref_const_7e5bb(
                        &raw const (*this).inner_ as *const DomainBase_InRangeImpl_i32_i32,
                        elem,
                    );
                if parsed_elem.__Cr_to_bool_const_b2e93() {
                    list_i32::insert___list_const_iterator_i32_void_ptr(
                        res,
                        __list_const_iterator::<i32>::__Cr_new_T_0113b(list_i32::end(res)),
                        __Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut parsed_elem),
                    );
                } else {
                    *ret = __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_new_nullopt_t_77985(
                        nullopt,
                    );
                    return;
                }
            }
            __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_i32_ref(ret: *mut IRObject, this: *const Self, v: *const list_i32) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_i32::begin_const(v);
        let end_1 = list_i32::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<i32>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_1.p(),
                    &raw const (*this).inner_ as *const DomainBase_InRangeImpl_i32_i32,
                    *elem,
                );
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<i32>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_i32_ref(ret: *mut Status, this: *const Self, corpus_value: *const list_i32) {
        // Check size.
        if list_i32::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_i32::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_i32::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_i32::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_i32::begin_const(corpus_value);
        let end_1 = list_i32::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<i32>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                InRangeImpl::<i32>::ValidateCorpusValue_i32_ref(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<i32>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_80f1 = ContainerOfImplBase<
    SequenceContainerOfImpl_string_ArbitraryImpl_i8,
    string,
    ArbitraryImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_DictionaryEntry_string,
>;

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_80f1_ref_3ea7c(this: *mut Self, p1: *const Self) {
        DomainBase_9fdc::domain_implementor_ctor_T_e23cb(this as *mut DomainBase_9fdc, p1 as *const DomainBase_9fdc);
        ArbitraryImpl::<i8>::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary::<string>::ctor_ContainerDictionary_string_ref(
            &raw mut (*this).temporary_dict_,
            &raw const (*p1).temporary_dict_,
        );
        ContainerDictionary::<string>::ctor_ContainerDictionary_string_ref(
            &raw mut (*this).manual_dict_,
            &raw const (*p1).manual_dict_,
        );
        __Cr_optional_function_fn_77e64::__Cr_ctor_optional_function_fn_ref_4e65e(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary::<string>::ctor_ContainerDictionary_string_ref(
            &raw mut (*this).permanent_dict_,
            &raw const (*p1).permanent_dict_,
        );
        optional_DictionaryEntry_string::__Cr_ctor_optional_DictionaryEntry_string_ref_974f4(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_80f1_ref_80910(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9fdc) = DomainBase_9fdc::domain_implementor_new_T_04887(p1 as *mut DomainBase_9fdc);
        (*this).inner_ = ArbitraryImpl::<i8>::new_ArbitraryImpl_i8_ref(&raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = ContainerDictionary::<string>::new_T(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ = ContainerDictionary::<string>::new_T(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_77e64::__Cr_ctor_optional_function_fn_ref_85b79(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = ContainerDictionary::<string>::new_T(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_string::__Cr_ctor_optional_DictionaryEntry_string_ref_aed1f(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_a4a6f(this: *mut Self) {
        optional_DictionaryEntry_string::__Cr_dtor_03a7d(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary::<string>::internal_dtor_f2847(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_77e64::__Cr_dtor_4cf03(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary::<string>::internal_dtor_f2847(&raw mut (*this).manual_dict_);
        ContainerDictionary::<string>::internal_dtor_f2847(&raw mut (*this).temporary_dict_);
        ArbitraryImpl::<i8>::internal_dtor_2c1b3(&raw mut (*this).inner_);
        DomainBase_9fdc::domain_implementor_dtor_2c481(this as *mut DomainBase_9fdc);
    }

    pub const internal_is_vector_or_string_5c2a8: bool = !has_custom_corpus_type;

    pub const internal_container_has_memory_dict_6515f: bool = Self::internal_is_vector_or_string_5c2a8;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut DomainBase_9fdc) = DomainBase_9fdc::domain_implementor_new_d305d();
        (*this).inner_ = ArbitraryImpl::<i8>::internal_new_261c0();
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary::<string>::new();
        (*this).manual_dict_ = ContainerDictionary::<string>::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_77e64::__Cr_new_5e35f();
        (*this).permanent_dict_ = ContainerDictionary::<string>::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_string::__Cr_new_nullopt_t_77985(nullopt);
    }

    #[inline]
    pub unsafe fn internal_Mutate_string_ref_BitGenRef_MutationMetadata_ref_bool_2522b(
        this: *mut Self,
        val: *mut string,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_string::__Cr_op_assign_nullopt_t_86729(
            &raw mut (*this).permanent_dict_candidate_,
            nullopt,
        );
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > string::__Cr_size_const_a6eef(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                string::__Cr_size_const_a6eef(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= string::__Cr_size_const_a6eef(val)
                    && string::__Cr_size_const_a6eef(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        string::__Cr_size_const_a6eef(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = string::__Cr_size_const_a6eef(val) > Self::min_size(this);
        let can_grow = !only_shrink && string::__Cr_size_const_a6eef(val) < Self::max_size(this);
        let can_change = string::__Cr_size_const_a6eef(val) != 0;
        let can_use_memory_dict = !only_shrink
            && Self::internal_container_has_memory_dict_6515f
            && can_change
            && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk_string(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = ArbitraryImpl::<i8>::internal_Init_BitGenRef_7a202(&raw mut (*this).inner_, prng);
                InsertRandomChunk_string_i8(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if string::__Cr_size_const_a6eef(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        string::__Cr_size_const_a6eef(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset =
                    ChooseOffset(string::__Cr_size_const_a6eef(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start =
                    __Cr_next_T_isize_28_989f9::<i8>(string::__Cr_begin_97e26(val), change_offset as isize);
                let it_end = __Cr_next_T_isize_28_989f9::<i8>(it_start, changes as isize);
                while !__Cr_op_eq_T_T_bc68b::<i8>(it_start, it_end) {
                    SequenceContainerOfImplBase_727b::internal_MutateElement_string_ref_BitGenRef_MutationMetadata_ref_bool__6b8ab(Self::Self_(this) as *mut SequenceContainerOfImplBase_727b, val, prng, metadata, only_shrink, it_start);
                    it_start = __Cr_next_T_isize_28_989f9::<i8>(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                rt::local!(old_val, string);
                string::__Cr_ctor_string_ref_366d5(old_val, val);
                let _old_val = rt::guard(old_val);
                let mut mutated = MemoryDictionaryMutation_string(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::internal_GetManualDict_7dbcd(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::internal_ValidateCorpusValue_string_ref_const_1121f(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    string::__Cr_op_assign_string_ref_7549b(val, old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_727b::internal_MutateElement_string_ref_BitGenRef_MutationMetadata_ref_bool__6b8ab(Self::Self_(this) as *mut SequenceContainerOfImplBase_727b, val, prng, metadata, only_shrink, ChoosePosition_string(val, include_end::kNo, prng));
                }
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ValidateCorpusValue_string_ref_const_1121f(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const string,
    ) {
        // Check size.
        if string::__Cr_size_const_a6eef(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, string::__Cr_size_const_a6eef(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && string::__Cr_size_const_a6eef(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, string::__Cr_size_const_a6eef(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in
            rt::each(string::__Cr_begin_const_a7072(corpus_value).__i_, string::__Cr_end_const_83253(corpus_value).__i_)
        {
            let mut s = rt::room!(Status);
            ArbitraryImpl::<i8>::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::local!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    StrCat(
                        t_11.p(),
                        {
                            t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_13
                        },
                        {
                            AlphaNum::ctor(t_12, i);
                            t_12
                        },
                    );
                    Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_1892 = ContainerOfImplBase<
    SequenceContainerOfImpl_string_InRangeImpl_i8,
    string,
    InRangeImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_DictionaryEntry_string,
>;

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_1892_ref_9af84(this: *mut Self, p1: *const Self) {
        DomainBase_1034::domain_implementor_ctor_T_e23cb(this as *mut DomainBase_1034, p1 as *const DomainBase_1034);
        InRangeImpl::<i8>::internal_ctor_InRangeImpl_i8_ref_24541(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary::<string>::ctor_ContainerDictionary_string_ref(
            &raw mut (*this).temporary_dict_,
            &raw const (*p1).temporary_dict_,
        );
        ContainerDictionary::<string>::ctor_ContainerDictionary_string_ref(
            &raw mut (*this).manual_dict_,
            &raw const (*p1).manual_dict_,
        );
        __Cr_optional_function_fn_77e64::__Cr_ctor_optional_function_fn_ref_4e65e(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary::<string>::ctor_ContainerDictionary_string_ref(
            &raw mut (*this).permanent_dict_,
            &raw const (*p1).permanent_dict_,
        );
        optional_DictionaryEntry_string::__Cr_ctor_optional_DictionaryEntry_string_ref_974f4(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_1892_ref_00ae6(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_1034) = DomainBase_1034::domain_implementor_new_T_04887(p1 as *mut DomainBase_1034);
        InRangeImpl::<i8>::internal_ctor_InRangeImpl_i8_ref_d4002(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = ContainerDictionary::<string>::new_T(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ = ContainerDictionary::<string>::new_T(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_77e64::__Cr_ctor_optional_function_fn_ref_85b79(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = ContainerDictionary::<string>::new_T(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_string::__Cr_ctor_optional_DictionaryEntry_string_ref_aed1f(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_89c6b(this: *mut Self) {
        optional_DictionaryEntry_string::__Cr_dtor_03a7d(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary::<string>::internal_dtor_f2847(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_77e64::__Cr_dtor_4cf03(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary::<string>::internal_dtor_f2847(&raw mut (*this).manual_dict_);
        ContainerDictionary::<string>::internal_dtor_f2847(&raw mut (*this).temporary_dict_);
        InRangeImpl::<i8>::internal_dtor_8e6f1(&raw mut (*this).inner_);
        DomainBase_1034::domain_implementor_dtor_2c481(this as *mut DomainBase_1034);
    }

    pub const internal_is_vector_or_string_8663d: bool = !has_custom_corpus_type;

    pub const internal_container_has_memory_dict_752b7: bool = Self::internal_is_vector_or_string_8663d;

    #[inline]
    pub unsafe fn ctor_InRangeImpl_i8(this: *mut Self, inner: *mut InRangeImpl<i8>) {
        *(this as *mut DomainBase_1034) = DomainBase_1034::domain_implementor_new_4f28e();
        InRangeImpl::<i8>::internal_ctor_InRangeImpl_i8_ref_d4002(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary::<string>::new();
        (*this).manual_dict_ = ContainerDictionary::<string>::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_77e64::__Cr_new_5e35f();
        (*this).permanent_dict_ = ContainerDictionary::<string>::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_string::__Cr_new_nullopt_t_77985(nullopt);
    }

    #[inline]
    pub unsafe fn internal_Mutate_string_ref_BitGenRef_MutationMetadata_ref_bool_e7e76(
        this: *mut Self,
        val: *mut string,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_string::__Cr_op_assign_nullopt_t_86729(
            &raw mut (*this).permanent_dict_candidate_,
            nullopt,
        );
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > string::__Cr_size_const_a6eef(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                string::__Cr_size_const_a6eef(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= string::__Cr_size_const_a6eef(val)
                    && string::__Cr_size_const_a6eef(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        string::__Cr_size_const_a6eef(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = string::__Cr_size_const_a6eef(val) > Self::min_size(this);
        let can_grow = !only_shrink && string::__Cr_size_const_a6eef(val) < Self::max_size(this);
        let can_change = string::__Cr_size_const_a6eef(val) != 0;
        let can_use_memory_dict = !only_shrink
            && Self::internal_container_has_memory_dict_752b7
            && can_change
            && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk_string(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = InRangeImpl::<i8>::internal_Init_BitGenRef_7a4ff(&raw mut (*this).inner_, prng);
                InsertRandomChunk_string_i8(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if string::__Cr_size_const_a6eef(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        string::__Cr_size_const_a6eef(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset =
                    ChooseOffset(string::__Cr_size_const_a6eef(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start =
                    __Cr_next_T_isize_28_989f9::<i8>(string::__Cr_begin_97e26(val), change_offset as isize);
                let it_end = __Cr_next_T_isize_28_989f9::<i8>(it_start, changes as isize);
                while !__Cr_op_eq_T_T_bc68b::<i8>(it_start, it_end) {
                    SequenceContainerOfImplBase_3606::internal_MutateElement_string_ref_BitGenRef_MutationMetadata_ref_bool__66e7f(Self::Self_(this) as *mut SequenceContainerOfImplBase_3606, val, prng, metadata, only_shrink, it_start);
                    it_start = __Cr_next_T_isize_28_989f9::<i8>(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                rt::local!(old_val, string);
                string::__Cr_ctor_string_ref_366d5(old_val, val);
                let _old_val = rt::guard(old_val);
                let mut mutated = MemoryDictionaryMutation_string(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::internal_GetManualDict_7dbcd(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::internal_ValidateCorpusValue_string_ref_const_4af4c(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    string::__Cr_op_assign_string_ref_7549b(val, old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_3606::internal_MutateElement_string_ref_BitGenRef_MutationMetadata_ref_bool__66e7f(Self::Self_(this) as *mut SequenceContainerOfImplBase_3606, val, prng, metadata, only_shrink, ChoosePosition_string(val, include_end::kNo, prng));
                }
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ValidateCorpusValue_string_ref_const_4af4c(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const string,
    ) {
        // Check size.
        if string::__Cr_size_const_a6eef(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, string::__Cr_size_const_a6eef(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && string::__Cr_size_const_a6eef(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, string::__Cr_size_const_a6eef(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in
            rt::each(string::__Cr_begin_const_a7072(corpus_value).__i_, string::__Cr_end_const_83253(corpus_value).__i_)
        {
            let mut s = rt::room!(Status);
            InRangeImpl::<i8>::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::local!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    StrCat(
                        t_11.p(),
                        {
                            t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_13
                        },
                        {
                            AlphaNum::ctor(t_12, i);
                            t_12
                        },
                    );
                    Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_69ee = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_Value_Domain_Value,
    __Cr_vector_Value_e452e,
    Domain<Value>,
    list_CopyableAny,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_69ee_ref_22d68(this: *mut Self, p1: *const Self) {
        DomainBase_5dd0::ctor_DomainBase_5dd0_ref(this as *mut DomainBase_5dd0, p1 as *const DomainBase_5dd0);
        Domain::<Value>::ctor::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_dd1ea::__Cr_ctor_optional_function_fn_ref_123d5(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_69ee_ref_5ab97(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_5dd0) = DomainBase_5dd0::new_DomainBase_5dd0_ref(p1 as *mut DomainBase_5dd0);
        Domain::<Value>::ctor::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_dd1ea::__Cr_ctor_optional_function_fn_ref_cdf71(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_af62d(this: *mut Self) {
        __Cr_optional_function_fn_dd1ea::__Cr_dtor_f9866(&raw mut (*this).manual_dict_provider_);
        Domain::<Value>::dtor::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut (*this).inner_);
        DomainBase_5dd0::domain_implementor_dtor_cdb83(this as *mut DomainBase_5dd0);
    }

    #[inline]
    pub unsafe fn ctor_Domain_Value(this: *mut Self, inner: *mut Domain<Value>) {
        *(this as *mut DomainBase_5dd0) = DomainBase_5dd0::domain_implementor_new_b3ceb();
        Domain::<Value>::ctor::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_dd1ea::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn internal_Mutate_list_CopyableAny_ref_BitGenRef_MutationMetadata_b6246(
        this: *mut Self,
        val: *mut list_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_CopyableAny::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_CopyableAny::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_CopyableAny::size(val)
                    && list_CopyableAny::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_CopyableAny::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_CopyableAny::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_CopyableAny::size(val) < Self::max_size(this);
        let can_change = list_CopyableAny::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_CopyableAny::erase___list_const_iterator_CopyableAny_void_ptr(
                    val,
                    __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<CopyableAny>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_b9c3::internal_GrowOne_list_CopyableAny_ref_BitGenRef_e1c61(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_b9c3,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_b9c3::internal_MutateElement_list_CopyableAny_ref_BitGenRef_MutationMetadata_752b1(Self::Self_(this) as *mut SequenceContainerOfImplBase_b9c3, val, prng, metadata, only_shrink, internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<CopyableAny>(val, include_end::kNo, prng));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetValue_list_CopyableAny_ref_const_06e35(
        ret: *mut __Cr_vector_Value_e452e,
        this: *const Self,
        value: *const list_CopyableAny,
    ) {
        *ret = __Cr_vector_Value_e452e::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_CopyableAny::begin_const(value);
        let end_1 = list_CopyableAny::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            let v = begin_1.op_deref();
            {
                rt::temp!(t_1, Value);
                __Cr_vector_Value_e452e::insert___wrap_iter_const_Value_ptr(
                    ret,
                    __wrap_iter::<*const Value>::new_T_56(__Cr_vector_Value_e452e::end(ret)),
                    {
                        Domain::<Value>::fuzztest_GetValue_CopyableAny_ref_const_9e2d5(
                            t_1.p(),
                            &raw const (*this).inner_,
                            v,
                        );
                        t_1.live()
                    },
                );
            }
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_Value_ref(
        ret: *mut __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>,
        this: *const Self,
        value: *const __Cr_vector_Value_e452e,
    ) {
        rt::local!(copus_value, list_CopyableAny);
        list_CopyableAny::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in
            rt::each(__Cr_vector_Value_e452e::begin_const(value).__i_, __Cr_vector_Value_e452e::end_const(value).__i_)
        {
            let mut inner_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            Domain::<Value>::FromValue::<
                unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
                unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
            >(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const inner_value,
            ) {
                *ret = __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_CopyableAny::__Cr_push_back_CopyableAny_ref_2204a(
                copus_value,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_value,
                ),
            );
        }
        __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_ctor_T_389_48c77(
            ret,
            copus_value,
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_fab4b(
        ret: *mut __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_CopyableAny);
            list_CopyableAny::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem =
                        rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
                    Domain::<Value>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
                        &raw mut parsed_elem,
                        &raw const (*this).inner_,
                        elem,
                    );
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                        &raw const parsed_elem,
                    ) {
                        list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                            res,
                            __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(list_CopyableAny::end(res)),
                            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                                &raw mut parsed_elem,
                            ),
                        );
                    } else {
                        *ret = __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                        return;
                    }
                }
            }
            __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_ctor_T_389_48c77(
                ret, res,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_SerializeCorpus_list_CopyableAny_ref_const_19d53(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list_CopyableAny,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_CopyableAny::begin_const(v);
        let end_1 = list_CopyableAny::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                Domain::<Value>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_1.p(),
                    &raw const (*this).inner_,
                    elem,
                );
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn internal_ValidateCorpusValue_list_CopyableAny_ref_const_0ee33(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_CopyableAny,
    ) {
        // Check size.
        if list_CopyableAny::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_CopyableAny::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_CopyableAny::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_CopyableAny::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_CopyableAny::begin_const(corpus_value);
        let end_1 = list_CopyableAny::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_1da4 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    vector_i32,
    InRangeImpl<i32>,
    vector_i32,
    ContainerDictionary<vector_i32>,
    optional_DictionaryEntry_vector_i32,
>;

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_1da4_ref_10e09(this: *mut Self, p1: *const Self) {
        DomainBase_ca60::ctor_DomainBase_ca60_ref(this as *mut DomainBase_ca60, p1 as *const DomainBase_ca60);
        InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_e14d0(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary::<vector_i32>::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        ContainerDictionary::<vector_i32>::ctor(&raw mut (*this).manual_dict_, &raw const (*p1).manual_dict_);
        __Cr_optional_function_fn_ecb0b::__Cr_ctor_optional_function_fn_ref_925fa(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary::<vector_i32>::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_i32::__Cr_ctor_T_a4283(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_1da4_ref_e2198(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_ca60) = DomainBase_ca60::new_DomainBase_ca60_ref(p1 as *mut DomainBase_ca60);
        InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = ContainerDictionary::<vector_i32>::new_T(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ = ContainerDictionary::<vector_i32>::new_T(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_ecb0b::__Cr_ctor_optional_function_fn_ref_07e36(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = ContainerDictionary::<vector_i32>::new_T(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_i32::__Cr_ctor_T_df635(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_7d068(this: *mut Self) {
        optional_DictionaryEntry_vector_i32::__Cr_dtor_73f19(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary::<vector_i32>::internal_dtor_b50af(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_ecb0b::__Cr_dtor_e8a98(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary::<vector_i32>::internal_dtor_b50af(&raw mut (*this).manual_dict_);
        ContainerDictionary::<vector_i32>::internal_dtor_b50af(&raw mut (*this).temporary_dict_);
        InRangeImpl::<i32>::internal_dtor_48646(&raw mut (*this).inner_);
        DomainBase_ca60::domain_implementor_dtor_44cf6(this as *mut DomainBase_ca60);
    }

    pub const internal_is_vector_or_string_41361: bool = !has_custom_corpus_type && is_vector_v;

    pub const internal_container_has_memory_dict_bab2f: bool = Self::internal_is_vector_or_string_41361;

    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_i32_a5548(this: *mut Self, inner: *mut InRangeImpl<i32>) {
        *(this as *mut DomainBase_ca60) = DomainBase_ca60::domain_implementor_new_a9a59();
        InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary::<vector_i32>::new();
        (*this).manual_dict_ = ContainerDictionary::<vector_i32>::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_ecb0b::__Cr_new_5e35f();
        (*this).permanent_dict_ = ContainerDictionary::<vector_i32>::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_vector_i32::__Cr_new_nullopt_t_77985(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_vector_i32_ref(
        this: *mut Self,
        val: *mut vector_i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_vector_i32::__Cr_op_assign_nullopt_t_d51e9(
            &raw mut (*this).permanent_dict_candidate_,
            nullopt,
        );
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > vector_i32::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                vector_i32::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= vector_i32::size(val) && vector_i32::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        vector_i32::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = vector_i32::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && vector_i32::size(val) < Self::max_size(this);
        let can_change = vector_i32::size(val) != 0;
        let can_use_memory_dict = !only_shrink
            && Self::internal_container_has_memory_dict_bab2f
            && can_change
            && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk::<i32>(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = InRangeImpl::<i32>::internal_Init_BitGenRef_77b4f(&raw mut (*this).inner_, prng);
                InsertRandomChunk::<i32>(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if vector_i32::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        vector_i32::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset = ChooseOffset(vector_i32::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = __Cr_next_T_isize_28_989f9::<i32>(vector_i32::begin(val), change_offset as isize);
                let it_end = __Cr_next_T_isize_28_989f9::<i32>(it_start, changes as isize);
                while !__Cr_op_eq_T_T_bc68b::<i32>(it_start, it_end) {
                    SequenceContainerOfImplBase_4cf3::MutateElement_vector_i32_ref(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_4cf3,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = __Cr_next_T_isize_28_989f9::<i32>(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                rt::local!(old_val, vector_i32);
                vector_i32::__Cr_ctor_T_b7b0f(old_val, val);
                let _old_val = rt::guard(old_val);
                let mut mutated = MemoryDictionaryMutation_vector_i32(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::internal_GetManualDict_c6371(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::ValidateCorpusValue_vector_i32_ref(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    vector_i32::__Cr_op_assign_T_3184f(val, old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_4cf3::MutateElement_vector_i32_ref(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_4cf3,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_3456d::<i32>(val, include_end::kNo, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary_vector_i32_ref(
        this: *mut Self,
        val: *const vector_i32,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary::<vector_i32>::MatchEntriesFromTableOfRecentCompares_vector_i32_ref(
                &raw mut (*this).temporary_dict_,
                val,
                cmp_tables,
            );
            if __optional_storage_base_DictionaryEntry_vector_i32::__Cr_has_value_const_c7ad7(
                &raw const (*this).permanent_dict_candidate_.base.base.base.base.base,
            ) && ContainerDictionary::<vector_i32>::Size(&raw const (*this).permanent_dict_) < kPermanentDictMaxSize
            {
                ContainerDictionary::<vector_i32>::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    optional_DictionaryEntry_vector_i32::__Cr_op_deref_6c06b(
                        &raw mut (*this).permanent_dict_candidate_,
                    ),
                );
                optional_DictionaryEntry_vector_i32::__Cr_op_assign_nullopt_t_d51e9(
                    &raw mut (*this).permanent_dict_candidate_,
                    nullopt,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_2c1f6(
        ret: *mut __Cr_optional_695cf<vector_i32, __optional_move_base_vector_i32_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        IRObject::ToCorpus_vector_i32(ret, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus_vector_i32_ref(ret: *mut IRObject, this: *const Self, v: *const vector_i32) {
        IRObject::FromCorpus_vector_i32(ret, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_vector_i32_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const vector_i32,
    ) {
        // Check size.
        if vector_i32::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, vector_i32::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && vector_i32::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, vector_i32::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(vector_i32::begin_const(corpus_value).__i_, vector_i32::end_const(corpus_value).__i_) {
            let mut s = rt::room!(Status);
            InRangeImpl::<i32>::ValidateCorpusValue_i32_ref(&raw mut s, &raw const (*this).inner_, elem);
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::local!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    StrCat(
                        t_11.p(),
                        {
                            t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_13
                        },
                        {
                            AlphaNum::ctor(t_12, i);
                            t_12
                        },
                    );
                    Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn internal_GetManualDict_c6371(this: *mut Self) -> *mut ContainerDictionary<vector_i32> {
        if __Cr___optional_storage_base_function_fn_f2428::__Cr_has_value_const_c7ad7(
            &raw const (*this).manual_dict_provider_.base.base.base.base.base,
        ) && !__Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9::<*mut vector_vector_i32, *const __policy_storage>(
            __Cr_optional_function_fn_ecb0b::__Cr_op_deref_6c06b(&raw mut (*this).manual_dict_provider_),
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let mut manual_dict = rt::room!(vector_vector_i32);
            __Cr_function_703b7::<*mut vector_vector_i32, *const __policy_storage>::__Cr_call_const_05d61(
                &raw mut manual_dict,
                __Cr_optional_function_fn_ecb0b::__Cr_op_deref_6c06b(&raw mut (*this).manual_dict_provider_),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::WithDictionary(
                this,
                Span::<vector_i32, *const vector_i32>::new_T_usize(
                    vector_vector_i32::data(&raw mut manual_dict),
                    vector_vector_i32::size(&raw const manual_dict),
                ),
            );
            __Cr_optional_function_fn_ecb0b::__Cr_op_assign_nullopt_t_2ceaa(
                &raw mut (*this).manual_dict_provider_,
                nullopt,
            );
        }
        &raw mut (*this).manual_dict_
    }
}

pub type ContainerOfImplBase_911b = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    vector_JsType,
    ArbitraryImpl<u8>,
    vector_JsType,
    ContainerDictionary<vector_JsType>,
    optional_DictionaryEntry_vector_u8,
>;

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_911b_ref_7d24b(this: *mut Self, p1: *const Self) {
        DomainBase_1dfc::ctor_DomainBase_1dfc_ref(this as *mut DomainBase_1dfc, p1 as *const DomainBase_1dfc);
        ArbitraryImpl::<u8>::ctor_ArbitraryImpl_u8_ref(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary::<vector_JsType>::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        ContainerDictionary::<vector_JsType>::ctor(&raw mut (*this).manual_dict_, &raw const (*p1).manual_dict_);
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_9ff78(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary::<vector_JsType>::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_u8::__Cr_ctor_T_a4283(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_911b_ref_4e070(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_1dfc) = DomainBase_1dfc::domain_implementor_new_T_23971(p1 as *mut DomainBase_1dfc);
        (*this).inner_ = ArbitraryImpl::<u8>::new_ArbitraryImpl_u8_ref(&raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = ContainerDictionary::<vector_JsType>::new_T(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ = ContainerDictionary::<vector_JsType>::new_T(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_891e7(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = ContainerDictionary::<vector_JsType>::new_T(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_u8::__Cr_ctor_T_df635(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_df04e(this: *mut Self) {
        optional_DictionaryEntry_vector_u8::__Cr_dtor_73f19(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary::<vector_JsType>::internal_dtor_b50af(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_ec40c::__Cr_dtor_fc759(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary::<vector_JsType>::internal_dtor_b50af(&raw mut (*this).manual_dict_);
        ContainerDictionary::<vector_JsType>::internal_dtor_b50af(&raw mut (*this).temporary_dict_);
        ArbitraryImpl::<u8>::internal_dtor_619f5(&raw mut (*this).inner_);
        DomainBase_1dfc::domain_implementor_dtor_1c4d7(this as *mut DomainBase_1dfc);
    }

    pub const internal_is_vector_or_string_05a51: bool = !has_custom_corpus_type && is_vector_v;

    pub const internal_container_has_memory_dict_1801f: bool = Self::internal_is_vector_or_string_05a51;

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u8(this: *mut Self, inner: *mut ArbitraryImpl<u8>) {
        *(this as *mut DomainBase_1dfc) = DomainBase_1dfc::domain_implementor_new_c7cbb();
        (*this).inner_ = ArbitraryImpl::<u8>::new_ArbitraryImpl_u8_ref(inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary::<vector_JsType>::new();
        (*this).manual_dict_ = ContainerDictionary::<vector_JsType>::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_ec40c::__Cr_new_5e35f();
        (*this).permanent_dict_ = ContainerDictionary::<vector_JsType>::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_vector_u8::__Cr_new_nullopt_t_77985(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_vector_u8_ref(
        this: *mut Self,
        val: *mut vector_JsType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_vector_u8::__Cr_op_assign_nullopt_t_d51e9(
            &raw mut (*this).permanent_dict_candidate_,
            nullopt,
        );
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > vector_JsType::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                vector_JsType::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= vector_JsType::size(val)
                    && vector_JsType::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        vector_JsType::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = vector_JsType::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && vector_JsType::size(val) < Self::max_size(this);
        let can_change = vector_JsType::size(val) != 0;
        let can_use_memory_dict = !only_shrink
            && Self::internal_container_has_memory_dict_1801f
            && can_change
            && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk::<u8>(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = ArbitraryImpl::<u8>::internal_Init_BitGenRef_4a400(&raw mut (*this).inner_, prng);
                InsertRandomChunk::<u8>(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if vector_JsType::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        vector_JsType::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset = ChooseOffset(vector_JsType::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = __Cr_next_T_isize_28_989f9::<u8>(vector_JsType::begin(val), change_offset as isize);
                let it_end = __Cr_next_T_isize_28_989f9::<u8>(it_start, changes as isize);
                while !__Cr_op_eq_T_T_bc68b::<u8>(it_start, it_end) {
                    SequenceContainerOfImplBase_d233::MutateElement_vector_u8_ref(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_d233,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = __Cr_next_T_isize_28_989f9::<u8>(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                rt::local!(old_val, vector_JsType);
                vector_JsType::__Cr_ctor_T_b7b0f(old_val, val);
                let _old_val = rt::guard(old_val);
                let mut mutated = MemoryDictionaryMutation_vector_u8(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::internal_GetManualDict_89ad7(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::ValidateCorpusValue(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    vector_JsType::__Cr_op_assign_T_3184f(val, old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_d233::MutateElement_vector_u8_ref(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_d233,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_3456d::<u8>(val, include_end::kNo, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary_vector_u8_ref(
        this: *mut Self,
        val: *const vector_JsType,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary::<vector_JsType>::MatchEntriesFromTableOfRecentCompares_vector_u8_ref(
                &raw mut (*this).temporary_dict_,
                val,
                cmp_tables,
            );
            if __optional_storage_base_DictionaryEntry_vector_u8::__Cr_has_value_const_c7ad7(
                &raw const (*this).permanent_dict_candidate_.base.base.base.base.base,
            ) && ContainerDictionary::<vector_JsType>::Size(&raw const (*this).permanent_dict_)
                < kPermanentDictMaxSize
            {
                ContainerDictionary::<vector_JsType>::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    optional_DictionaryEntry_vector_u8::__Cr_op_deref_6c06b(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_DictionaryEntry_vector_u8::__Cr_op_assign_nullopt_t_d51e9(
                    &raw mut (*this).permanent_dict_candidate_,
                    nullopt,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_31ec5(
        ret: *mut __Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        IRObject::ToCorpus_vector_u8(ret, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus_vector_u8_ref(ret: *mut IRObject, this: *const Self, v: *const vector_JsType) {
        IRObject::FromCorpus_vector_u8(ret, v);
    }

    #[inline]
    pub unsafe fn internal_GetManualDict_89ad7(this: *mut Self) -> *mut ContainerDictionary<vector_JsType> {
        if __Cr___optional_storage_base_function_fn_ffc03::__Cr_has_value_const_c7ad7(
            &raw const (*this).manual_dict_provider_.base.base.base.base.base,
        ) && !__Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9::<*mut vector_vector_u8, *const __policy_storage>(
            __Cr_optional_function_fn_ec40c::__Cr_op_deref_6c06b(&raw mut (*this).manual_dict_provider_),
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let mut manual_dict = rt::room!(vector_vector_u8);
            __Cr_function_703b7::<*mut vector_vector_u8, *const __policy_storage>::__Cr_call_const_05d61(
                &raw mut manual_dict,
                __Cr_optional_function_fn_ec40c::__Cr_op_deref_6c06b(&raw mut (*this).manual_dict_provider_),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::WithDictionary(
                this,
                Span::<vector_JsType, *const vector_JsType>::new_T_usize(
                    vector_vector_u8::data(&raw mut manual_dict),
                    vector_vector_u8::size(&raw const manual_dict),
                ),
            );
            __Cr_optional_function_fn_ec40c::__Cr_op_assign_nullopt_t_98fcc(
                &raw mut (*this).manual_dict_provider_,
                nullopt,
            );
        }
        &raw mut (*this).manual_dict_
    }
}

pub type ContainerOfImplBase_d4a7 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_u8_7bbb,
    vector_JsType,
    internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    list_tuple_i8,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_d4a7_ref_fd23b(this: *mut Self, p1: *const Self) {
        DomainBase_5831::domain_implementor_ctor_T_91025(this as *mut DomainBase_5831, p1 as *const DomainBase_5831);
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_9b115(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_9ff78(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_d4a7_ref_7ad74(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_5831) = DomainBase_5831::domain_implementor_new_T_23971(p1 as *mut DomainBase_5831);
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_be131(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_891e7(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_1fd36(this: *mut Self) {
        __Cr_optional_function_fn_ec40c::__Cr_dtor_fc759(&raw mut (*this).manual_dict_provider_);
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_dtor_e1b3d(&raw mut (*this).inner_);
        DomainBase_5831::domain_implementor_dtor_5abaf(this as *mut DomainBase_5831);
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_3c6d4(
        this: *mut Self,
        inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    ) {
        *(this as *mut DomainBase_5831) = DomainBase_5831::domain_implementor_new_0ed38();
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_be131(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_ec40c::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn internal_Mutate_list_tuple_i8_ref_BitGenRef_MutationMetadata_re_d5f7e(
        this: *mut Self,
        val: *mut list_tuple_i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_i8::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_i8::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_i8::size(val)
                    && list_tuple_i8::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_i8::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_tuple_i8::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_tuple_i8::size(val) < Self::max_size(this);
        let can_change = list_tuple_i8::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_i8::erase(
                    val,
                    __list_const_iterator::<__Cr_tuple_39ed7<i8>>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<__Cr_tuple_39ed7<i8>>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_03ff::internal_GrowOne_list_tuple_i8_ref_BitGenRef_c97c0(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_03ff,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_03ff::MutateElement_list_tuple_i8_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_03ff,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<__Cr_tuple_39ed7<i8>>(
                        val,
                        include_end::kNo,
                        prng,
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetValue_list_tuple_i8_ref_const_c111f(
        ret: *mut vector_JsType,
        this: *const Self,
        value: *const list_tuple_i8,
    ) {
        *ret = vector_JsType::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_i8::begin_const(value);
        let end_1 = list_tuple_i8::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<i8>>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_JsType::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(ret)),
                &mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_GetValue_tuple_i8_ref_const_da7f8(
                    &raw const (*this).inner_,
                    v,
                ),
            );
            __list_const_iterator::<__Cr_tuple_39ed7<i8>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }
}

pub type ContainerOfImplBase_128c = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_u8_8317,
    vector_JsType,
    MapImpl_Lambda_06ff,
    list_ff33,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_128c_ref_dee66(this: *mut Self, p1: *const Self) {
        DomainBase_70c2::domain_implementor_ctor_T_91025(this as *mut DomainBase_70c2, p1 as *const DomainBase_70c2);
        MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_4b329(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_9ff78(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_128c_ref_6a369(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_70c2) = DomainBase_70c2::domain_implementor_new_T_23971(p1 as *mut DomainBase_70c2);
        MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_a0542(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_891e7(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_23a56(this: *mut Self) {
        __Cr_optional_function_fn_ec40c::__Cr_dtor_fc759(&raw mut (*this).manual_dict_provider_);
        MapImpl_Lambda_06ff::internal_dtor_1cbe9(&raw mut (*this).inner_);
        DomainBase_70c2::domain_implementor_dtor_5abaf(this as *mut DomainBase_70c2);
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_06ff(this: *mut Self, inner: *mut MapImpl_Lambda_06ff) {
        *(this as *mut DomainBase_70c2) = DomainBase_70c2::domain_implementor_new_d60b9();
        MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_a0542(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_ec40c::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn internal_Mutate_list_ff33_ref_BitGenRef_MutationMetadata_ref_bo_56d00(
        this: *mut Self,
        val: *mut list_ff33,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_ff33::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_ff33::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_ff33::size(val) && list_ff33::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_ff33::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_ff33::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_ff33::size(val) < Self::max_size(this);
        let can_change = list_ff33::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_ff33::erase(
                    val,
                    __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<
                            __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
                        >(val, include_end::kNo, prng),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_83d6::internal_GrowOne_list_ff33_ref_BitGenRef_35b6d(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_83d6,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_83d6::MutateElement_list_ff33_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_83d6,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<
                        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
                    >(val, include_end::kNo, prng),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetValue_list_ff33_ref_const_76247(
        ret: *mut vector_JsType,
        this: *const Self,
        value: *const list_ff33,
    ) {
        *ret = vector_JsType::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_ff33::begin_const(value);
        let end_1 = list_ff33::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_JsType::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(ret)),
                &mut MapImpl_Lambda_06ff::internal_GetValue_tuple_e895_ref_const_3e374(&raw const (*this).inner_, v),
            );
            __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }
}

pub type ContainerOfImplBase_c3e7 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    vector_u16,
    ArbitraryImpl<u16>,
    vector_u16,
    ContainerDictionary<vector_u16>,
    optional_DictionaryEntry_vector_u16,
>;

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_c3e7_ref_4a1c5(this: *mut Self, p1: *const Self) {
        DomainBase_c53e::ctor_DomainBase_c53e_ref(this as *mut DomainBase_c53e, p1 as *const DomainBase_c53e);
        ArbitraryImpl::<u16>::ctor_ArbitraryImpl_u16_ref(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary::<vector_u16>::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        ContainerDictionary::<vector_u16>::ctor(&raw mut (*this).manual_dict_, &raw const (*p1).manual_dict_);
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_96951(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary::<vector_u16>::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_u16::__Cr_ctor_T_a4283(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_c3e7_ref_37253(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_c53e) = DomainBase_c53e::domain_implementor_new_T_09bd3(p1 as *mut DomainBase_c53e);
        (*this).inner_ = ArbitraryImpl::<u16>::new_ArbitraryImpl_u16_ref(&raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = ContainerDictionary::<vector_u16>::new_T(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ = ContainerDictionary::<vector_u16>::new_T(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_77234(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = ContainerDictionary::<vector_u16>::new_T(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_u16::__Cr_ctor_T_df635(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_eeaae(this: *mut Self) {
        optional_DictionaryEntry_vector_u16::__Cr_dtor_73f19(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary::<vector_u16>::internal_dtor_b50af(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_75944::__Cr_dtor_2d816(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary::<vector_u16>::internal_dtor_b50af(&raw mut (*this).manual_dict_);
        ContainerDictionary::<vector_u16>::internal_dtor_b50af(&raw mut (*this).temporary_dict_);
        ArbitraryImpl::<u16>::internal_dtor_e1222(&raw mut (*this).inner_);
        DomainBase_c53e::domain_implementor_dtor_a0aca(this as *mut DomainBase_c53e);
    }

    pub const internal_is_vector_or_string_41c2e: bool = !has_custom_corpus_type && is_vector_v;

    pub const internal_container_has_memory_dict_b7d51: bool = Self::internal_is_vector_or_string_41c2e;

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u16(this: *mut Self, inner: *mut ArbitraryImpl<u16>) {
        *(this as *mut DomainBase_c53e) = DomainBase_c53e::domain_implementor_new_aba03();
        (*this).inner_ = ArbitraryImpl::<u16>::new_ArbitraryImpl_u16_ref(inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary::<vector_u16>::new();
        (*this).manual_dict_ = ContainerDictionary::<vector_u16>::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_75944::__Cr_new_5e35f();
        (*this).permanent_dict_ = ContainerDictionary::<vector_u16>::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_vector_u16::__Cr_new_nullopt_t_77985(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_vector_u16_ref(
        this: *mut Self,
        val: *mut vector_u16,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_vector_u16::__Cr_op_assign_nullopt_t_d51e9(
            &raw mut (*this).permanent_dict_candidate_,
            nullopt,
        );
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > vector_u16::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                vector_u16::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= vector_u16::size(val) && vector_u16::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        vector_u16::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = vector_u16::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && vector_u16::size(val) < Self::max_size(this);
        let can_change = vector_u16::size(val) != 0;
        let can_use_memory_dict = !only_shrink
            && Self::internal_container_has_memory_dict_b7d51
            && can_change
            && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk::<u16>(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = ArbitraryImpl::<u16>::internal_Init_BitGenRef_145bd(&raw mut (*this).inner_, prng);
                InsertRandomChunk::<u16>(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if vector_u16::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        vector_u16::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset = ChooseOffset(vector_u16::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = __Cr_next_T_isize_28_989f9::<u16>(vector_u16::begin(val), change_offset as isize);
                let it_end = __Cr_next_T_isize_28_989f9::<u16>(it_start, changes as isize);
                while !__Cr_op_eq_T_T_bc68b::<u16>(it_start, it_end) {
                    SequenceContainerOfImplBase_311b::MutateElement_vector_u16_ref(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_311b,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = __Cr_next_T_isize_28_989f9::<u16>(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                rt::local!(old_val, vector_u16);
                vector_u16::__Cr_ctor_T_b7b0f(old_val, val);
                let _old_val = rt::guard(old_val);
                let mut mutated = MemoryDictionaryMutation_vector_u16(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::internal_GetManualDict_058a7(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::ValidateCorpusValue(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    vector_u16::__Cr_op_assign_T_3184f(val, old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_311b::MutateElement_vector_u16_ref(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_311b,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_3456d::<u16>(val, include_end::kNo, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary_vector_u16_ref(
        this: *mut Self,
        val: *const vector_u16,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary::<vector_u16>::MatchEntriesFromTableOfRecentCompares_vector_u16_ref(
                &raw mut (*this).temporary_dict_,
                val,
                cmp_tables,
            );
            if __optional_storage_base_DictionaryEntry_vector_u16::__Cr_has_value_const_c7ad7(
                &raw const (*this).permanent_dict_candidate_.base.base.base.base.base,
            ) && ContainerDictionary::<vector_u16>::Size(&raw const (*this).permanent_dict_) < kPermanentDictMaxSize
            {
                ContainerDictionary::<vector_u16>::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    optional_DictionaryEntry_vector_u16::__Cr_op_deref_6c06b(
                        &raw mut (*this).permanent_dict_candidate_,
                    ),
                );
                optional_DictionaryEntry_vector_u16::__Cr_op_assign_nullopt_t_d51e9(
                    &raw mut (*this).permanent_dict_candidate_,
                    nullopt,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_08728(
        ret: *mut __Cr_optional_695cf<vector_u16, __optional_move_base_vector_u16_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        IRObject::ToCorpus_vector_u16(ret, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus_vector_u16_ref(ret: *mut IRObject, this: *const Self, v: *const vector_u16) {
        IRObject::FromCorpus_vector_u16(ret, v);
    }

    #[inline]
    pub unsafe fn internal_GetManualDict_058a7(this: *mut Self) -> *mut ContainerDictionary<vector_u16> {
        if __Cr___optional_storage_base_function_fn_eb569::__Cr_has_value_const_c7ad7(
            &raw const (*this).manual_dict_provider_.base.base.base.base.base,
        ) && !__Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9::<*mut vector_vector_u16, *const __policy_storage>(
            __Cr_optional_function_fn_75944::__Cr_op_deref_6c06b(&raw mut (*this).manual_dict_provider_),
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let mut manual_dict = rt::room!(vector_vector_u16);
            __Cr_function_703b7::<*mut vector_vector_u16, *const __policy_storage>::__Cr_call_const_05d61(
                &raw mut manual_dict,
                __Cr_optional_function_fn_75944::__Cr_op_deref_6c06b(&raw mut (*this).manual_dict_provider_),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::WithDictionary(
                this,
                Span::<vector_u16, *const vector_u16>::new_T_usize(
                    vector_vector_u16::data(&raw mut manual_dict),
                    vector_vector_u16::size(&raw const manual_dict),
                ),
            );
            __Cr_optional_function_fn_75944::__Cr_op_assign_nullopt_t_bdc8a(
                &raw mut (*this).manual_dict_provider_,
                nullopt,
            );
        }
        &raw mut (*this).manual_dict_
    }
}

pub type ContainerOfImplBase_4c38 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_u16_fd77,
    vector_u16,
    internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    list_tuple_i8,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_4c38_ref_5c6fe(this: *mut Self, p1: *const Self) {
        DomainBase_b453::domain_implementor_ctor_T_77ba7(this as *mut DomainBase_b453, p1 as *const DomainBase_b453);
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_8fd4b(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_96951(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_4c38_ref_c54c7(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b453) = DomainBase_b453::domain_implementor_new_T_09bd3(p1 as *mut DomainBase_b453);
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_b0f9d(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_77234(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_a7d4f(this: *mut Self) {
        __Cr_optional_function_fn_75944::__Cr_dtor_2d816(&raw mut (*this).manual_dict_provider_);
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_dtor_893f5(&raw mut (*this).inner_);
        DomainBase_b453::domain_implementor_dtor_af897(this as *mut DomainBase_b453);
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_84cca(
        this: *mut Self,
        inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    ) {
        *(this as *mut DomainBase_b453) = DomainBase_b453::domain_implementor_new_78cf7();
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_b0f9d(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_75944::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn internal_Mutate_list_tuple_i8_ref_BitGenRef_MutationMetadata_re_a5c1b(
        this: *mut Self,
        val: *mut list_tuple_i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_i8::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_i8::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_i8::size(val)
                    && list_tuple_i8::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_i8::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_tuple_i8::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_tuple_i8::size(val) < Self::max_size(this);
        let can_change = list_tuple_i8::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_i8::erase(
                    val,
                    __list_const_iterator::<__Cr_tuple_39ed7<i8>>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<__Cr_tuple_39ed7<i8>>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_5552::internal_GrowOne_list_tuple_i8_ref_BitGenRef_2223b(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_5552,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_5552::MutateElement_list_tuple_i8_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_5552,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<__Cr_tuple_39ed7<i8>>(
                        val,
                        include_end::kNo,
                        prng,
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetValue_list_tuple_i8_ref_const_ae5f2(
        ret: *mut vector_u16,
        this: *const Self,
        value: *const list_tuple_i8,
    ) {
        *ret = vector_u16::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_i8::begin_const(value);
        let end_1 = list_tuple_i8::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<i8>>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_u16::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const u16>::new_T_56(vector_u16::end(ret)),
                &mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_GetValue_tuple_i8_ref_const_339c3(
                    &raw const (*this).inner_,
                    v,
                ),
            );
            __list_const_iterator::<__Cr_tuple_39ed7<i8>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }
}

pub type ContainerOfImplBase_0466 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_u16_fa3a,
    vector_u16,
    MapImpl_Lambda_3ac6,
    list_ff33,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_0466_ref_eb6e9(this: *mut Self, p1: *const Self) {
        DomainBase_861d::domain_implementor_ctor_T_77ba7(this as *mut DomainBase_861d, p1 as *const DomainBase_861d);
        MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_d82d2(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_96951(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_0466_ref_0fa5b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_861d) = DomainBase_861d::domain_implementor_new_T_09bd3(p1 as *mut DomainBase_861d);
        MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_2a47f(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_77234(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_d86be(this: *mut Self) {
        __Cr_optional_function_fn_75944::__Cr_dtor_2d816(&raw mut (*this).manual_dict_provider_);
        MapImpl_Lambda_3ac6::internal_dtor_3e604(&raw mut (*this).inner_);
        DomainBase_861d::domain_implementor_dtor_af897(this as *mut DomainBase_861d);
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_3ac6(this: *mut Self, inner: *mut MapImpl_Lambda_3ac6) {
        *(this as *mut DomainBase_861d) = DomainBase_861d::domain_implementor_new_af7d9();
        MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_2a47f(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_75944::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn internal_Mutate_list_ff33_ref_BitGenRef_MutationMetadata_ref_bo_a766e(
        this: *mut Self,
        val: *mut list_ff33,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_ff33::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_ff33::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_ff33::size(val) && list_ff33::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_ff33::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_ff33::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_ff33::size(val) < Self::max_size(this);
        let can_change = list_ff33::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_ff33::erase(
                    val,
                    __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<
                            __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
                        >(val, include_end::kNo, prng),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_4f32::internal_GrowOne_list_ff33_ref_BitGenRef_c799e(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_4f32,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_4f32::MutateElement_list_ff33_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_4f32,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<
                        __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
                    >(val, include_end::kNo, prng),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetValue_list_ff33_ref_const_11535(
        ret: *mut vector_u16,
        this: *const Self,
        value: *const list_ff33,
    ) {
        *ret = vector_u16::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_ff33::begin_const(value);
        let end_1 = list_ff33::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_u16::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const u16>::new_T_56(vector_u16::end(ret)),
                &mut MapImpl_Lambda_3ac6::internal_GetValue_tuple_e895_ref_const_7290e(&raw const (*this).inner_, v),
            );
            __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }
}

pub type ContainerOfImplBase_2a4c = ContainerOfImplBase<
    SequenceContainerOfImpl_cccd,
    vector_DriverActionSpec,
    AggregateOfImpl_DriverActionSpec_3f17,
    list_tuple_ElementOfImplCorpusType_u8,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_2a4c_ref_59463(this: *mut Self, p1: *const Self) {
        DomainBase_0ed8::ctor_DomainBase_0ed8_ref(this as *mut DomainBase_0ed8, p1 as *const DomainBase_0ed8);
        AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_28ae9(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_bfe17::__Cr_ctor_optional_function_fn_ref_8415a(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_2a4c_ref_f2ed7(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_0ed8) = DomainBase_0ed8::new_DomainBase_0ed8_ref(p1 as *mut DomainBase_0ed8);
        AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_eb7d8(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_bfe17::__Cr_ctor_optional_function_fn_ref_7cfde(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_f20b1(this: *mut Self) {
        __Cr_optional_function_fn_bfe17::__Cr_dtor_2ca9d(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_DriverActionSpec_3f17::internal_dtor_44e71(&raw mut (*this).inner_);
        DomainBase_0ed8::domain_implementor_dtor_c4d50(this as *mut DomainBase_0ed8);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_DriverActionSpec_3f17(
        this: *mut Self,
        inner: *mut AggregateOfImpl_DriverActionSpec_3f17,
    ) {
        *(this as *mut DomainBase_0ed8) = DomainBase_0ed8::domain_implementor_new_fce78();
        AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_eb7d8(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_bfe17::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_tuple_ElementOfImplCorpusType_u8_ref(
        this: *mut Self,
        val: *mut list_tuple_ElementOfImplCorpusType_u8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_ElementOfImplCorpusType_u8::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_ElementOfImplCorpusType_u8::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_ElementOfImplCorpusType_u8::size(val)
                    && list_tuple_ElementOfImplCorpusType_u8::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_ElementOfImplCorpusType_u8::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_tuple_ElementOfImplCorpusType_u8::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_tuple_ElementOfImplCorpusType_u8::size(val) < Self::max_size(this);
        let can_change = list_tuple_ElementOfImplCorpusType_u8::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_ElementOfImplCorpusType_u8::erase(
                    val,
                    __list_const_iterator::<tuple_ElementOfImplCorpusType_u8>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_ElementOfImplCorpusType_u8>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_9174::GrowOne_list_tuple_ElementOfImplCorpusType_u8_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_9174,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_9174::MutateElement_list_tuple_ElementOfImplCorpusType_u8_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_9174,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_ElementOfImplCorpusType_u8>(
                        val,
                        include_end::kNo,
                        prng,
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_tuple_ElementOfImplCorpusType_u8_ref(
        ret: *mut vector_DriverActionSpec,
        this: *const Self,
        value: *const list_tuple_ElementOfImplCorpusType_u8,
    ) {
        *ret = vector_DriverActionSpec::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin_const(value);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_ElementOfImplCorpusType_u8>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_DriverActionSpec::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const DriverActionSpec>::new_T_56(vector_DriverActionSpec::end(ret)),
                &mut AggregateOfImpl_DriverActionSpec_3f17::GetValue_tuple_ElementOfImplCorpusType_u8_ref(
                    &raw const (*this).inner_,
                    v,
                ),
            );
            __list_const_iterator::<tuple_ElementOfImplCorpusType_u8>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_DriverActionSpec_ref(
        ret: *mut __Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>,
        this: *const Self,
        value: *const vector_DriverActionSpec,
    ) {
        rt::local!(copus_value, list_tuple_ElementOfImplCorpusType_u8);
        list_tuple_ElementOfImplCorpusType_u8::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in
            rt::each(vector_DriverActionSpec::begin_const(value).__i_, vector_DriverActionSpec::end_const(value).__i_)
        {
            let mut inner_value =
                AggregateOfImpl_DriverActionSpec_3f17::FromValue_DriverActionSpec_ref(&raw const (*this).inner_, elem);
            if !__Cr_optional_695cf::<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee>::__Cr_to_bool_const_f2ef7(&raw const inner_value) {
                *ret = __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_tuple_ElementOfImplCorpusType_u8::__Cr_push_back_T_f90a5(
                copus_value,
                __Cr_optional_695cf::<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee>::__Cr_op_deref_b3fa7(
                    &raw mut inner_value,
                ),
            );
        }
        __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_ctor_T_389_48c77(
            ret,
            copus_value,
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_de5fb(
        ret: *mut __Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_tuple_ElementOfImplCorpusType_u8);
            list_tuple_ElementOfImplCorpusType_u8::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem =
                    AggregateOfImpl_DriverActionSpec_3f17::internal_ParseCorpus_IRObject_ref_const_60dbb(
                        &raw const (*this).inner_,
                        elem,
                    );
                if __Cr_optional_695cf::<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee>::__Cr_to_bool_const_f2ef7(&raw const parsed_elem) {
                    list_tuple_ElementOfImplCorpusType_u8::__Cr_insert_T_T_13995(res, __list_const_iterator::<tuple_ElementOfImplCorpusType_u8>::__Cr_new_T_0113b(list_tuple_ElementOfImplCorpusType_u8::end(res)), __Cr_optional_695cf::<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee>::__Cr_op_deref_6b635(&raw mut parsed_elem));
                } else {
                    *ret = __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_new_nullopt_t_77985(nullopt);
                    return;
                }
            }
            __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_tuple_ElementOfImplCorpusType_u8_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list_tuple_ElementOfImplCorpusType_u8,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin_const(v);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<tuple_ElementOfImplCorpusType_u8>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_DriverActionSpec_3f17::SerializeCorpus_tuple_ElementOfImplCorpusType_u8_ref(
                    t_1.p(),
                    &raw const (*this).inner_,
                    elem,
                );
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<tuple_ElementOfImplCorpusType_u8>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_tuple_ElementOfImplCorpusType_u8_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_tuple_ElementOfImplCorpusType_u8,
    ) {
        // Check size.
        if list_tuple_ElementOfImplCorpusType_u8::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_tuple_ElementOfImplCorpusType_u8::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this)
            && list_tuple_ElementOfImplCorpusType_u8::size(corpus_value) > Self::max_size(this)
        {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_tuple_ElementOfImplCorpusType_u8::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin_const(corpus_value);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_ElementOfImplCorpusType_u8>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_DriverActionSpec_3f17::ValidateCorpusValue_tuple_ElementOfImplCorpusType_u8_ref(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<tuple_ElementOfImplCorpusType_u8>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_89a0 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    vector_EdgeSpec,
    AggregateOfImpl_EdgeSpec_1_4dbe,
    list_tuple_u8_ElementOfImplCorpusType,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_89a0_ref_7f071(this: *mut Self, p1: *const Self) {
        DomainBase_5ae9::ctor_DomainBase_5ae9_ref(this as *mut DomainBase_5ae9, p1 as *const DomainBase_5ae9);
        AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_6a482(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_4b1fc::__Cr_ctor_optional_function_fn_ref_b7ebc(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_89a0_ref_7145e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_5ae9) = DomainBase_5ae9::new_DomainBase_5ae9_ref(p1 as *mut DomainBase_5ae9);
        AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_415f0(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_4b1fc::__Cr_ctor_optional_function_fn_ref_0ffd7(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_6d3cd(this: *mut Self) {
        __Cr_optional_function_fn_4b1fc::__Cr_dtor_32aad(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_EdgeSpec_1_4dbe::internal_dtor_5c778(&raw mut (*this).inner_);
        DomainBase_5ae9::domain_implementor_dtor_d916c(this as *mut DomainBase_5ae9);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_EdgeSpec_1_4dbe(this: *mut Self, inner: *mut AggregateOfImpl_EdgeSpec_1_4dbe) {
        *(this as *mut DomainBase_5ae9) = DomainBase_5ae9::domain_implementor_new_97104();
        AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_415f0(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_4b1fc::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_tuple_u8_ElementOfImplCorpusType_ref(
        this: *mut Self,
        val: *mut list_tuple_u8_ElementOfImplCorpusType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_u8_ElementOfImplCorpusType::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_u8_ElementOfImplCorpusType::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_u8_ElementOfImplCorpusType::size(val)
                    && list_tuple_u8_ElementOfImplCorpusType::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_u8_ElementOfImplCorpusType::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_tuple_u8_ElementOfImplCorpusType::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_tuple_u8_ElementOfImplCorpusType::size(val) < Self::max_size(this);
        let can_change = list_tuple_u8_ElementOfImplCorpusType::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_u8_ElementOfImplCorpusType::erase(
                    val,
                    __list_const_iterator_d148::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<
                            __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
                        >(val, include_end::kNo, prng),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_4045::GrowOne_list_tuple_u8_ElementOfImplCorpusType_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_4045,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_4045::MutateElement_list_tuple_u8_ElementOfImplCorpusType_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_4045,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<
                        __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
                    >(val, include_end::kNo, prng),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_tuple_u8_ElementOfImplCorpusType_ref(
        ret: *mut vector_EdgeSpec,
        this: *const Self,
        value: *const list_tuple_u8_ElementOfImplCorpusType,
    ) {
        *ret = vector_EdgeSpec::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin_const(value);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_EdgeSpec::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const EdgeSpec>::new_T_56(vector_EdgeSpec::end(ret)),
                &mut AggregateOfImpl_EdgeSpec_1_4dbe::GetValue_tuple_u8_ElementOfImplCorpusType_ref(
                    &raw const (*this).inner_,
                    v,
                ),
            );
            __list_const_iterator_d148::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_EdgeSpec_ref(
        ret: *mut __Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>,
        this: *const Self,
        value: *const vector_EdgeSpec,
    ) {
        rt::local!(copus_value, list_tuple_u8_ElementOfImplCorpusType);
        list_tuple_u8_ElementOfImplCorpusType::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(vector_EdgeSpec::begin_const(value).__i_, vector_EdgeSpec::end_const(value).__i_) {
            let mut inner_value = AggregateOfImpl_EdgeSpec_1_4dbe::FromValue(&raw const (*this).inner_, elem);
            if !optional_tuple_u8_ElementOfImplCorpusType::__Cr_to_bool_const_f2ef7(&raw const inner_value) {
                *ret = __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_tuple_u8_ElementOfImplCorpusType::__Cr_push_back_T_f90a5(
                copus_value,
                optional_tuple_u8_ElementOfImplCorpusType::__Cr_op_deref_b3fa7(&raw mut inner_value),
            );
        }
        __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_ctor_T_389_48c77(
            ret,
            copus_value,
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_ccaa3(
        ret: *mut __Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_tuple_u8_ElementOfImplCorpusType);
            list_tuple_u8_ElementOfImplCorpusType::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = AggregateOfImpl_EdgeSpec_1_4dbe::internal_ParseCorpus_IRObject_ref_const_d0ab0(
                    &raw const (*this).inner_,
                    elem,
                );
                if optional_tuple_u8_ElementOfImplCorpusType::__Cr_to_bool_const_f2ef7(&raw const parsed_elem) {
                    list_tuple_u8_ElementOfImplCorpusType::__Cr_insert_T_T_13995(
                        res,
                        __list_const_iterator_d148::__Cr_new_T_0113b(list_tuple_u8_ElementOfImplCorpusType::end(res)),
                        optional_tuple_u8_ElementOfImplCorpusType::__Cr_op_deref_6b635(&raw mut parsed_elem),
                    );
                } else {
                    *ret = __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_new_nullopt_t_77985(nullopt);
                    return;
                }
            }
            __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_tuple_u8_ElementOfImplCorpusType_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list_tuple_u8_ElementOfImplCorpusType,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin_const(v);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_EdgeSpec_1_4dbe::SerializeCorpus_tuple_u8_ElementOfImplCorpusType_ref(
                    t_1.p(),
                    &raw const (*this).inner_,
                    elem,
                );
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator_d148::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_tuple_u8_ElementOfImplCorpusType_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_tuple_u8_ElementOfImplCorpusType,
    ) {
        // Check size.
        if list_tuple_u8_ElementOfImplCorpusType::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_tuple_u8_ElementOfImplCorpusType::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this)
            && list_tuple_u8_ElementOfImplCorpusType::size(corpus_value) > Self::max_size(this)
        {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_tuple_u8_ElementOfImplCorpusType::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin_const(corpus_value);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_EdgeSpec_1_4dbe::ValidateCorpusValue_tuple_u8_ElementOfImplCorpusType_ref(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_d148::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_db18 = ContainerOfImplBase<
    SequenceContainerOfImpl_4edc,
    vector_SourceModuleSpec,
    AggregateOfImpl_SourceModuleSpec_d111,
    list_6dd3,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_db18_ref_170a6(this: *mut Self, p1: *const Self) {
        DomainBase_793b::ctor_DomainBase_793b_ref(this as *mut DomainBase_793b, p1 as *const DomainBase_793b);
        AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_1272c(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_cc838::__Cr_ctor_optional_function_fn_ref_8c585(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_db18_ref_3900e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_793b) = DomainBase_793b::new_DomainBase_793b_ref(p1 as *mut DomainBase_793b);
        AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_d2495(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_cc838::__Cr_ctor_optional_function_fn_ref_da3a3(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_af5d4(this: *mut Self) {
        __Cr_optional_function_fn_cc838::__Cr_dtor_469f3(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_SourceModuleSpec_d111::dtor(&raw mut (*this).inner_);
        DomainBase_793b::domain_implementor_dtor_5cd84(this as *mut DomainBase_793b);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_SourceModuleSpec_d111(
        this: *mut Self,
        inner: *mut AggregateOfImpl_SourceModuleSpec_d111,
    ) {
        *(this as *mut DomainBase_793b) = DomainBase_793b::domain_implementor_new_1bff6();
        AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_d2495(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_cc838::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_6dd3_ref(
        this: *mut Self,
        val: *mut list_6dd3,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_6dd3::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_6dd3::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_6dd3::size(val) && list_6dd3::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_6dd3::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_6dd3::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_6dd3::size(val) < Self::max_size(this);
        let can_change = list_6dd3::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_6dd3::erase___list_const_iterator_1e47(
                    val,
                    __list_const_iterator::<tuple_5bd2>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_5bd2>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_8cc0::GrowOne_list_6dd3_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_8cc0,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_8cc0::MutateElement_list_6dd3_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_8cc0,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_5bd2>(val, include_end::kNo, prng),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_6dd3_ref(
        ret: *mut vector_SourceModuleSpec,
        this: *const Self,
        value: *const list_6dd3,
    ) {
        *ret = vector_SourceModuleSpec::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_6dd3::begin_const(value);
        let end_1 = list_6dd3::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_5bd2>(begin_1, end_1) {
            let v = begin_1.op_deref();
            {
                rt::temp!(t_1, SourceModuleSpec);
                vector_SourceModuleSpec::insert___wrap_iter_const_SourceModuleSpec_ptr(
                    ret,
                    __wrap_iter::<*const SourceModuleSpec>::new_T_56(vector_SourceModuleSpec::end(ret)),
                    {
                        AggregateOfImpl_SourceModuleSpec_d111::GetValue(t_1.p(), &raw const (*this).inner_, v);
                        t_1.live()
                    },
                );
            }
            __list_const_iterator::<tuple_5bd2>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_SourceModuleSpec_ref(
        ret: *mut __Cr_optional_695cf<list_6dd3, __optional_move_base_193f>,
        this: *const Self,
        value: *const vector_SourceModuleSpec,
    ) {
        rt::local!(copus_value, list_6dd3);
        list_6dd3::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in
            rt::each(vector_SourceModuleSpec::begin_const(value).__i_, vector_SourceModuleSpec::end_const(value).__i_)
        {
            let mut inner_value = rt::room!(__Cr_optional_695cf<tuple_5bd2, __optional_move_base_c725>);
            AggregateOfImpl_SourceModuleSpec_d111::FromValue(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !__Cr_optional_695cf::<tuple_5bd2, __optional_move_base_c725>::__Cr_to_bool_const_a816d(
                &raw const inner_value,
            ) {
                *ret = __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_6dd3::__Cr_push_back_tuple_5bd2_ref_8a91f(
                copus_value,
                __Cr_optional_695cf::<tuple_5bd2, __optional_move_base_c725>::__Cr_op_deref_1fa05(&raw mut inner_value),
            );
        }
        __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_ctor_T_389_48c77(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_89ea7(
        ret: *mut __Cr_optional_695cf<list_6dd3, __optional_move_base_193f>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_6dd3);
            list_6dd3::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem = rt::room!(__Cr_optional_695cf<tuple_5bd2, __optional_move_base_c725>);
                    AggregateOfImpl_SourceModuleSpec_d111::ParseCorpus(
                        &raw mut parsed_elem,
                        &raw const (*this).inner_,
                        elem,
                    );
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if __Cr_optional_695cf::<tuple_5bd2, __optional_move_base_c725>::__Cr_to_bool_const_a816d(
                        &raw const parsed_elem,
                    ) {
                        list_6dd3::insert___list_const_iterator_1e47(
                            res,
                            __list_const_iterator::<tuple_5bd2>::__Cr_new_T_0113b(list_6dd3::end(res)),
                            __Cr_optional_695cf::<tuple_5bd2, __optional_move_base_c725>::__Cr_op_deref_3969b(
                                &raw mut parsed_elem,
                            ),
                        );
                    } else {
                        *ret = __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_new_nullopt_t_77985(
                            nullopt,
                        );
                        return;
                    }
                }
            }
            __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_6dd3_ref(ret: *mut IRObject, this: *const Self, v: *const list_6dd3) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_6dd3::begin_const(v);
        let end_1 = list_6dd3::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<tuple_5bd2>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_SourceModuleSpec_d111::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<tuple_5bd2>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_6dd3_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_6dd3,
    ) {
        // Check size.
        if list_6dd3::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_6dd3::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_6dd3::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_6dd3::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_6dd3::begin_const(corpus_value);
        let end_1 = list_6dd3::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_5bd2>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_SourceModuleSpec_d111::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<tuple_5bd2>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_72c1 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_StmtSpec_3667,
    vector_StmtSpec,
    AggregateOfImpl_StmtSpec_1_041e,
    list_db77,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_72c1_ref_09cf6(this: *mut Self, p1: *const Self) {
        DomainBase_e9ab::ctor_DomainBase_e9ab_ref(this as *mut DomainBase_e9ab, p1 as *const DomainBase_e9ab);
        AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_83523(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_b643f::__Cr_ctor_optional_function_fn_ref_fb160(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_72c1_ref_63cd2(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_e9ab) = DomainBase_e9ab::new_DomainBase_e9ab_ref(p1 as *mut DomainBase_e9ab);
        AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_de6ab(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_b643f::__Cr_ctor_optional_function_fn_ref_155d9(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_176dd(this: *mut Self) {
        __Cr_optional_function_fn_b643f::__Cr_dtor_f084e(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_StmtSpec_1_041e::internal_dtor_5c279(&raw mut (*this).inner_);
        DomainBase_e9ab::domain_implementor_dtor_493ca(this as *mut DomainBase_e9ab);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_StmtSpec_1_041e(this: *mut Self, inner: *mut AggregateOfImpl_StmtSpec_1_041e) {
        *(this as *mut DomainBase_e9ab) = DomainBase_e9ab::domain_implementor_new_3eb69();
        AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_de6ab(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_b643f::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_db77_ref(
        this: *mut Self,
        val: *mut list_db77,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_db77::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_db77::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_db77::size(val) && list_db77::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_db77::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_db77::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_db77::size(val) < Self::max_size(this);
        let can_change = list_db77::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_db77::erase(
                    val,
                    __list_const_iterator::<tuple_59c5>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_59c5>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_3e66::GrowOne_list_db77_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_3e66,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_3e66::MutateElement_list_db77_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_3e66,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_59c5>(val, include_end::kNo, prng),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_db77_ref(ret: *mut vector_StmtSpec, this: *const Self, value: *const list_db77) {
        *ret = vector_StmtSpec::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_db77::begin_const(value);
        let end_1 = list_db77::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_59c5>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_StmtSpec::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const StmtSpec>::new_T_56(vector_StmtSpec::end(ret)),
                &mut AggregateOfImpl_StmtSpec_1_041e::GetValue_tuple_59c5_ref(&raw const (*this).inner_, v),
            );
            __list_const_iterator::<tuple_59c5>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_StmtSpec_ref(
        ret: *mut __Cr_optional_695cf<list_db77, __optional_move_base_a606>,
        this: *const Self,
        value: *const vector_StmtSpec,
    ) {
        rt::local!(copus_value, list_db77);
        list_db77::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(vector_StmtSpec::begin_const(value).__i_, vector_StmtSpec::end_const(value).__i_) {
            let mut inner_value = AggregateOfImpl_StmtSpec_1_041e::FromValue(&raw const (*this).inner_, elem);
            if !__Cr_optional_695cf::<tuple_59c5, __optional_move_base_0bb5>::__Cr_to_bool_const_f2ef7(
                &raw const inner_value,
            ) {
                *ret = __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_db77::__Cr_push_back_T_f3efd(
                copus_value,
                __Cr_optional_695cf::<tuple_59c5, __optional_move_base_0bb5>::__Cr_op_deref_b3fa7(&raw mut inner_value),
            );
        }
        __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_ctor_T_389_48c77(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_0d3cd(
        ret: *mut __Cr_optional_695cf<list_db77, __optional_move_base_a606>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_db77);
            list_db77::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = AggregateOfImpl_StmtSpec_1_041e::internal_ParseCorpus_IRObject_ref_const_23c49(
                    &raw const (*this).inner_,
                    elem,
                );
                if __Cr_optional_695cf::<tuple_59c5, __optional_move_base_0bb5>::__Cr_to_bool_const_f2ef7(
                    &raw const parsed_elem,
                ) {
                    list_db77::__Cr_insert_T_T_ade91(
                        res,
                        __list_const_iterator::<tuple_59c5>::__Cr_new_T_0113b(list_db77::end(res)),
                        __Cr_optional_695cf::<tuple_59c5, __optional_move_base_0bb5>::__Cr_op_deref_6b635(
                            &raw mut parsed_elem,
                        ),
                    );
                } else {
                    *ret =
                        __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_new_nullopt_t_77985(nullopt);
                    return;
                }
            }
            __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_db77_ref(ret: *mut IRObject, this: *const Self, v: *const list_db77) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_db77::begin_const(v);
        let end_1 = list_db77::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<tuple_59c5>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_StmtSpec_1_041e::SerializeCorpus_tuple_59c5_ref(
                    t_1.p(),
                    &raw const (*this).inner_,
                    elem,
                );
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<tuple_59c5>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_db77_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_db77,
    ) {
        // Check size.
        if list_db77::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_db77::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_db77::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_db77::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_db77::begin_const(corpus_value);
        let end_1 = list_db77::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_59c5>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_StmtSpec_1_041e::ValidateCorpusValue_tuple_59c5_ref(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<tuple_59c5>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_eb73 = ContainerOfImplBase<
    SequenceContainerOfImpl_0fef,
    vector_JsType,
    ElementOfImpl_SyntheticModuleKind,
    list_ElementOfImplCorpusType,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_eb73_ref_a8348(this: *mut Self, p1: *const Self) {
        DomainBase_e71a::ctor_DomainBase_e71a_ref(this as *mut DomainBase_e71a, p1 as *const DomainBase_e71a);
        ElementOfImpl_SyntheticModuleKind::ctor_ElementOfImpl_SyntheticModuleKind_ref(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_f780b(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_eb73_ref_c6537(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_e71a) = DomainBase_e71a::new_DomainBase_e71a_ref(p1 as *mut DomainBase_e71a);
        (*this).inner_ = ElementOfImpl_SyntheticModuleKind::new(&raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_7fd12(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_a32b7(this: *mut Self) {
        __Cr_optional_function_fn_ec40c::__Cr_dtor_e7024(&raw mut (*this).manual_dict_provider_);
        ElementOfImpl_SyntheticModuleKind::dtor(&raw mut (*this).inner_);
        DomainBase_e71a::domain_implementor_dtor_e30b9(this as *mut DomainBase_e71a);
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_SyntheticModuleKind(
        this: *mut Self,
        inner: *mut ElementOfImpl_SyntheticModuleKind,
    ) {
        *(this as *mut DomainBase_e71a) = DomainBase_e71a::domain_implementor_new_b29d6();
        (*this).inner_ = ElementOfImpl_SyntheticModuleKind::new(inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_ec40c::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_ElementOfImplCorpusType_ref(
        this: *mut Self,
        val: *mut list_ElementOfImplCorpusType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_ElementOfImplCorpusType::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_ElementOfImplCorpusType::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_ElementOfImplCorpusType::size(val)
                    && list_ElementOfImplCorpusType::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_ElementOfImplCorpusType::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_ElementOfImplCorpusType::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_ElementOfImplCorpusType::size(val) < Self::max_size(this);
        let can_change = list_ElementOfImplCorpusType::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_ElementOfImplCorpusType::erase(
                    val,
                    __list_const_iterator::<ElementOfImplCorpusType>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<ElementOfImplCorpusType>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_af01::GrowOne_list_ElementOfImplCorpusType_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_af01,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_af01::MutateElement_list_ElementOfImplCorpusType_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_af01,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<ElementOfImplCorpusType>(
                        val,
                        include_end::kNo,
                        prng,
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_ElementOfImplCorpusType_ref(
        ret: *mut vector_JsType,
        this: *const Self,
        value: *const list_ElementOfImplCorpusType,
    ) {
        *ret = vector_JsType::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_ElementOfImplCorpusType::begin_const(value);
        let end_1 = list_ElementOfImplCorpusType::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<ElementOfImplCorpusType>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_JsType::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(ret)),
                &mut ElementOfImpl_SyntheticModuleKind::GetValue(&raw const (*this).inner_, *v),
            );
            __list_const_iterator::<ElementOfImplCorpusType>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_SyntheticModuleKind_ref(
        ret: *mut __Cr_optional_695cf<
            list_ElementOfImplCorpusType,
            __optional_move_base_list_ElementOfImplCorpusType_0,
        >,
        this: *const Self,
        value: *const vector_JsType,
    ) {
        rt::local!(copus_value, list_ElementOfImplCorpusType);
        list_ElementOfImplCorpusType::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(vector_JsType::begin_const(value).__i_, vector_JsType::end_const(value).__i_) {
            let mut inner_value = ElementOfImpl_SyntheticModuleKind::FromValue(&raw const (*this).inner_, *elem);
            if !inner_value.__Cr_to_bool_const_b2e93() {
                *ret = __Cr_optional_695cf::<
                    list_ElementOfImplCorpusType,
                    __optional_move_base_list_ElementOfImplCorpusType_0,
                >::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_ElementOfImplCorpusType::__Cr_push_back_ElementOfImplCorpusType_ref_12e5c(
                copus_value,
                __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_value),
            );
        }
        __Cr_optional_695cf::<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>::__Cr_ctor_T_389_48c77(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_35ec5(
        ret: *mut __Cr_optional_695cf<
            list_ElementOfImplCorpusType,
            __optional_move_base_list_ElementOfImplCorpusType_0,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<
                    list_ElementOfImplCorpusType,
                    __optional_move_base_list_ElementOfImplCorpusType_0,
                >::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_ElementOfImplCorpusType);
            list_ElementOfImplCorpusType::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = ElementOfImpl_SyntheticModuleKind::ParseCorpus(&raw const (*this).inner_, elem);
                if parsed_elem.__Cr_to_bool_const_b2e93() {
                    list_ElementOfImplCorpusType::insert___list_const_iterator_ElementOfImplCorpusType_void_ptr(
                        res,
                        __list_const_iterator::<ElementOfImplCorpusType>::__Cr_new_T_0113b(
                            list_ElementOfImplCorpusType::end(res),
                        ),
                        __Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut parsed_elem),
                    );
                } else {
                    *ret = __Cr_optional_695cf::<
                        list_ElementOfImplCorpusType,
                        __optional_move_base_list_ElementOfImplCorpusType_0,
                    >::__Cr_new_nullopt_t_77985(nullopt);
                    return;
                }
            }
            __Cr_optional_695cf::<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_ElementOfImplCorpusType_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list_ElementOfImplCorpusType,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_ElementOfImplCorpusType::begin_const(v);
        let end_1 = list_ElementOfImplCorpusType::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<ElementOfImplCorpusType>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                ElementOfImpl_SyntheticModuleKind::SerializeCorpus(t_1.p(), &raw const (*this).inner_, *elem);
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<ElementOfImplCorpusType>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_ElementOfImplCorpusType_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_ElementOfImplCorpusType,
    ) {
        // Check size.
        if list_ElementOfImplCorpusType::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_ElementOfImplCorpusType::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_ElementOfImplCorpusType::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_ElementOfImplCorpusType::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_ElementOfImplCorpusType::begin_const(corpus_value);
        let end_1 = list_ElementOfImplCorpusType::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<ElementOfImplCorpusType>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                ElementOfImpl_SyntheticModuleKind::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, *elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<ElementOfImplCorpusType>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_d0f4 = ContainerOfImplBase<
    SequenceContainerOfImpl_a678,
    vector_FuzzBinopOp,
    Domain<FuzzBinopOp>,
    list_CopyableAny,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_d0f4_ref_d834a(this: *mut Self, p1: *const Self) {
        domain_implementor_DomainBase_0147_00147::domain_implementor_ctor_DomainBase_0147_ref_df00e(
            this as *mut domain_implementor_DomainBase_0147_00147,
            p1 as *const domain_implementor_DomainBase_0147_00147,
        );
        Domain::<FuzzBinopOp>::ctor_Domain_FuzzBinopOp_ref(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_968e4::__Cr_ctor_optional_function_fn_ref_58b35(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_d0f4_ref_888a4(this: *mut Self, p1: *mut Self) {
        *(this as *mut domain_implementor_DomainBase_0147_00147) =
            domain_implementor_DomainBase_0147_00147::domain_implementor_new_T_e3747(
                p1 as *mut domain_implementor_DomainBase_0147_00147,
            );
        Domain::<FuzzBinopOp>::ctor_Domain_FuzzBinopOp_ref(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_968e4::__Cr_ctor_optional_function_fn_ref_9e7ec(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_29c8e(this: *mut Self) {
        __Cr_optional_function_fn_968e4::__Cr_dtor_6266f(&raw mut (*this).manual_dict_provider_);
        Domain::<FuzzBinopOp>::dtor::<
            unsafe fn(*mut TypedDomainConcept<FuzzBinopOp>, BitGenRef) -> FuzzBinopOp,
            unsafe fn(*const TypedDomainConcept<FuzzBinopOp>, *const CopyableAny) -> FuzzBinopOp,
        >(&raw mut (*this).inner_);
        domain_implementor_DomainBase_0147_00147::domain_implementor_dtor_05c00(
            this as *mut domain_implementor_DomainBase_0147_00147,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_FuzzBinopOp(this: *mut Self, inner: *mut Domain<FuzzBinopOp>) {
        *(this as *mut domain_implementor_DomainBase_0147_00147) =
            domain_implementor_DomainBase_0147_00147::domain_implementor_new_8ec66();
        Domain::<FuzzBinopOp>::ctor_Domain_FuzzBinopOp_ref(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_968e4::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn internal_Mutate_list_CopyableAny_ref_BitGenRef_MutationMetadata_98c8f(
        this: *mut Self,
        val: *mut list_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_CopyableAny::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_CopyableAny::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_CopyableAny::size(val)
                    && list_CopyableAny::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_CopyableAny::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_CopyableAny::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_CopyableAny::size(val) < Self::max_size(this);
        let can_change = list_CopyableAny::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_CopyableAny::erase___list_const_iterator_CopyableAny_void_ptr(
                    val,
                    __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<CopyableAny>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_9b5e::internal_GrowOne_list_CopyableAny_ref_BitGenRef_2affc(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_9b5e,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_9b5e::internal_MutateElement_list_CopyableAny_ref_BitGenRef_MutationMetadata_17793(Self::Self_(this) as *mut SequenceContainerOfImplBase_9b5e, val, prng, metadata, only_shrink, internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<CopyableAny>(val, include_end::kNo, prng));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetValue_list_CopyableAny_ref_const_553bf(
        ret: *mut vector_FuzzBinopOp,
        this: *const Self,
        value: *const list_CopyableAny,
    ) {
        *ret = vector_FuzzBinopOp::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_CopyableAny::begin_const(value);
        let end_1 = list_CopyableAny::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_FuzzBinopOp::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const FuzzBinopOp>::new_T_56(vector_FuzzBinopOp::end(ret)),
                &mut Domain::<FuzzBinopOp>::fuzztest_GetValue_CopyableAny_ref_const_dd044(&raw const (*this).inner_, v),
            );
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_FuzzBinopOp_ref(
        ret: *mut __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>,
        this: *const Self,
        value: *const vector_FuzzBinopOp,
    ) {
        rt::local!(copus_value, list_CopyableAny);
        list_CopyableAny::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(vector_FuzzBinopOp::begin_const(value).__i_, vector_FuzzBinopOp::end_const(value).__i_) {
            let mut inner_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            Domain::<FuzzBinopOp>::FromValue_FuzzBinopOp_ref(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const inner_value,
            ) {
                *ret = __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_CopyableAny::__Cr_push_back_CopyableAny_ref_2204a(
                copus_value,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_value,
                ),
            );
        }
        __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_ctor_T_389_48c77(
            ret,
            copus_value,
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_9dba2(
        ret: *mut __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_CopyableAny);
            list_CopyableAny::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem =
                        rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
                    Domain::<FuzzBinopOp>::fuzztest_ParseCorpus_IRObject_ref_const_c05fd(
                        &raw mut parsed_elem,
                        &raw const (*this).inner_,
                        elem,
                    );
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                        &raw const parsed_elem,
                    ) {
                        list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                            res,
                            __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(list_CopyableAny::end(res)),
                            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                                &raw mut parsed_elem,
                            ),
                        );
                    } else {
                        *ret = __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                        return;
                    }
                }
            }
            __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_ctor_T_389_48c77(
                ret, res,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_SerializeCorpus_list_CopyableAny_ref_const_7e249(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list_CopyableAny,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_CopyableAny::begin_const(v);
        let end_1 = list_CopyableAny::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                Domain::<FuzzBinopOp>::fuzztest_SerializeCorpus_CopyableAny_ref_const_3fdee(
                    t_1.p(),
                    &raw const (*this).inner_,
                    elem,
                );
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn internal_ValidateCorpusValue_list_CopyableAny_ref_const_49cfe(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_CopyableAny,
    ) {
        // Check size.
        if list_CopyableAny::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_CopyableAny::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_CopyableAny::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_CopyableAny::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_CopyableAny::begin_const(corpus_value);
        let end_1 = list_CopyableAny::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                Domain::<FuzzBinopOp>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_b8c6f(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_806d = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_FieldType_ad7d,
    vector_FieldType,
    AggregateOfImpl_FieldType_1_661c,
    list_c801,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_806d_ref_2552f(this: *mut Self, p1: *const Self) {
        DomainBase_fff4::ctor_DomainBase_fff4_ref(this as *mut DomainBase_fff4, p1 as *const DomainBase_fff4);
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_7b8e5(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_2e6a5::__Cr_ctor_optional_function_fn_ref_012f9(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_806d_ref_5b531(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_fff4) = DomainBase_fff4::new_DomainBase_fff4_ref(p1 as *mut DomainBase_fff4);
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_99dff(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_2e6a5::__Cr_ctor_optional_function_fn_ref_787a3(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_6d044(this: *mut Self) {
        __Cr_optional_function_fn_2e6a5::__Cr_dtor_1f91d(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_FieldType_1_661c::internal_dtor_529e8(&raw mut (*this).inner_);
        DomainBase_fff4::domain_implementor_dtor_e41e7(this as *mut DomainBase_fff4);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_FieldType_1_661c(this: *mut Self, inner: *mut AggregateOfImpl_FieldType_1_661c) {
        *(this as *mut DomainBase_fff4) = DomainBase_fff4::domain_implementor_new_d4d59();
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_99dff(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_2e6a5::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_c801_ref(
        this: *mut Self,
        val: *mut list_c801,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_c801::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_c801::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_c801::size(val) && list_c801::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_c801::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_c801::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_c801::size(val) < Self::max_size(this);
        let can_change = list_c801::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_c801::erase(
                    val,
                    __list_const_iterator::<tuple_f893>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_f893>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_b436::GrowOne_list_c801_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_b436,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_b436::MutateElement_list_c801_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_b436,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_f893>(val, include_end::kNo, prng),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_c801_ref(ret: *mut vector_FieldType, this: *const Self, value: *const list_c801) {
        *ret = vector_FieldType::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_c801::begin_const(value);
        let end_1 = list_c801::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_f893>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_FieldType::insert___wrap_iter_const_FieldType_ptr(
                ret,
                __wrap_iter::<*const FieldType>::new_T_56(vector_FieldType::end(ret)),
                &mut AggregateOfImpl_FieldType_1_661c::GetValue_tuple_f893_ref(&raw const (*this).inner_, v),
            );
            __list_const_iterator::<tuple_f893>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_FieldType_ref(
        ret: *mut __Cr_optional_695cf<list_c801, __optional_move_base_6a5a>,
        this: *const Self,
        value: *const vector_FieldType,
    ) {
        rt::local!(copus_value, list_c801);
        list_c801::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(vector_FieldType::begin_const(value).__i_, vector_FieldType::end_const(value).__i_) {
            let mut inner_value =
                AggregateOfImpl_FieldType_1_661c::FromValue_FieldType_ref(&raw const (*this).inner_, elem);
            if !__Cr_optional_695cf::<tuple_f893, __optional_move_base_8706>::__Cr_to_bool_const_47481(
                &raw const inner_value,
            ) {
                *ret = __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_c801::__Cr_push_back_T_f3efd(
                copus_value,
                __Cr_optional_695cf::<tuple_f893, __optional_move_base_8706>::__Cr_op_deref_0ee0b(&raw mut inner_value),
            );
        }
        __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_ctor_T_389_48c77(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_3329f(
        ret: *mut __Cr_optional_695cf<list_c801, __optional_move_base_6a5a>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_c801);
            list_c801::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = AggregateOfImpl_FieldType_1_661c::internal_ParseCorpus_IRObject_ref_const_e0dbb(
                    &raw const (*this).inner_,
                    elem,
                );
                if __Cr_optional_695cf::<tuple_f893, __optional_move_base_8706>::__Cr_to_bool_const_47481(
                    &raw const parsed_elem,
                ) {
                    list_c801::__Cr_insert_T_T_ade91(
                        res,
                        __list_const_iterator::<tuple_f893>::__Cr_new_T_0113b(list_c801::end(res)),
                        __Cr_optional_695cf::<tuple_f893, __optional_move_base_8706>::__Cr_op_deref_0e987(
                            &raw mut parsed_elem,
                        ),
                    );
                } else {
                    *ret =
                        __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_new_nullopt_t_77985(nullopt);
                    return;
                }
            }
            __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_c801_ref(ret: *mut IRObject, this: *const Self, v: *const list_c801) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_c801::begin_const(v);
        let end_1 = list_c801::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<tuple_f893>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_FieldType_1_661c::SerializeCorpus_tuple_f893_ref(
                    t_1.p(),
                    &raw const (*this).inner_,
                    elem,
                );
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<tuple_f893>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_c801_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_c801,
    ) {
        // Check size.
        if list_c801::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_c801::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_c801::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_c801::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_c801::begin_const(corpus_value);
        let end_1 = list_c801::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_f893>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_FieldType_1_661c::ValidateCorpusValue_tuple_f893_ref(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<tuple_f893>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_4c63 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_Module_Domain_Module,
    vector_Module,
    Domain<Module>,
    list_CopyableAny,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_4c63_ref_7c6c7(this: *mut Self, p1: *const Self) {
        DomainBase_8806::ctor_DomainBase_8806_ref(this as *mut DomainBase_8806, p1 as *const DomainBase_8806);
        Domain::<Module>::ctor_Domain_Module_ref(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_c97fa::__Cr_ctor_optional_function_fn_ref_232c8(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_4c63_ref_d024e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_8806) = DomainBase_8806::new_DomainBase_8806_ref(p1 as *mut DomainBase_8806);
        Domain::<Module>::ctor_Domain_Module_ref(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_c97fa::__Cr_ctor_optional_function_fn_ref_3e6dc(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_575d7(this: *mut Self) {
        __Cr_optional_function_fn_c97fa::__Cr_dtor_2a209(&raw mut (*this).manual_dict_provider_);
        Domain::<Module>::dtor::<
            unsafe fn(*mut Module, *mut TypedDomainConcept<Module>, BitGenRef),
            unsafe fn(*mut Module, *const TypedDomainConcept<Module>, *const CopyableAny),
        >(&raw mut (*this).inner_);
        DomainBase_8806::domain_implementor_dtor_e34b3(this as *mut DomainBase_8806);
    }

    #[inline]
    pub unsafe fn ctor_Domain_Module(this: *mut Self, inner: *mut Domain<Module>) {
        *(this as *mut DomainBase_8806) = DomainBase_8806::domain_implementor_new_978af();
        Domain::<Module>::ctor_Domain_Module_ref(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_c97fa::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn internal_Mutate_list_CopyableAny_ref_BitGenRef_MutationMetadata_d2356(
        this: *mut Self,
        val: *mut list_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_CopyableAny::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_CopyableAny::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_CopyableAny::size(val)
                    && list_CopyableAny::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_CopyableAny::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_CopyableAny::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_CopyableAny::size(val) < Self::max_size(this);
        let can_change = list_CopyableAny::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_CopyableAny::erase___list_const_iterator_CopyableAny_void_ptr(
                    val,
                    __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<CopyableAny>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_a286::internal_GrowOne_list_CopyableAny_ref_BitGenRef_8b985(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_a286,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_a286::internal_MutateElement_list_CopyableAny_ref_BitGenRef_MutationMetadata_6a0e2(Self::Self_(this) as *mut SequenceContainerOfImplBase_a286, val, prng, metadata, only_shrink, internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<CopyableAny>(val, include_end::kNo, prng));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetValue_list_CopyableAny_ref_const_91b77(
        ret: *mut vector_Module,
        this: *const Self,
        value: *const list_CopyableAny,
    ) {
        *ret = vector_Module::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_CopyableAny::begin_const(value);
        let end_1 = list_CopyableAny::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            let v = begin_1.op_deref();
            {
                rt::temp!(t_1, Module);
                vector_Module::insert___wrap_iter_const_Module_ptr(
                    ret,
                    __wrap_iter::<*const Module>::new_T_56(vector_Module::end(ret)),
                    {
                        Domain::<Module>::fuzztest_GetValue_CopyableAny_ref_const_9ef85(
                            t_1.p(),
                            &raw const (*this).inner_,
                            v,
                        );
                        t_1.live()
                    },
                );
            }
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_Module_ref(
        ret: *mut __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>,
        this: *const Self,
        value: *const vector_Module,
    ) {
        rt::local!(copus_value, list_CopyableAny);
        list_CopyableAny::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(vector_Module::begin_const(value).__i_, vector_Module::end_const(value).__i_) {
            let mut inner_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            Domain::<Module>::FromValue_Module_ref(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const inner_value,
            ) {
                *ret = __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_CopyableAny::__Cr_push_back_CopyableAny_ref_2204a(
                copus_value,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_value,
                ),
            );
        }
        __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_ctor_T_389_48c77(
            ret,
            copus_value,
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_3e7c2(
        ret: *mut __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_CopyableAny);
            list_CopyableAny::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem =
                        rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
                    Domain::<Module>::fuzztest_ParseCorpus_IRObject_ref_const_3ec71(
                        &raw mut parsed_elem,
                        &raw const (*this).inner_,
                        elem,
                    );
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                        &raw const parsed_elem,
                    ) {
                        list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                            res,
                            __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(list_CopyableAny::end(res)),
                            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                                &raw mut parsed_elem,
                            ),
                        );
                    } else {
                        *ret = __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
                        return;
                    }
                }
            }
            __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_ctor_T_389_48c77(
                ret, res,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_SerializeCorpus_list_CopyableAny_ref_const_3ca43(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list_CopyableAny,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_CopyableAny::begin_const(v);
        let end_1 = list_CopyableAny::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                Domain::<Module>::fuzztest_SerializeCorpus_CopyableAny_ref_const_8ebeb(
                    t_1.p(),
                    &raw const (*this).inner_,
                    elem,
                );
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn internal_ValidateCorpusValue_list_CopyableAny_ref_const_9b42a(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_CopyableAny,
    ) {
        // Check size.
        if list_CopyableAny::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_CopyableAny::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_CopyableAny::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_CopyableAny::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_CopyableAny::begin_const(corpus_value);
        let end_1 = list_CopyableAny::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<CopyableAny>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                Domain::<Module>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e5f79(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_7eda = ContainerOfImplBase<
    SequenceContainerOfImpl_6df2,
    vector_RecursionGroup,
    OneOfImpl_8399,
    list_24c3,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_7eda_ref_f2dd3(this: *mut Self, p1: *const Self) {
        DomainBase_b825::ctor_DomainBase_b825_ref(this as *mut DomainBase_b825, p1 as *const DomainBase_b825);
        OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_e181f(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_4377c::__Cr_ctor_optional_function_fn_ref_62dcf(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_7eda_ref_1658f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b825) = DomainBase_b825::new_DomainBase_b825_ref(p1 as *mut DomainBase_b825);
        OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_11e0f(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_4377c::__Cr_ctor_optional_function_fn_ref_b43db(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_118e9(this: *mut Self) {
        __Cr_optional_function_fn_4377c::__Cr_dtor_f4f9b(&raw mut (*this).manual_dict_provider_);
        OneOfImpl_8399::dtor(&raw mut (*this).inner_);
        DomainBase_b825::domain_implementor_dtor_36b0b(this as *mut DomainBase_b825);
    }

    #[inline]
    pub unsafe fn ctor_OneOfImpl_8399(this: *mut Self, inner: *mut OneOfImpl_8399) {
        *(this as *mut DomainBase_b825) = DomainBase_b825::domain_implementor_new_94344();
        OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_11e0f(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_4377c::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_24c3_ref(
        this: *mut Self,
        val: *mut list_24c3,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_24c3::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_24c3::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_24c3::size(val) && list_24c3::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_24c3::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_24c3::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_24c3::size(val) < Self::max_size(this);
        let can_change = list_24c3::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_24c3::erase(
                    val,
                    __list_const_iterator::<variant_37e9>::__Cr_new_T_0113b(ChoosePosition_aa1b(
                        val,
                        include_end::kNo,
                        prng,
                    )),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_8242::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_8242,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_8242::MutateElement_list_24c3_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_8242,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_aa1b(val, include_end::kNo, prng),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_24c3_ref(ret: *mut vector_RecursionGroup, this: *const Self, value: *const list_24c3) {
        *ret = vector_RecursionGroup::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_24c3::begin_const(value);
        let end_1 = list_24c3::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<variant_37e9>(begin_1, end_1) {
            let v = begin_1.op_deref();
            {
                rt::temp!(t_1, RecursionGroup);
                vector_RecursionGroup::insert___wrap_iter_const_RecursionGroup_ptr(
                    ret,
                    __wrap_iter::<*const RecursionGroup>::new_T_56(vector_RecursionGroup::end(ret)),
                    {
                        OneOfImpl_8399::GetValue(t_1.p(), &raw const (*this).inner_, v);
                        t_1.live()
                    },
                );
            }
            __list_const_iterator::<variant_37e9>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_RecursionGroup_ref(
        ret: *mut __Cr_optional_695cf<list_24c3, __optional_move_base_7014>,
        this: *const Self,
        value: *const vector_RecursionGroup,
    ) {
        rt::local!(copus_value, list_24c3);
        list_24c3::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in
            rt::each(vector_RecursionGroup::begin_const(value).__i_, vector_RecursionGroup::end_const(value).__i_)
        {
            let mut inner_value = rt::room!(__Cr_optional_695cf<variant_37e9, __optional_move_base_b664>);
            OneOfImpl_8399::FromValue(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !__Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_to_bool_const_b3ec5(
                &raw const inner_value,
            ) {
                *ret = __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_24c3::__Cr_push_back_variant_37e9_ref_42c35(
                copus_value,
                __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_op_deref_709e5(
                    &raw mut inner_value,
                ),
            );
        }
        __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::ctor_3f38(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_c629e(
        ret: *mut __Cr_optional_695cf<list_24c3, __optional_move_base_7014>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_24c3);
            list_24c3::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem = rt::room!(__Cr_optional_695cf<variant_37e9, __optional_move_base_b664>);
                    OneOfImpl_8399::ParseCorpus(&raw mut parsed_elem, &raw const (*this).inner_, elem);
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_to_bool_const_b3ec5(
                        &raw const parsed_elem,
                    ) {
                        list_24c3::insert(
                            res,
                            __list_const_iterator::<variant_37e9>::__Cr_new_T_0113b(list_24c3::end(res)),
                            __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_op_deref_44aac(
                                &raw mut parsed_elem,
                            ),
                        );
                    } else {
                        *ret = __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_new_nullopt_t_77985(
                            nullopt,
                        );
                        return;
                    }
                }
            }
            __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::ctor_3f38(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_24c3_ref(ret: *mut IRObject, this: *const Self, v: *const list_24c3) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_24c3::begin_const(v);
        let end_1 = list_24c3::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<variant_37e9>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                OneOfImpl_8399::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<variant_37e9>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_24c3_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_24c3,
    ) {
        // Check size.
        if list_24c3::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_24c3::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_24c3::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_24c3::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_24c3::begin_const(corpus_value);
        let end_1 = list_24c3::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<variant_37e9>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                OneOfImpl_8399::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<variant_37e9>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_3ae1 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_SubType_db79,
    vector_SubType,
    MapImpl_Lambda_4042,
    list_c7b7,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_3ae1_ref_4160d(this: *mut Self, p1: *const Self) {
        DomainBase_63e2::ctor_DomainBase_63e2_ref(this as *mut DomainBase_63e2, p1 as *const DomainBase_63e2);
        MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_ca384(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_50f3d::__Cr_ctor_optional_function_fn_ref_d7c2a(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_3ae1_ref_ce040(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_63e2) = DomainBase_63e2::new_DomainBase_63e2_ref(p1 as *mut DomainBase_63e2);
        MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_9cd71(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_50f3d::__Cr_ctor_optional_function_fn_ref_22918(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_133f8(this: *mut Self) {
        __Cr_optional_function_fn_50f3d::__Cr_dtor_7d239(&raw mut (*this).manual_dict_provider_);
        MapImpl_Lambda_4042::internal_dtor_6989c(&raw mut (*this).inner_);
        DomainBase_63e2::domain_implementor_dtor_7f9c1(this as *mut DomainBase_63e2);
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_4042(this: *mut Self, inner: *mut MapImpl_Lambda_4042) {
        *(this as *mut DomainBase_63e2) = DomainBase_63e2::domain_implementor_new_c2628();
        MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_9cd71(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_50f3d::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_c7b7_ref(
        this: *mut Self,
        val: *mut list_c7b7,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_c7b7::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_c7b7::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_c7b7::size(val) && list_c7b7::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_c7b7::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_c7b7::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_c7b7::size(val) < Self::max_size(this);
        let can_change = list_c7b7::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_c7b7::erase___list_const_iterator_f75f(
                    val,
                    __list_const_iterator::<tuple_d73d>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_d73d>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_a70e::GrowOne_list_c7b7_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_a70e,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_a70e::MutateElement_list_c7b7_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_a70e,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_d73d>(val, include_end::kNo, prng),
                );
            }
        }
    }

    // These are specific for containers only. They are not part of the common
    // Domain API.
    #[inline]
    pub unsafe fn WithSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_SubType_db79 {
        (*this).min_size_ = s;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd((*this).min_size_);
        Self::Self_(this)
    }

    #[inline]
    pub unsafe fn GetValue_list_c7b7_ref(ret: *mut vector_SubType, this: *const Self, value: *const list_c7b7) {
        *ret = vector_SubType::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_c7b7::begin_const(value);
        let end_1 = list_c7b7::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_d73d>(begin_1, end_1) {
            let v = begin_1.op_deref();
            {
                rt::temp!(t_1, SubType);
                vector_SubType::insert___wrap_iter_const_SubType_ptr(
                    ret,
                    __wrap_iter::<*const SubType>::new_T_56(vector_SubType::end(ret)),
                    {
                        MapImpl_Lambda_4042::GetValue_tuple_d73d_ref(t_1.p(), &raw const (*this).inner_, v);
                        t_1.live()
                    },
                );
            }
            __list_const_iterator::<tuple_d73d>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_SubType_ref(
        ret: *mut __Cr_optional_695cf<list_c7b7, __optional_move_base_a676>,
        this: *const Self,
        value: *const vector_SubType,
    ) {
        rt::local!(copus_value, list_c7b7);
        list_c7b7::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(vector_SubType::begin_const(value).__i_, vector_SubType::end_const(value).__i_) {
            rt::local!(inner_value, __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0>);
            MapImpl_Lambda_4042::FromValue_SubType_ref(inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(inner_value);
            if !__Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_to_bool_const_a816d(inner_value) {
                *ret = __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_c7b7::__Cr_push_back_tuple_d73d_ref_b6a3e(
                copus_value,
                __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_op_deref_1fa05(inner_value),
            );
        }
        __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_ctor_T_389_48c77(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_d15da(
        ret: *mut __Cr_optional_695cf<list_c7b7, __optional_move_base_a676>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_c7b7);
            list_c7b7::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    rt::local!(parsed_elem, __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0>);
                    MapImpl_Lambda_4042::internal_ParseCorpus_IRObject_ref_const_07ce7(
                        parsed_elem,
                        &raw const (*this).inner_,
                        elem,
                    );
                    let _parsed_elem = rt::guard(parsed_elem);
                    if __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_to_bool_const_a816d(
                        parsed_elem,
                    ) {
                        list_c7b7::insert___list_const_iterator_f75f(
                            res,
                            __list_const_iterator::<tuple_d73d>::__Cr_new_T_0113b(list_c7b7::end(res)),
                            __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_op_deref_3969b(
                                parsed_elem,
                            ),
                        );
                    } else {
                        *ret = __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_new_nullopt_t_77985(
                            nullopt,
                        );
                        return;
                    }
                }
            }
            __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_c7b7_ref(ret: *mut IRObject, this: *const Self, v: *const list_c7b7) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_c7b7::begin_const(v);
        let end_1 = list_c7b7::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<tuple_d73d>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                MapImpl_Lambda_4042::SerializeCorpus_tuple_d73d_ref(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<tuple_d73d>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_c7b7_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_c7b7,
    ) {
        // Check size.
        if list_c7b7::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_c7b7::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_c7b7::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_c7b7::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_c7b7::begin_const(corpus_value);
        let end_1 = list_c7b7::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<tuple_d73d>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                MapImpl_Lambda_4042::ValidateCorpusValue_tuple_d73d_ref(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<tuple_d73d>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub type ContainerOfImplBase_3040 = ContainerOfImplBase<
    SequenceContainerOfImpl_vector_ValType_dc8a,
    vector_ValType,
    MapImpl_Lambda_5faa,
    list_98dd,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_3040_ref_9591f(this: *mut Self, p1: *const Self) {
        DomainBase_d883::ctor_DomainBase_d883_ref(this as *mut DomainBase_d883, p1 as *const DomainBase_d883);
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_aae81(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_d5dcc::__Cr_ctor_optional_function_fn_ref_05d87(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_3040_ref_6ce3e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_d883) = DomainBase_d883::new_DomainBase_d883_ref(p1 as *mut DomainBase_d883);
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_79ced(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_d5dcc::__Cr_ctor_optional_function_fn_ref_67a9d(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_5485d(this: *mut Self) {
        __Cr_optional_function_fn_d5dcc::__Cr_dtor_bbcc5(&raw mut (*this).manual_dict_provider_);
        MapImpl_Lambda_5faa::internal_dtor_69131(&raw mut (*this).inner_);
        DomainBase_d883::domain_implementor_dtor_2ee09(this as *mut DomainBase_d883);
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_5faa(this: *mut Self, inner: *mut MapImpl_Lambda_5faa) {
        *(this as *mut DomainBase_d883) = DomainBase_d883::domain_implementor_new_81bdb();
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_79ced(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_d5dcc::__Cr_new_5e35f();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt);
    }

    #[inline]
    pub unsafe fn Mutate_list_98dd_ref(
        this: *mut Self,
        val: *mut list_98dd,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<bool>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_98dd::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<27>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<6>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_98dd::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_98dd::size(val) && list_98dd::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_i8_array_ref::<6>(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_i8_array_ref::<17>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<6>(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_98dd::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list_98dd::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list_98dd::size(val) < Self::max_size(this);
        let can_change = list_98dd::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_98dd::erase(
                    val,
                    __list_const_iterator::<__Cr_tuple_39ed7<variant_09ab>>::__Cr_new_T_0113b(
                        internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<__Cr_tuple_39ed7<variant_09ab>>(
                            val,
                            include_end::kNo,
                            prng,
                        ),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_f4b8::GrowOne_list_98dd_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_f4b8,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_f4b8::MutateElement_list_98dd_ref(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_f4b8,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<__Cr_tuple_39ed7<variant_09ab>>(
                        val,
                        include_end::kNo,
                        prng,
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetValue_list_98dd_ref(ret: *mut vector_ValType, this: *const Self, value: *const list_98dd) {
        *ret = vector_ValType::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_98dd::begin_const(value);
        let end_1 = list_98dd::end_const(value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<variant_09ab>>(begin_1, end_1) {
            let v = begin_1.op_deref();
            vector_ValType::insert___wrap_iter_const_ValType_ptr(
                ret,
                __wrap_iter::<*const ValType>::new_T_56(vector_ValType::end(ret)),
                &mut MapImpl_Lambda_5faa::GetValue_tuple_8365_ref(&raw const (*this).inner_, v),
            );
            __list_const_iterator::<__Cr_tuple_39ed7<variant_09ab>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_vector_ValType_ref(
        ret: *mut __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>,
        this: *const Self,
        value: *const vector_ValType,
    ) {
        rt::local!(copus_value, list_98dd);
        list_98dd::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(vector_ValType::begin_const(value).__i_, vector_ValType::end_const(value).__i_) {
            let mut inner_value =
                MapImpl_Lambda_5faa::internal_FromValue_T_const_3b5e9(&raw const (*this).inner_, elem);
            if !optional_a48c::__Cr_to_bool_const_f2ef7(&raw const inner_value) {
                *ret = __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_98dd::__Cr_push_back_T_f3efd(copus_value, optional_a48c::__Cr_op_deref_b3fa7(&raw mut inner_value));
        }
        __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_ctor_T_389_48c77(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_1ab41(
        ret: *mut __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_98dd);
            list_98dd::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem =
                    MapImpl_Lambda_5faa::internal_ParseCorpus_IRObject_ref_const_4a038(&raw const (*this).inner_, elem);
                if optional_a48c::__Cr_to_bool_const_f2ef7(&raw const parsed_elem) {
                    list_98dd::__Cr_insert_T_T_ade91(
                        res,
                        __list_const_iterator::<__Cr_tuple_39ed7<variant_09ab>>::__Cr_new_T_0113b(list_98dd::end(res)),
                        optional_a48c::__Cr_op_deref_6b635(&raw mut parsed_elem),
                    );
                } else {
                    *ret =
                        __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_new_nullopt_t_77985(nullopt);
                    return;
                }
            }
            __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_98dd_ref(ret: *mut IRObject, this: *const Self, v: *const list_98dd) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_98dd::begin_const(v);
        let end_1 = list_98dd::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<variant_09ab>>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                MapImpl_Lambda_5faa::SerializeCorpus_tuple_8365_ref(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<__Cr_tuple_39ed7<variant_09ab>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_98dd_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_98dd,
    ) {
        // Check size.
        if list_98dd::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_98dd::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_98dd::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_98dd::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_98dd::begin_const(corpus_value);
        let end_1 = list_98dd::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<variant_09ab>>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                MapImpl_Lambda_5faa::ValidateCorpusValue_tuple_8365_ref(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<__Cr_tuple_39ed7<variant_09ab>>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

pub const container_has_memory_dict: bool = false;

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<Derived, T, InnerDomainT, U, bool, __Cr_optional_15d95<bool>>
{
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const U, cmp_tables: *const TablesOfRecentCompares) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl<InnerDomainT: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_DictionaryEntry_string,
        >,
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional_DictionaryEntry_string,
    >
{
    #[inline]
    pub unsafe fn UpdateMemoryDictionary_string_ref(
        this: *mut Self,
        val: *const string,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary::<string>::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                val,
                cmp_tables,
            );
            if __optional_storage_base_DictionaryEntry_string::__Cr_has_value_const_c7ad7(
                &raw const (*this).permanent_dict_candidate_.base.base.base.base.base,
            ) && ContainerDictionary::<string>::Size(&raw const (*this).permanent_dict_) < kPermanentDictMaxSize
            {
                ContainerDictionary::<string>::AddEntry_DictionaryEntry_string_ref(
                    &raw mut (*this).permanent_dict_,
                    optional_DictionaryEntry_string::__Cr_op_deref_6c06b(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_DictionaryEntry_string::__Cr_op_assign_nullopt_t_86729(
                    &raw mut (*this).permanent_dict_candidate_,
                    nullopt,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn WithDictionary_Span_const_string(
        this: *mut Self,
        manual_dict: Span<string, *const string>,
    ) -> *mut SequenceContainerOfImpl<
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional_DictionaryEntry_string,
    > {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if string::__Cr_size_const_a6eef(entry) > Self::max_size(this) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        260,
                        c"entry.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<65>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"At least one dictionary entry is larger than max container size.".as_ptr() as *const [i8; 65],
                    ));
                }
            }
            {
                rt::temp!(t_2, DictionaryEntry<string>);
                let v_3 = t_2.p();
                (*v_3).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_3).value, entry);
                ContainerDictionary::<string>::AddEntry_DictionaryEntry_string_ref(
                    &raw mut (*this).manual_dict_,
                    t_2.live(),
                );
            }
        }
        Self::Self_(this)
    }

    #[inline]
    pub unsafe fn GetValue_string_ref(ret: *mut string, this: *const Self, value: *const string) {
        string::__Cr_ctor_string_ref_366d5(ret, value);
    }

    #[inline]
    pub unsafe fn FromValue_string_ref(
        ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        this: *const Self,
        value: *const string,
    ) {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_bcf1b(ret, value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_ba2f3(
        ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        IRObject::ToCorpus_string(ret, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const string) {
        IRObject::FromCorpus_string(ret, v);
    }

    #[inline]
    pub unsafe fn internal_GetManualDict_7dbcd(this: *mut Self) -> *mut ContainerDictionary<string> {
        if __Cr___optional_storage_base_function_fn_3a3a3::__Cr_has_value_const_c7ad7(
            &raw const (*this).manual_dict_provider_.base.base.base.base.base,
        ) && !__Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9::<*mut vector_string, *const __policy_storage>(
            __Cr_optional_function_fn_77e64::__Cr_op_deref_6c06b(&raw mut (*this).manual_dict_provider_),
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let mut manual_dict = rt::room!(vector_string);
            __Cr_function_703b7::<*mut vector_string, *const __policy_storage>::__Cr_call_const_05d61(
                &raw mut manual_dict,
                __Cr_optional_function_fn_77e64::__Cr_op_deref_6c06b(&raw mut (*this).manual_dict_provider_),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::WithDictionary_Span_const_string(
                this,
                Span::<string, *const string>::new_T_usize(
                    vector_string::data(&raw mut manual_dict),
                    vector_string::size(&raw const manual_dict),
                ),
            );
            __Cr_optional_function_fn_77e64::__Cr_op_assign_nullopt_t_01220(
                &raw mut (*this).manual_dict_provider_,
                nullopt,
            );
        }
        &raw mut (*this).manual_dict_
    }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy, V: Copy, W: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<__Cr_vector_a38e9<T, allocator<T>>, InnerDomainT, U, V, W>,
        __Cr_vector_a38e9<T, allocator<T>>,
        InnerDomainT,
        U,
        V,
        W,
    >
{
    #[inline]
    pub unsafe fn WithMinSize(
        this: *mut Self,
        s: usize,
    ) -> *mut SequenceContainerOfImpl<__Cr_vector_a38e9<T, allocator<T>>, InnerDomainT, U, V, W> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(!(*this).max_size_.base.base.base.base.base.__Cr_has_value_const_bef97()
                || s <= *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut (*this).max_size_))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    233,
                    c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_i8_array_ref::<37>(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_i8_array_ref::<14>(
                                LogMessage::op_shl_i8_array_ref::<40>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Minimal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be larger than maximal size ".as_ptr() as *const [i8; 37],
                    ),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut (*this).max_size_),
                ));
            }
        }
        (*this).min_size_ = s;
        Self::Self_(this)
    }

    #[inline]
    pub unsafe fn WithMaxSize(
        this: *mut Self,
        s: usize,
    ) -> *mut SequenceContainerOfImpl<__Cr_vector_a38e9<T, allocator<T>>, InnerDomainT, U, V, W> {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_i8_array_ref::<38>(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_i8_array_ref::<14>(
                                LogMessage::op_shl_i8_array_ref::<40>(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl<T: Copy, InnerDomainT: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            __Cr_vector_a38e9<T, allocator<T>>,
            InnerDomainT,
            __Cr_vector_a38e9<T, allocator<T>>,
            ContainerDictionary<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_optional_695cf<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        >,
        __Cr_vector_a38e9<T, allocator<T>>,
        InnerDomainT,
        __Cr_vector_a38e9<T, allocator<T>>,
        ContainerDictionary<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr_optional_695cf<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn WithDictionary(
        this: *mut Self,
        manual_dict: Span<__Cr_vector_a38e9<T, allocator<T>>, *const __Cr_vector_a38e9<T, allocator<T>>>,
    ) -> *mut SequenceContainerOfImpl<
        __Cr_vector_a38e9<T, allocator<T>>,
        InnerDomainT,
        __Cr_vector_a38e9<T, allocator<T>>,
        ContainerDictionary<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr_optional_695cf<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >,
    >
    where
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>: rt::Destroy,
    {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if __Cr_vector_a38e9::<T, allocator<T>>::size(entry) > Self::max_size(this) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        260,
                        c"entry.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<65>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"At least one dictionary entry is larger than max container size.".as_ptr() as *const [i8; 65],
                    ));
                }
            }
            {
                rt::temp!(t_2, DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>);
                let v_3 = t_2.p();
                (*v_3).position_hint = __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*v_3).value, entry);
                ContainerDictionary::<__Cr_vector_a38e9<T, allocator<T>>>::AddEntry(
                    &raw mut (*this).manual_dict_,
                    t_2.live(),
                );
            }
        }
        Self::Self_(this)
    }

    #[inline]
    pub unsafe fn GetValue(
        ret: *mut __Cr_vector_a38e9<T, allocator<T>>,
        this: *const Self,
        value: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(ret, value);
    }

    #[inline]
    pub unsafe fn internal_FromValue_T_const_1274d(
        ret: *mut __Cr_optional_695cf<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
        this: *const Self,
        value: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_optional_695cf::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_T_389_21b91(ret, value);
    }
}

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy, V: Copy, W: Copy>
    ContainerOfImplBase<Derived, T, InnerDomainT, U, V, W>
{
    #[inline]
    pub unsafe fn internal_GetPrinter_const_951c7(this: *const Self) -> ContainerPrinter<Derived, InnerDomainT> {
        ContainerPrinter::<Derived, InnerDomainT> {
            inner_domain: &raw const (*this).inner_,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }

    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        __Cr_optional_15d95::<usize>::value_or_usize_ref(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }

    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }

    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut Derived { this as *mut Derived }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy, V: Copy, W: Copy>
    ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomainT, U, V, W>, T, InnerDomainT, U, V, W>
{
    #[inline]
    pub unsafe fn internal_GetPrinter_const_99025(this: *const Self) -> StringPrinter {
        // std::string has special handling for better output
        StringPrinter { _empty: 0 }
    }
}

impl<T: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            __Cr_vector_a38e9<T, allocator<T>>,
            internal_MapImpl_1f82f<
                ArbitraryBytes_Lambda<T>,
                InRangeImpl<i8>,
                T,
                i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            list_tuple_i8,
            bool,
            __Cr_optional_15d95<bool>,
        >,
        __Cr_vector_a38e9<T, allocator<T>>,
        internal_MapImpl_1f82f<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>, T, i8, __Cr_vector_a38e9<T, allocator<T>>>,
        list_tuple_i8,
        bool,
        __Cr_optional_15d95<bool>,
    >
{
    #[inline]
    pub unsafe fn internal_FromValue_T_const_08ba9(
        ret: *mut __Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>,
        this: *const Self,
        value: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        rt::local!(copus_value, list_tuple_i8);
        list_tuple_i8::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(
            __Cr_vector_a38e9::<T, allocator<T>>::begin_const(value).__i_,
            __Cr_vector_a38e9::<T, allocator<T>>::end_const(value).__i_,
        ) {
            let mut inner_value = internal_MapImpl_1f82f::<
                ArbitraryBytes_Lambda<T>,
                InRangeImpl<i8>,
                T,
                i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >::internal_FromValue_T_const_3b5e9(&raw const (*this).inner_, elem);
            if !inner_value.__Cr_to_bool_const_d0cc5() {
                *ret = __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_tuple_i8::__Cr_push_back_T_f90a5(
                copus_value,
                optional_tuple_i8::__Cr_op_deref_5f06d(&raw mut inner_value),
            );
        }
        __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_ctor_T_389_48c77(
            ret,
            copus_value,
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_a4b27(
        ret: *mut __Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_tuple_i8);
            list_tuple_i8::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = internal_MapImpl_1f82f::<
                    ArbitraryBytes_Lambda<T>,
                    InRangeImpl<i8>,
                    T,
                    i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::internal_ParseCorpus_IRObject_ref_const_6bc5b(
                    &raw const (*this).inner_, elem
                );
                if parsed_elem.__Cr_to_bool_const_d0cc5() {
                    list_tuple_i8::__Cr_insert_T_T_13995(
                        res,
                        __list_const_iterator::<__Cr_tuple_39ed7<i8>>::__Cr_new_T_0113b(list_tuple_i8::end(res)),
                        optional_tuple_i8::__Cr_op_deref_6bdcb(&raw mut parsed_elem),
                    );
                } else {
                    *ret = __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_new_nullopt_t_77985(nullopt);
                    return;
                }
            }
            __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_tuple_i8_ref(ret: *mut IRObject, this: *const Self, v: *const list_tuple_i8) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_tuple_i8::begin_const(v);
        let end_1 = list_tuple_i8::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<i8>>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                internal_MapImpl_1f82f::<
                    ArbitraryBytes_Lambda<T>,
                    InRangeImpl<i8>,
                    T,
                    i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<__Cr_tuple_39ed7<i8>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_tuple_i8_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_tuple_i8,
    ) {
        // Check size.
        if list_tuple_i8::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_tuple_i8::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_tuple_i8::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_tuple_i8::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_tuple_i8::begin_const(corpus_value);
        let end_1 = list_tuple_i8::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<i8>>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                internal_MapImpl_1f82f::<
                    ArbitraryBytes_Lambda<T>,
                    InRangeImpl<i8>,
                    T,
                    i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<__Cr_tuple_39ed7<i8>>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl<T: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            __Cr_vector_a38e9<T, allocator<T>>,
            internal_MapImpl_1f82f<
                ArbitraryBytes_Lambda<T>,
                OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
                T,
                variant_i8_ElementOfImplCorpusType,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            list_ff33,
            bool,
            __Cr_optional_15d95<bool>,
        >,
        __Cr_vector_a38e9<T, allocator<T>>,
        internal_MapImpl_1f82f<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            T,
            variant_i8_ElementOfImplCorpusType,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        list_ff33,
        bool,
        __Cr_optional_15d95<bool>,
    >
{
    #[inline]
    pub unsafe fn internal_FromValue_T_const_9d9f1(
        ret: *mut __Cr_optional_695cf<list_ff33, __optional_move_base_8618>,
        this: *const Self,
        value: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        rt::local!(copus_value, list_ff33);
        list_ff33::ctor(copus_value);
        let _copus_value = rt::guard(copus_value);
        for elem in rt::each(
            __Cr_vector_a38e9::<T, allocator<T>>::begin_const(value).__i_,
            __Cr_vector_a38e9::<T, allocator<T>>::end_const(value).__i_,
        ) {
            let mut inner_value = internal_MapImpl_1f82f::<
                ArbitraryBytes_Lambda<T>,
                OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
                T,
                variant_i8_ElementOfImplCorpusType,
                __Cr_vector_a38e9<T, allocator<T>>,
            >::internal_FromValue_T_const_3b5e9(&raw const (*this).inner_, elem);
            if !optional_f4fa::__Cr_to_bool_const_f2ef7(&raw const inner_value) {
                *ret = __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            list_ff33::__Cr_push_back_T_f90a5(copus_value, optional_f4fa::__Cr_op_deref_b3fa7(&raw mut inner_value));
        }
        __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_ctor_T_389_48c77(ret, copus_value);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_bf66f(
        ret: *mut __Cr_optional_695cf<list_ff33, __optional_move_base_8618>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !__Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
                *ret = __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            rt::local!(res, list_ff33);
            list_ff33::ctor(res);
            let _res = rt::guard(res);
            let range_1 = __Cr_optional_15d95::<Span<IRObject, *const IRObject>>::__Cr_op_deref_c7901(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = internal_MapImpl_1f82f::<
                    ArbitraryBytes_Lambda<T>,
                    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
                    T,
                    variant_i8_ElementOfImplCorpusType,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::internal_ParseCorpus_IRObject_ref_const_c8677(
                    &raw const (*this).inner_, elem
                );
                if optional_f4fa::__Cr_to_bool_const_f2ef7(&raw const parsed_elem) {
                    list_ff33::__Cr_insert_T_T_13995(
                        res,
                        __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_new_T_0113b(
                            list_ff33::end(res),
                        ),
                        optional_f4fa::__Cr_op_deref_6b635(&raw mut parsed_elem),
                    );
                } else {
                    *ret =
                        __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_new_nullopt_t_77985(nullopt);
                    return;
                }
            }
            __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_ctor_T_389_48c77(ret, res);
        }
    }

    #[inline]
    pub unsafe fn SerializeCorpus_list_ff33_ref(ret: *mut IRObject, this: *const Self, v: *const list_ff33) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        let mut begin_1 = list_ff33::begin_const(v);
        let end_1 = list_ff33::end_const(v);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>(begin_1, end_1) {
            let elem = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                internal_MapImpl_1f82f::<
                    ArbitraryBytes_Lambda<T>,
                    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
                    T,
                    variant_i8_ElementOfImplCorpusType,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::SerializeCorpus_tuple_e895_ref(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_list_ff33_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_ff33,
    ) {
        // Check size.
        if list_ff33::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_ff33::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_ff33::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_ff33::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_ff33::begin_const(corpus_value);
        let end_1 = list_ff33::end_const(corpus_value);
        while __Cr_op_ne_T_T_7f2bb::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>(begin_1, end_1) {
            {
                let elem = begin_1.op_deref();
                let mut s = rt::room!(Status);
                internal_MapImpl_1f82f::<
                    ArbitraryBytes_Lambda<T>,
                    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
                    T,
                    variant_i8_ElementOfImplCorpusType,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >::ValidateCorpusValue_tuple_e895_ref(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl<T: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            __Cr_vector_a38e9<T, allocator<T>>,
            ArbitraryImpl<T>,
            __Cr_vector_a38e9<T, allocator<T>>,
            ContainerDictionary<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_optional_695cf<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        >,
        __Cr_vector_a38e9<T, allocator<T>>,
        ArbitraryImpl<T>,
        __Cr_vector_a38e9<T, allocator<T>>,
        ContainerDictionary<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr_optional_695cf<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        // Check size.
        if __Cr_vector_a38e9::<T, allocator<T>>::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t_2, AlphaNum);
                rt::local!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, __Cr_vector_a38e9::<T, allocator<T>>::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this)
            && __Cr_vector_a38e9::<T, allocator<T>>::size(corpus_value) > Self::max_size(this)
        {
            {
                rt::local!(t_7, AlphaNum);
                rt::local!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, __Cr_vector_a38e9::<T, allocator<T>>::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(
            __Cr_vector_a38e9::<T, allocator<T>>::begin_const(corpus_value).__i_,
            __Cr_vector_a38e9::<T, allocator<T>>::end_const(corpus_value).__i_,
        ) {
            let mut s = rt::room!(Status);
            ArbitraryImpl::<T>::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::local!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    StrCat(
                        t_11.p(),
                        {
                            t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_13
                        },
                        {
                            AlphaNum::ctor(t_12, i);
                            t_12
                        },
                    );
                    Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        OkStatus(ret);
    }
}

pub const kPermanentDictMaxSize: usize = 512;

// Base class for associative container domains, such as Domain<std::set> and
// Domain<absl::flat_hash_map>; these container have a key_type, used for
// element access by key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssociativeContainerOfImpl<T, InnerDomain, U> {
    pub base: ContainerOfImplBase<
        AssociativeContainerOfImpl<T, InnerDomain, U>,
        T,
        InnerDomain,
        __Cr_list_f801f<U, allocator<U>>,
        bool,
        __Cr_optional_15d95<bool>,
    >,
    pub _of: std::marker::PhantomData<U>,
}

pub type AssociativeContainerOfImpl_map_string_Value_0029 =
    AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7, tuple_string_CopyableAny>;

impl rt::Destroy for AssociativeContainerOfImpl_map_string_Value_0029 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssociativeContainerOfImpl_map_string_Value_0029) {
        AssociativeContainerOfImpl_map_string_Value_0029::internal_dtor_b419c(this)
    }
}

impl AssociativeContainerOfImpl_map_string_Value_0029 {
    #[inline]
    pub unsafe fn internal_ctor_AssociativeContainerOfImpl_map_string_Value_002_27ecd(
        this: *mut Self,
        p1: *const Self,
    ) {
        ContainerOfImplBase_7ef9::internal_ctor_ContainerOfImplBase_7ef9_ref_3ac29(
            this as *mut ContainerOfImplBase_7ef9,
            p1 as *const ContainerOfImplBase_7ef9,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_AssociativeContainerOfImpl_map_string_Value_002_1b603(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_7ef9::internal_ctor_ContainerOfImplBase_7ef9_ref_440d2(
            this as *mut ContainerOfImplBase_7ef9,
            p1 as *mut ContainerOfImplBase_7ef9,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_b419c(this: *mut Self) {
        ContainerOfImplBase_7ef9::internal_dtor_d5b9f(this as *mut ContainerOfImplBase_7ef9);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_22b7(this: *mut Self, inner: *mut AggregateOfImpl_22b7) {
        {
            rt::temp!(t_1, AggregateOfImpl_22b7);
            AggregateOfImpl_22b7::internal_ctor_AggregateOfImpl_22b7_ref_2f0f4(t_1.p(), inner);
            ContainerOfImplBase_7ef9::ctor_AggregateOfImpl_22b7(this as *mut ContainerOfImplBase_7ef9, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_4dc15(
        ret: *mut list_tuple_string_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>);
            DomainBase_83d0::domain_implementor_MaybeGetRandomSeed_BitGenRef_6f04f(
                &raw mut seed,
                this as *mut DomainBase_83d0,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_tuple_string_CopyableAny::ctor_list_tuple_string_CopyableAny_ref(ret, __Cr_optional_695cf::<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>::__Cr_op_deref_6c06b(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_7ef9::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_7ef9, prng);
        list_tuple_string_CopyableAny::ctor(ret);
        let _val = rt::guard(ret);
        Self::Grow_list_tuple_string_CopyableAny_ref(this, ret, prng, size, 10000);
        if list_tuple_string_CopyableAny::size(ret)
            < ContainerOfImplBase_7ef9::min_size(this as *const ContainerOfImplBase_7ef9)
        {
            // We tried to make a container with the minimum specified size and we
            // could not after a lot of attempts. This could be caused by an
            // unsatisfiable domain, such as one where the minimum desired size is
            // greater than the number of unique `value_type` values that exist; for
            // example, a uint8_t has only 256 possible values, so we can't create
            // a std::set<uint8_t> whose size is greater than 256, as requested here:
            //
            //    SetOf(Arbitrary<uint8_t>()).WithMinSize(300)
            //
            // Abort the test and inform the user.
            {
                let mut t_2 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                let mut t_3 = rt::room!(usize);
                let mut t_4 = rt::room!(usize);
                rt::temp!(t_1, string);
                StrFormat_usize_usize(
                    t_1.p(),
                    {
                        t_2 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"\n\n[!] Ineffective use of WithSize()/WithMinSize() detected!\n\nThe domain failed trying to find enough values that satisfy the constraints.\nThe minimum size requested is %u and we could only find %u elements.\n\nPlease verify that the inner domain can provide enough values.\n".as_ptr());
                        &raw const t_2
                    },
                    {
                        t_3 = ContainerOfImplBase_7ef9::min_size(this as *const ContainerOfImplBase_7ef9);
                        &raw const t_3
                    },
                    {
                        t_4 = list_tuple_string_CopyableAny::size(ret);
                        &raw const t_4
                    },
                );
                AbortInTest(t_1.live())
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn GrowOne_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        val: *mut list_tuple_string_CopyableAny,
        prng: BitGenRef,
    ) {
        let kFailuresAllowed: usize = 100;
        Self::Grow_list_tuple_string_CopyableAny_ref(this, val, prng, 1, kFailuresAllowed);
    }

    // Try to grow `val` by `n` elements.
    #[inline]
    pub unsafe fn Grow_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        val: *mut list_tuple_string_CopyableAny,
        prng: BitGenRef,
        n: usize,
        mut failures_allowed: usize,
    ) {
        // Try a few times to insert a new element (correctly assuming the
        // initialization yields a random element if possible). We might get
        // duplicates. But don't try forever because we might be at the limit of the
        // container. Eg a set<char> with 256 elements can't grow anymore.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        let mut real_value = rt::room!(map_string_Value);
        ContainerOfImplBase_7ef9::GetValue_list_tuple_string_CopyableAny_ref(
            &raw mut real_value,
            this as *const ContainerOfImplBase_7ef9,
            val,
        );
        let _real_value = rt::guard(&raw mut real_value);
        let final_size = map_string_Value::size(&raw const real_value).wrapping_add(n);
        while map_string_Value::size(&raw const real_value) < final_size {
            let mut new_element = rt::room!(tuple_string_CopyableAny);
            AggregateOfImpl_22b7::internal_Init_BitGenRef_33254(
                &raw mut new_element,
                &raw mut (*this).base.inner_,
                prng,
            );
            let _new_element = rt::guard(&raw mut new_element);
            if {
                rt::temp!(t_1, pair<string, Value>);
                AggregateOfImpl_22b7::GetValue_tuple_string_CopyableAny_ref(
                    t_1.p(),
                    &raw const (*this).base.inner_,
                    &raw const new_element,
                );
                map_string_Value::insert_pair_string_Value_0(&raw mut real_value, t_1.live()).second
            } {
                list_tuple_string_CopyableAny::__Cr_push_back_tuple_string_CopyableAny_ref_c2223(
                    val,
                    &raw mut new_element,
                );
            } else {
                // Just stop if we reached the allowed failures.
                // Let the caller decide what to do.
                let is_2 = failures_allowed == 0;
                failures_allowed = failures_allowed.wrapping_sub(1);
                if is_2 {
                    return;
                }
            }
        }
    }

    // Try to mutate the element in `it`.
    #[inline]
    pub unsafe fn MutateElement_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        val: *mut list_tuple_string_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<tuple_string_CopyableAny>,
    ) {
        let mut failures_allowed: usize = 100;
        // Try a few times to mutate the element.
        // If the mutation reduces the number of elements in the container it means
        // we made the key collide with an existing element. Don't try forever as
        // there might not be any other value that we can mutate to.
        // Eg a set<char> with 256 elements can't mutate any of its elements.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        rt::local!(original_element_list, list_tuple_string_CopyableAny);
        list_tuple_string_CopyableAny::ctor(original_element_list);
        let _original_element_list = rt::guard(original_element_list);
        list_tuple_string_CopyableAny::splice_T(
            original_element_list,
            __list_const_iterator::<tuple_string_CopyableAny>::__Cr_new_T_0113b(list_tuple_string_CopyableAny::end(
                original_element_list,
            )),
            val,
            __list_const_iterator::<tuple_string_CopyableAny>::__Cr_new_T_0113b(it),
        );
        let mut real_value = rt::room!(map_string_Value);
        ContainerOfImplBase_7ef9::GetValue_list_tuple_string_CopyableAny_ref(
            &raw mut real_value,
            this as *const ContainerOfImplBase_7ef9,
            val,
        );
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            rt::local!(new_element, tuple_string_CopyableAny);
            tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_71026(
                new_element,
                list_tuple_string_CopyableAny::front(original_element_list),
            );
            let _new_element = rt::guard(new_element);
            AggregateOfImpl_22b7::Mutate_tuple_string_CopyableAny_ref(
                &raw mut (*this).base.inner_,
                new_element,
                prng,
                metadata,
                only_shrink,
            );
            if {
                rt::temp!(t_1, pair<string, Value>);
                AggregateOfImpl_22b7::GetValue_tuple_string_CopyableAny_ref(
                    t_1.p(),
                    &raw const (*this).base.inner_,
                    new_element,
                );
                map_string_Value::insert_pair_string_Value_0(&raw mut real_value, t_1.live()).second
            } {
                list_tuple_string_CopyableAny::__Cr_push_back_tuple_string_CopyableAny_ref_c2223(val, new_element);
                return;
            } else {
                failures_allowed = failures_allowed.wrapping_sub(1);
            }
        }
        // Give up and put the element back.
        list_tuple_string_CopyableAny::splice(
            val,
            __list_const_iterator::<tuple_string_CopyableAny>::__Cr_new_T_0113b(list_tuple_string_CopyableAny::end(
                val,
            )),
            original_element_list,
        );
    }
}

pub type AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 =
    AssociativeContainerOfImpl<set_i32, InRangeImpl<i32>, i32>;

impl rt::Destroy for AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32) {
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::internal_dtor_fb196(this)
    }
}

impl AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__fdb7c(
        this: *mut Self,
        p1: *const Self,
    ) {
        ContainerOfImplBase_9389::internal_ctor_ContainerOfImplBase_9389_ref_93fab(
            this as *mut ContainerOfImplBase_9389,
            p1 as *const ContainerOfImplBase_9389,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__110f8(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_9389::internal_ctor_ContainerOfImplBase_9389_ref_416a3(
            this as *mut ContainerOfImplBase_9389,
            p1 as *mut ContainerOfImplBase_9389,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_fb196(this: *mut Self) {
        ContainerOfImplBase_9389::internal_dtor_b0a8a(this as *mut ContainerOfImplBase_9389);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut InRangeImpl<i32>) {
        {
            rt::temp!(t_1, InRangeImpl<i32>);
            InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
            ContainerOfImplBase_9389::internal_ctor_InRangeImpl_i32_001b2(
                this as *mut ContainerOfImplBase_9389,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_aeb3a(ret: *mut list_i32, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>);
            DomainBase_ee10::domain_implementor_MaybeGetRandomSeed_BitGenRef_4f3c8(
                &raw mut seed,
                this as *mut DomainBase_ee10,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                list_i32::ctor_list_i32_ref(
                    ret,
                    __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_op_deref_6c06b(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_9389::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_9389, prng);
        list_i32::ctor(ret);
        let _val = rt::guard(ret);
        Self::Grow(this, ret, prng, size, 10000);
        if list_i32::size(ret) < ContainerOfImplBase_9389::min_size(this as *const ContainerOfImplBase_9389) {
            // We tried to make a container with the minimum specified size and we
            // could not after a lot of attempts. This could be caused by an
            // unsatisfiable domain, such as one where the minimum desired size is
            // greater than the number of unique `value_type` values that exist; for
            // example, a uint8_t has only 256 possible values, so we can't create
            // a std::set<uint8_t> whose size is greater than 256, as requested here:
            //
            //    SetOf(Arbitrary<uint8_t>()).WithMinSize(300)
            //
            // Abort the test and inform the user.
            {
                let mut t_2 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                let mut t_3 = rt::room!(usize);
                let mut t_4 = rt::room!(usize);
                rt::temp!(t_1, string);
                StrFormat_usize_usize(
                    t_1.p(),
                    {
                        t_2 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"\n\n[!] Ineffective use of WithSize()/WithMinSize() detected!\n\nThe domain failed trying to find enough values that satisfy the constraints.\nThe minimum size requested is %u and we could only find %u elements.\n\nPlease verify that the inner domain can provide enough values.\n".as_ptr());
                        &raw const t_2
                    },
                    {
                        t_3 = ContainerOfImplBase_9389::min_size(this as *const ContainerOfImplBase_9389);
                        &raw const t_3
                    },
                    {
                        t_4 = list_i32::size(ret);
                        &raw const t_4
                    },
                );
                AbortInTest(t_1.live())
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_i32, prng: BitGenRef) {
        let kFailuresAllowed: usize = 100;
        Self::Grow(this, val, prng, 1, kFailuresAllowed);
    }

    #[inline]
    pub unsafe fn Grow(this: *mut Self, val: *mut list_i32, prng: BitGenRef, n: usize, mut failures_allowed: usize) {
        // Try a few times to insert a new element (correctly assuming the
        // initialization yields a random element if possible). We might get
        // duplicates. But don't try forever because we might be at the limit of the
        // container. Eg a set<char> with 256 elements can't grow anymore.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        let mut real_value = rt::room!(set_i32);
        ContainerOfImplBase_9389::GetValue_list_i32_ref(
            &raw mut real_value,
            this as *const ContainerOfImplBase_9389,
            val,
        );
        let _real_value = rt::guard(&raw mut real_value);
        let final_size = set_i32::__Cr_size_const_35003(&raw const real_value).wrapping_add(n);
        while set_i32::__Cr_size_const_35003(&raw const real_value) < final_size {
            let mut new_element = InRangeImpl::<i32>::internal_Init_BitGenRef_77b4f(&raw mut (*this).base.inner_, prng);
            if set_i32::__Cr_insert_i32_ref_f43d0(
                &raw mut real_value,
                &mut DomainBase_InRangeImpl_i32_i32::GetValue(
                    &raw mut (*this).base.inner_ as *const DomainBase_InRangeImpl_i32_i32,
                    new_element,
                ),
            )
            .second
            {
                list_i32::__Cr_push_back_i32_ref_5a43b(val, &raw mut new_element);
            } else {
                // Just stop if we reached the allowed failures.
                // Let the caller decide what to do.
                let is_1 = failures_allowed == 0;
                failures_allowed = failures_allowed.wrapping_sub(1);
                if is_1 {
                    return;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        val: *mut list_i32,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<i32>,
    ) {
        let mut failures_allowed: usize = 100;
        // Try a few times to mutate the element.
        // If the mutation reduces the number of elements in the container it means
        // we made the key collide with an existing element. Don't try forever as
        // there might not be any other value that we can mutate to.
        // Eg a set<char> with 256 elements can't mutate any of its elements.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        rt::local!(original_element_list, list_i32);
        list_i32::ctor(original_element_list);
        let _original_element_list = rt::guard(original_element_list);
        list_i32::splice_T(
            original_element_list,
            __list_const_iterator::<i32>::__Cr_new_T_0113b(list_i32::end(original_element_list)),
            val,
            __list_const_iterator::<i32>::__Cr_new_T_0113b(it),
        );
        let mut real_value = rt::room!(set_i32);
        ContainerOfImplBase_9389::GetValue_list_i32_ref(
            &raw mut real_value,
            this as *const ContainerOfImplBase_9389,
            val,
        );
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            let mut new_element = *list_i32::front(original_element_list);
            InRangeImpl::<i32>::Mutate_i32_ref(
                &raw mut (*this).base.inner_,
                &raw mut new_element,
                prng,
                metadata,
                only_shrink,
            );
            if set_i32::__Cr_insert_i32_ref_f43d0(
                &raw mut real_value,
                &mut DomainBase_InRangeImpl_i32_i32::GetValue(
                    &raw mut (*this).base.inner_ as *const DomainBase_InRangeImpl_i32_i32,
                    new_element,
                ),
            )
            .second
            {
                list_i32::__Cr_push_back_i32_ref_5a43b(val, &raw mut new_element);
                return;
            } else {
                failures_allowed = failures_allowed.wrapping_sub(1);
            }
        }
        // Give up and put the element back.
        list_i32::splice(
            val,
            __list_const_iterator::<i32>::__Cr_new_T_0113b(list_i32::end(val)),
            original_element_list,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase<T, InnerDomain, U, V, W> {
    pub base: ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>,
}

pub type SequenceContainerOfImplBase_727b = SequenceContainerOfImplBase<
    string,
    ArbitraryImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_DictionaryEntry_string,
>;

impl SequenceContainerOfImplBase_727b {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_727b_ref_f4554(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_80f1::internal_ctor_ContainerOfImplBase_80f1_ref_3ea7c(
            this as *mut ContainerOfImplBase_80f1,
            p1 as *const ContainerOfImplBase_80f1,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_727b_ref_89092(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_80f1::internal_ctor_ContainerOfImplBase_80f1_ref_80910(
            this as *mut ContainerOfImplBase_80f1,
            p1 as *mut ContainerOfImplBase_80f1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_57292(this: *mut Self) {
        ContainerOfImplBase_80f1::internal_dtor_a4a6f(this as *mut ContainerOfImplBase_80f1);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { ContainerOfImplBase_80f1::ctor(this as *mut ContainerOfImplBase_80f1); }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_1d092(ret: *mut string, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<string, __optional_move_base_string_0>);
            DomainBase_9fdc::domain_implementor_MaybeGetRandomSeed_BitGenRef_24d6b(
                &raw mut seed,
                this as *mut DomainBase_9fdc,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                string::__Cr_ctor_string_ref_366d5(
                    ret,
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_80f1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_80f1, prng);
        string::ctor(ret);
        let _val = rt::guard(ret);
        while string::__Cr_size_const_a6eef(ret) < size {
            string::insert___wrap_iter_const_i8_ptr(
                ret,
                __wrap_iter::<*const i8>::new_T_56(string::end(ret)),
                ArbitraryImpl::<i8>::internal_Init_BitGenRef_7a202(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_4785(
        ret: *mut StatusOr_string,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_string_ArbitraryImpl_i8>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_string::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_string_ArbitraryImpl_i8>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8>,
        ) {
            if ContainerOfImplBase_80f1::min_size(this as *const ContainerOfImplBase_80f1) > 0 {
                TraversalContext::<SequenceContainerOfImpl_string_ArbitraryImpl_i8>::domain_implementor_FailWithBudgetExceeded_5344e(ctx as *mut TraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_string_ArbitraryImpl_i8>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_string_ArbitraryImpl_i8>,
                    );
                    StatusOr_string::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, string);
                string::ctor(t_2.p());
                StatusOr_string::ctor_string_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<string, __optional_move_base_string_0>);
            DomainBase_9fdc::domain_implementor_MaybeGetRandomSeed_BitGenRef_24d6b(
                &raw mut seed,
                this as *mut DomainBase_9fdc,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_string::ctor_string_0(
                    ret,
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_80f1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_80f1, prng);
        rt::local!(val, string);
        string::ctor(val);
        let _val = rt::guard(val);
        while string::__Cr_size_const_a6eef(val) < size {
            let mut elem = rt::room!(StatusOr_i8);
            DomainBase_ArbitraryImpl_i8_i8::InitWithTraversalCtx_InitTraversalContext_ArbitraryImpl_i8(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_ArbitraryImpl_i8_i8,
                prng,
                &mut rt::scoped(InitTraversalContext::<ArbitraryImpl<i8>>::new::<
                    SequenceContainerOfImpl_string_ArbitraryImpl_i8,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_i8::absl_ok_const_85209(&raw const elem) {
                if string::__Cr_size_const_a6eef(val)
                    >= ContainerOfImplBase_80f1::min_size(this as *const ContainerOfImplBase_80f1)
                {
                    StatusOr_string::ctor_string_0(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_i8::absl_status_667df(t_3.p(), &raw mut elem);
                    StatusOr_string::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            string::insert___wrap_iter_const_i8_ptr(
                val,
                __wrap_iter::<*const i8>::new_T_56(string::end(val)),
                *OperatorBase::<i8>::internal_statusor_op_deref_c126d(&raw mut elem as *mut OperatorBase<i8>),
            );
        }
        StatusOr_string::ctor_string_0(ret, val);
    }

    #[inline]
    pub unsafe fn internal_MutateElement_string_ref_BitGenRef_MutationMetadata_ref_bool__6b8ab(
        this: *mut Self,
        p1: *mut string,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter<*mut i8>,
    ) {
        ArbitraryImpl::<i8>::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

pub type SequenceContainerOfImplBase_3606 = SequenceContainerOfImplBase<
    string,
    InRangeImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_DictionaryEntry_string,
>;

impl SequenceContainerOfImplBase_3606 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_3606_ref_47cbe(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_1892::internal_ctor_ContainerOfImplBase_1892_ref_9af84(
            this as *mut ContainerOfImplBase_1892,
            p1 as *const ContainerOfImplBase_1892,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_3606_ref_670b6(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_1892::internal_ctor_ContainerOfImplBase_1892_ref_00ae6(
            this as *mut ContainerOfImplBase_1892,
            p1 as *mut ContainerOfImplBase_1892,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_76b74(this: *mut Self) {
        ContainerOfImplBase_1892::internal_dtor_89c6b(this as *mut ContainerOfImplBase_1892);
    }

    #[inline]
    pub unsafe fn ctor_InRangeImpl_i8(this: *mut Self, inner: *mut InRangeImpl<i8>) {
        {
            rt::temp!(t_1, InRangeImpl<i8>);
            InRangeImpl::<i8>::internal_ctor_InRangeImpl_i8_ref_d4002(t_1.p(), inner);
            ContainerOfImplBase_1892::ctor_InRangeImpl_i8(this as *mut ContainerOfImplBase_1892, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_ebaa0(ret: *mut string, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<string, __optional_move_base_string_0>);
            DomainBase_1034::domain_implementor_MaybeGetRandomSeed_BitGenRef_786f1(
                &raw mut seed,
                this as *mut DomainBase_1034,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                string::__Cr_ctor_string_ref_366d5(
                    ret,
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_1892::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_1892, prng);
        string::ctor(ret);
        let _val = rt::guard(ret);
        while string::__Cr_size_const_a6eef(ret) < size {
            string::insert___wrap_iter_const_i8_ptr(
                ret,
                __wrap_iter::<*const i8>::new_T_56(string::end(ret)),
                InRangeImpl::<i8>::internal_Init_BitGenRef_7a4ff(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_1a8f(
        ret: *mut StatusOr_string,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_string_InRangeImpl_i8>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_string::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_string_InRangeImpl_i8>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8>,
        ) {
            if ContainerOfImplBase_1892::min_size(this as *const ContainerOfImplBase_1892) > 0 {
                TraversalContext::<SequenceContainerOfImpl_string_InRangeImpl_i8>::domain_implementor_FailWithBudgetExceeded_0dcfb(ctx as *mut TraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_string_InRangeImpl_i8>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_string_InRangeImpl_i8>,
                    );
                    StatusOr_string::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, string);
                string::ctor(t_2.p());
                StatusOr_string::ctor_string_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<string, __optional_move_base_string_0>);
            DomainBase_1034::domain_implementor_MaybeGetRandomSeed_BitGenRef_786f1(
                &raw mut seed,
                this as *mut DomainBase_1034,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_string::ctor_string_0(
                    ret,
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_1892::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_1892, prng);
        rt::local!(val, string);
        string::ctor(val);
        let _val = rt::guard(val);
        while string::__Cr_size_const_a6eef(val) < size {
            let mut elem = rt::room!(StatusOr_i8);
            DomainBase_InRangeImpl_i8_i8::InitWithTraversalCtx_InitTraversalContext_InRangeImpl_i8(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_InRangeImpl_i8_i8,
                prng,
                &mut rt::scoped(InitTraversalContext::<InRangeImpl<i8>>::new::<
                    SequenceContainerOfImpl_string_InRangeImpl_i8,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_i8::absl_ok_const_85209(&raw const elem) {
                if string::__Cr_size_const_a6eef(val)
                    >= ContainerOfImplBase_1892::min_size(this as *const ContainerOfImplBase_1892)
                {
                    StatusOr_string::ctor_string_0(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_i8::absl_status_667df(t_3.p(), &raw mut elem);
                    StatusOr_string::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            string::insert___wrap_iter_const_i8_ptr(
                val,
                __wrap_iter::<*const i8>::new_T_56(string::end(val)),
                *OperatorBase::<i8>::internal_statusor_op_deref_c126d(&raw mut elem as *mut OperatorBase<i8>),
            );
        }
        StatusOr_string::ctor_string_0(ret, val);
    }

    #[inline]
    pub unsafe fn internal_MutateElement_string_ref_BitGenRef_MutationMetadata_ref_bool__66e7f(
        this: *mut Self,
        p1: *mut string,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter<*mut i8>,
    ) {
        InRangeImpl::<i8>::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

pub type SequenceContainerOfImplBase_b9c3 = SequenceContainerOfImplBase<
    __Cr_vector_Value_e452e,
    Domain<Value>,
    list_CopyableAny,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_b9c3 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_b9c3_ref_af810(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_69ee::internal_ctor_ContainerOfImplBase_69ee_ref_22d68(
            this as *mut ContainerOfImplBase_69ee,
            p1 as *const ContainerOfImplBase_69ee,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_b9c3_ref_974d0(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_69ee::internal_ctor_ContainerOfImplBase_69ee_ref_5ab97(
            this as *mut ContainerOfImplBase_69ee,
            p1 as *mut ContainerOfImplBase_69ee,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_e52da(this: *mut Self) {
        ContainerOfImplBase_69ee::internal_dtor_af62d(this as *mut ContainerOfImplBase_69ee);
    }

    #[inline]
    pub unsafe fn ctor_Domain_Value(this: *mut Self, inner: *mut Domain<Value>) {
        {
            rt::temp!(t_1, Domain<Value>);
            Domain::<Value>::ctor::<
                unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
                unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
            >(t_1.p(), inner);
            ContainerOfImplBase_69ee::ctor_Domain_Value(this as *mut ContainerOfImplBase_69ee, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_6dadc(ret: *mut list_CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
            DomainBase_5dd0::domain_implementor_MaybeGetRandomSeed_BitGenRef_01252(
                &raw mut seed,
                this as *mut DomainBase_5dd0,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_CopyableAny::ctor_list_CopyableAny_ref(ret, __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_op_deref_6c06b(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_69ee::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_69ee, prng);
        list_CopyableAny::ctor(ret);
        let _val = rt::guard(ret);
        while list_CopyableAny::size(ret) < size {
            {
                rt::temp!(t_1, CopyableAny);
                list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                    ret,
                    __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(list_CopyableAny::end(ret)),
                    {
                        Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(t_1.p(), &raw mut (*this).base.inner_, prng);
                        t_1.live()
                    },
                );
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_3e62(
        ret: *mut StatusOr_list_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_Value_Domain_Value>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_CopyableAny::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_Value_Domain_Value>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value>,
        ) {
            if ContainerOfImplBase_69ee::min_size(this as *const ContainerOfImplBase_69ee) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_Value_Domain_Value>::domain_implementor_FailWithBudgetExceeded_3f616(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_Value_Domain_Value>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_Value_Domain_Value>,
                    );
                    StatusOr_list_CopyableAny::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_CopyableAny);
                list_CopyableAny::ctor(t_2.p());
                StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
            DomainBase_5dd0::domain_implementor_MaybeGetRandomSeed_BitGenRef_01252(
                &raw mut seed,
                this as *mut DomainBase_5dd0,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_op_deref_a3bed(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_69ee::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_69ee, prng);
        rt::local!(val, list_CopyableAny);
        list_CopyableAny::ctor(val);
        let _val = rt::guard(val);
        while list_CopyableAny::size(val) < size {
            let mut elem = rt::room!(StatusOr_CopyableAny);
            Domain::<Value>::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext::<Domain<Value>>::new::<
                    SequenceContainerOfImpl_vector_Value_Domain_Value,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_CopyableAny::absl_ok_const_2a577(&raw const elem) {
                if list_CopyableAny::size(val)
                    >= ContainerOfImplBase_69ee::min_size(this as *const ContainerOfImplBase_69ee)
                {
                    StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_CopyableAny::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_list_CopyableAny::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                val,
                __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(list_CopyableAny::end(val)),
                OperatorBase::<CopyableAny>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<CopyableAny>,
                ),
            );
        }
        StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn internal_CountNumberOfFields_list_CopyableAny_ref_04321(
        this: *mut Self,
        val: *mut list_CopyableAny,
    ) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while __Cr_op_ne_T_T_62e59::<CopyableAny>(begin_1, end_1) {
            let i = begin_1.op_deref();
            total_weight = total_weight.wrapping_add(
                Domain::<Value>::fuzztest_CountNumberOfFields_CopyableAny_ref_d177a(&raw mut (*this).base.inner_, i),
            );
            __list_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        total_weight
    }

    #[inline]
    pub unsafe fn internal_MutateSelectedField_list_CopyableAny_ref_BitGenRef_MutationMetadata_8d4e4(
        this: *mut Self,
        val: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while __Cr_op_ne_T_T_62e59::<CopyableAny>(begin_1, end_1) {
            let i = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(
                Domain::<Value>::fuzztest_MutateSelectedField_CopyableAny_ref_BitGenRef_MutationMetadata_ref__6126d(
                    &raw mut (*this).base.inner_,
                    i,
                    prng,
                    metadata,
                    only_shrink,
                    selected_field_index.wrapping_sub(field_counter),
                ),
            );
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        field_counter
    }

    #[inline]
    pub unsafe fn internal_GrowOne_list_CopyableAny_ref_BitGenRef_e1c61(
        this: *mut Self,
        val: *mut list_CopyableAny,
        prng: BitGenRef,
    ) {
        {
            rt::temp!(t_1, CopyableAny);
            list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                val,
                __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<CopyableAny>(
                        val,
                        include_end::kYes,
                        prng,
                    ),
                ),
                {
                    Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn internal_MutateElement_list_CopyableAny_ref_BitGenRef_MutationMetadata_752b1(
        this: *mut Self,
        p1: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<CopyableAny>,
    ) {
        Domain::<Value>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_4cf3 = SequenceContainerOfImplBase<
    vector_i32,
    InRangeImpl<i32>,
    vector_i32,
    ContainerDictionary<vector_i32>,
    optional_DictionaryEntry_vector_i32,
>;

impl SequenceContainerOfImplBase_4cf3 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4cf3_ref_80aff(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_1da4::internal_ctor_ContainerOfImplBase_1da4_ref_10e09(
            this as *mut ContainerOfImplBase_1da4,
            p1 as *const ContainerOfImplBase_1da4,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4cf3_ref_28e05(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_1da4::internal_ctor_ContainerOfImplBase_1da4_ref_e2198(
            this as *mut ContainerOfImplBase_1da4,
            p1 as *mut ContainerOfImplBase_1da4,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_b7ace(this: *mut Self) {
        ContainerOfImplBase_1da4::internal_dtor_7d068(this as *mut ContainerOfImplBase_1da4);
    }

    #[inline]
    pub unsafe fn ctor_InRangeImpl_i32(this: *mut Self, inner: *mut InRangeImpl<i32>) {
        {
            rt::temp!(t_1, InRangeImpl<i32>);
            InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
            ContainerOfImplBase_1da4::internal_ctor_InRangeImpl_i32_a5548(
                this as *mut ContainerOfImplBase_1da4,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_34475(ret: *mut vector_i32, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<vector_i32, __optional_move_base_vector_i32_0>);
            DomainBase_ca60::domain_implementor_MaybeGetRandomSeed_BitGenRef_e6b85(
                &raw mut seed,
                this as *mut DomainBase_ca60,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<vector_i32, __optional_move_base_vector_i32_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                vector_i32::__Cr_ctor_T_b7b0f(
                    ret,
                    __Cr_optional_695cf::<vector_i32, __optional_move_base_vector_i32_0>::__Cr_op_deref_6c06b(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_1da4::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_1da4, prng);
        *ret = vector_i32::new();
        let _val = rt::guard(ret);
        while vector_i32::size(ret) < size {
            vector_i32::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const i32>::new_T_56(vector_i32::end(ret)),
                &mut InRangeImpl::<i32>::internal_Init_BitGenRef_77b4f(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_cb86(
        ret: *mut StatusOr_vector_i32,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_vector_i32::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>,
        ) {
            if ContainerOfImplBase_1da4::min_size(this as *const ContainerOfImplBase_1da4) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>::domain_implementor_FailWithBudgetExceeded_87779(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_i32_InRangeImpl_i32>,
                    );
                    StatusOr_vector_i32::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            StatusOr_vector_i32::absl_ctor_T_442_8166d(ret, &mut rt::scoped(vector_i32::new()).0);
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<vector_i32, __optional_move_base_vector_i32_0>);
            DomainBase_ca60::domain_implementor_MaybeGetRandomSeed_BitGenRef_e6b85(
                &raw mut seed,
                this as *mut DomainBase_ca60,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<vector_i32, __optional_move_base_vector_i32_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                StatusOr_vector_i32::absl_ctor_T_442_8166d(
                    ret,
                    __Cr_optional_695cf::<vector_i32, __optional_move_base_vector_i32_0>::__Cr_op_deref_a3bed(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_1da4::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_1da4, prng);
        let mut val = vector_i32::new();
        let _val = rt::guard(&raw mut val);
        while vector_i32::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_TimeBudgetType);
            DomainBase_InRangeImpl_i32_i32::InitWithTraversalCtx_InitTraversalContext_InRangeImpl_i32(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_InRangeImpl_i32_i32,
                prng,
                &mut rt::scoped(InitTraversalContext::<InRangeImpl<i32>>::new::<
                    SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_TimeBudgetType::absl_ok_const_2a577(&raw const elem) {
                if vector_i32::size(&raw const val)
                    >= ContainerOfImplBase_1da4::min_size(this as *const ContainerOfImplBase_1da4)
                {
                    StatusOr_vector_i32::absl_ctor_T_442_8166d(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_2, Status);
                    StatusOr_TimeBudgetType::absl_status_97f4b(t_2.p(), &raw mut elem);
                    StatusOr_vector_i32::absl_ctor_Status_ref_374_99855(ret, t_2.live());
                }
                return;
            }
            vector_i32::__Cr_insert_T_T_500a3(
                &raw mut val,
                __wrap_iter::<*const i32>::new_T_56(vector_i32::end(&raw mut val)),
                OperatorBase::<i32>::internal_statusor_op_deref_8e5cd(&raw mut elem as *mut OperatorBase<i32>),
            );
        }
        StatusOr_vector_i32::absl_ctor_T_442_8166d(ret, &raw mut val);
    }

    #[inline]
    pub unsafe fn MutateElement_vector_i32_ref(
        this: *mut Self,
        p1: *mut vector_i32,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter<*mut i32>,
    ) {
        InRangeImpl::<i32>::Mutate_i32_ref(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

pub type SequenceContainerOfImplBase_d233 = SequenceContainerOfImplBase<
    vector_JsType,
    ArbitraryImpl<u8>,
    vector_JsType,
    ContainerDictionary<vector_JsType>,
    optional_DictionaryEntry_vector_u8,
>;

impl SequenceContainerOfImplBase_d233 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_d233_ref_83ae6(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_911b::internal_ctor_ContainerOfImplBase_911b_ref_7d24b(
            this as *mut ContainerOfImplBase_911b,
            p1 as *const ContainerOfImplBase_911b,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_d233_ref_1c039(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_911b::internal_ctor_ContainerOfImplBase_911b_ref_4e070(
            this as *mut ContainerOfImplBase_911b,
            p1 as *mut ContainerOfImplBase_911b,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_016bb(this: *mut Self) {
        ContainerOfImplBase_911b::internal_dtor_df04e(this as *mut ContainerOfImplBase_911b);
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u8(this: *mut Self, inner: *mut ArbitraryImpl<u8>) {
        ContainerOfImplBase_911b::ctor_ArbitraryImpl_u8(
            this as *mut ContainerOfImplBase_911b,
            &mut rt::scoped(ArbitraryImpl::<u8>::new_ArbitraryImpl_u8_ref(inner)).0,
        );
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_3e620(ret: *mut vector_JsType, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>);
            DomainBase_1dfc::domain_implementor_MaybeGetRandomSeed_BitGenRef_33f4c(
                &raw mut seed,
                this as *mut DomainBase_1dfc,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                vector_JsType::__Cr_ctor_T_b7b0f(
                    ret,
                    __Cr_optional_695cf::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_op_deref_6c06b(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_911b::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_911b, prng);
        *ret = vector_JsType::new();
        let _val = rt::guard(ret);
        while vector_JsType::size(ret) < size {
            vector_JsType::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(ret)),
                &mut ArbitraryImpl::<u8>::internal_Init_BitGenRef_4a400(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_4243(
        ret: *mut StatusOr_vector_u8,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_vector_u8::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>,
        ) {
            if ContainerOfImplBase_911b::min_size(this as *const ContainerOfImplBase_911b) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>::domain_implementor_FailWithBudgetExceeded_c94f6(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8>,
                    );
                    StatusOr_vector_u8::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            StatusOr_vector_u8::absl_ctor_T_442_8166d(ret, &mut rt::scoped(vector_JsType::new()).0);
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>);
            DomainBase_1dfc::domain_implementor_MaybeGetRandomSeed_BitGenRef_33f4c(
                &raw mut seed,
                this as *mut DomainBase_1dfc,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                StatusOr_vector_u8::absl_ctor_T_442_8166d(
                    ret,
                    __Cr_optional_695cf::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_op_deref_a3bed(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_911b::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_911b, prng);
        let mut val = vector_JsType::new();
        let _val = rt::guard(&raw mut val);
        while vector_JsType::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr<u8, StatusOrData_u8>);
            DomainBase_ArbitraryImpl_u8_u8::InitWithTraversalCtx_InitTraversalContext_ArbitraryImpl_u8(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_ArbitraryImpl_u8_u8,
                prng,
                &mut rt::scoped(InitTraversalContext::<ArbitraryImpl<u8>>::new::<
                    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr::<u8, StatusOrData_u8>::absl_ok_const_265d6(&raw const elem) {
                if vector_JsType::size(&raw const val)
                    >= ContainerOfImplBase_911b::min_size(this as *const ContainerOfImplBase_911b)
                {
                    StatusOr_vector_u8::absl_ctor_T_442_8166d(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_2, Status);
                    StatusOr::<u8, StatusOrData_u8>::absl_status_526c4(t_2.p(), &raw mut elem);
                    StatusOr_vector_u8::absl_ctor_Status_ref_374_99855(ret, t_2.live());
                }
                return;
            }
            vector_JsType::__Cr_insert_T_T_500a3(
                &raw mut val,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut val)),
                OperatorBase::<u8>::internal_statusor_op_deref_22855(&raw mut elem as *mut OperatorBase<u8>),
            );
        }
        StatusOr_vector_u8::absl_ctor_T_442_8166d(ret, &raw mut val);
    }

    #[inline]
    pub unsafe fn MutateElement_vector_u8_ref(
        this: *mut Self,
        p1: *mut vector_JsType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter<*mut u8>,
    ) {
        ArbitraryImpl::<u8>::Mutate_u8_ref(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

pub type SequenceContainerOfImplBase_03ff = SequenceContainerOfImplBase<
    vector_JsType,
    internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    list_tuple_i8,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_03ff {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_03ff_ref_6ad78(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_d4a7::internal_ctor_ContainerOfImplBase_d4a7_ref_fd23b(
            this as *mut ContainerOfImplBase_d4a7,
            p1 as *const ContainerOfImplBase_d4a7,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_03ff_ref_f0a3a(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_d4a7::internal_ctor_ContainerOfImplBase_d4a7_ref_7ad74(
            this as *mut ContainerOfImplBase_d4a7,
            p1 as *mut ContainerOfImplBase_d4a7,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_ee5c2(this: *mut Self) {
        ContainerOfImplBase_d4a7::internal_dtor_1fd36(this as *mut ContainerOfImplBase_d4a7);
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_0607c(
        this: *mut Self,
        inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    ) {
        {
            rt::temp!(t_1, internal_MapImpl_Lambda_InRangeImpl_i8_69b67);
            internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_be131(
                t_1.p(),
                inner,
            );
            ContainerOfImplBase_d4a7::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_3c6d4(
                this as *mut ContainerOfImplBase_d4a7,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_ee2a1(ret: *mut list_tuple_i8, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>);
            DomainBase_5831::domain_implementor_MaybeGetRandomSeed_BitGenRef_1b45c(
                &raw mut seed,
                this as *mut DomainBase_5831,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                list_tuple_i8::__Cr_ctor_T_f7d39(
                    ret,
                    __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_6c06b(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_d4a7::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_d4a7, prng);
        list_tuple_i8::ctor(ret);
        let _val = rt::guard(ret);
        while list_tuple_i8::size(ret) < size {
            list_tuple_i8::__Cr_insert_T_T_13995(
                ret,
                __list_const_iterator::<__Cr_tuple_39ed7<i8>>::__Cr_new_T_0113b(list_tuple_i8::end(ret)),
                &mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_Init_BitGenRef_402e3(
                    &raw mut (*this).base.inner_,
                    prng,
                ),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_2094(
        ret: *mut StatusOr_list_tuple_i8,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u8_7bbb>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_u8_7bbb>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u8_7bbb>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_tuple_i8::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_u8_7bbb>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u8_7bbb>,
        ) {
            if ContainerOfImplBase_d4a7::min_size(this as *const ContainerOfImplBase_d4a7) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_u8_7bbb>::domain_implementor_FailWithBudgetExceeded_fcdc0(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_u8_7bbb>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_u8_7bbb>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u8_7bbb>,
                    );
                    StatusOr_list_tuple_i8::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_tuple_i8);
                list_tuple_i8::ctor(t_2.p());
                StatusOr_list_tuple_i8::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>);
            DomainBase_5831::domain_implementor_MaybeGetRandomSeed_BitGenRef_1b45c(
                &raw mut seed,
                this as *mut DomainBase_5831,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                StatusOr_list_tuple_i8::absl_ctor_T_442_9ae1f(
                    ret,
                    __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_a3bed(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_d4a7::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_d4a7, prng);
        rt::local!(val, list_tuple_i8);
        list_tuple_i8::ctor(val);
        let _val = rt::guard(val);
        while list_tuple_i8::size(val) < size {
            let mut elem = rt::room!(StatusOr_tuple_i8);
            DomainBase_97b8::domain_implementor_InitWithTraversalCtx_BitGenRef_InitTraversalContext_MapImpl_Lambda_I_44092(&raw mut elem, &raw mut (*this).base.inner_ as *mut DomainBase_97b8, prng, &mut rt::scoped(InitTraversalContext::<internal_MapImpl_Lambda_InRangeImpl_i8_69b67>::new::<SequenceContainerOfImpl_vector_u8_7bbb>(ctx)).0);
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_tuple_i8::absl_ok_const_85209(&raw const elem) {
                if list_tuple_i8::size(val)
                    >= ContainerOfImplBase_d4a7::min_size(this as *const ContainerOfImplBase_d4a7)
                {
                    StatusOr_list_tuple_i8::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_tuple_i8::absl_status_667df(t_3.p(), &raw mut elem);
                    StatusOr_list_tuple_i8::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_tuple_i8::__Cr_insert_T_T_13995(
                val,
                __list_const_iterator::<__Cr_tuple_39ed7<i8>>::__Cr_new_T_0113b(list_tuple_i8::end(val)),
                OperatorBase::<__Cr_tuple_39ed7<i8>>::internal_statusor_op_deref_c126d(
                    &raw mut elem as *mut OperatorBase<__Cr_tuple_39ed7<i8>>,
                ),
            );
        }
        StatusOr_list_tuple_i8::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn internal_GrowOne_list_tuple_i8_ref_BitGenRef_c97c0(
        this: *mut Self,
        val: *mut list_tuple_i8,
        prng: BitGenRef,
    ) {
        list_tuple_i8::__Cr_insert_T_T_13995(
            val,
            __list_const_iterator::<__Cr_tuple_39ed7<i8>>::__Cr_new_T_0113b(
                internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<__Cr_tuple_39ed7<i8>>(
                    val,
                    include_end::kYes,
                    prng,
                ),
            ),
            &mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_Init_BitGenRef_402e3(
                &raw mut (*this).base.inner_,
                prng,
            ),
        );
    }
}

pub type SequenceContainerOfImplBase_83d6 =
    SequenceContainerOfImplBase<vector_JsType, MapImpl_Lambda_06ff, list_ff33, bool, __Cr_optional_15d95<bool>>;

impl SequenceContainerOfImplBase_83d6 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_83d6_ref_d51ff(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_128c::internal_ctor_ContainerOfImplBase_128c_ref_dee66(
            this as *mut ContainerOfImplBase_128c,
            p1 as *const ContainerOfImplBase_128c,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_83d6_ref_eb819(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_128c::internal_ctor_ContainerOfImplBase_128c_ref_6a369(
            this as *mut ContainerOfImplBase_128c,
            p1 as *mut ContainerOfImplBase_128c,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_2be71(this: *mut Self) {
        ContainerOfImplBase_128c::internal_dtor_23a56(this as *mut ContainerOfImplBase_128c);
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_06ff(this: *mut Self, inner: *mut MapImpl_Lambda_06ff) {
        {
            rt::temp!(t_1, MapImpl_Lambda_06ff);
            MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_a0542(t_1.p(), inner);
            ContainerOfImplBase_128c::ctor_MapImpl_Lambda_06ff(this as *mut ContainerOfImplBase_128c, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_a0342(ret: *mut list_ff33, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_ff33, __optional_move_base_8618>);
            DomainBase_70c2::domain_implementor_MaybeGetRandomSeed_BitGenRef_a2547(
                &raw mut seed,
                this as *mut DomainBase_70c2,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_ff33::__Cr_ctor_T_f7d39(
                    ret,
                    __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_128c::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_128c, prng);
        list_ff33::ctor(ret);
        let _val = rt::guard(ret);
        while list_ff33::size(ret) < size {
            list_ff33::__Cr_insert_T_T_13995(
                ret,
                __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_new_T_0113b(
                    list_ff33::end(ret),
                ),
                &mut MapImpl_Lambda_06ff::internal_Init_BitGenRef_ff75d(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_788b(
        ret: *mut StatusOr_abb4,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u8_8317>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_u8_8317>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u8_8317>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_abb4::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_u8_8317>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u8_8317>,
        ) {
            if ContainerOfImplBase_128c::min_size(this as *const ContainerOfImplBase_128c) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_u8_8317>::domain_implementor_FailWithBudgetExceeded_aeab8(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_u8_8317>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_u8_8317>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u8_8317>,
                    );
                    StatusOr_abb4::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_ff33);
                list_ff33::ctor(t_2.p());
                StatusOr_abb4::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_ff33, __optional_move_base_8618>);
            DomainBase_70c2::domain_implementor_MaybeGetRandomSeed_BitGenRef_a2547(
                &raw mut seed,
                this as *mut DomainBase_70c2,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_abb4::absl_ctor_T_442_9ae1f(
                    ret,
                    __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_128c::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_128c, prng);
        rt::local!(val, list_ff33);
        list_ff33::ctor(val);
        let _val = rt::guard(val);
        while list_ff33::size(val) < size {
            let mut elem = rt::room!(StatusOr_feb7);
            DomainBase_8c62::InitWithTraversalCtx_InitTraversalContext_0965(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_8c62,
                prng,
                &mut rt::scoped(InitTraversalContext::<MapImpl_Lambda_06ff>::new::<
                    SequenceContainerOfImpl_vector_u8_8317,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_feb7::absl_ok_const_2a577(&raw const elem) {
                if list_ff33::size(val) >= ContainerOfImplBase_128c::min_size(this as *const ContainerOfImplBase_128c) {
                    StatusOr_abb4::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_feb7::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_abb4::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_ff33::__Cr_insert_T_T_13995(
                val,
                __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_new_T_0113b(
                    list_ff33::end(val),
                ),
                OperatorBase::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
                ),
            );
        }
        StatusOr_abb4::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn internal_GrowOne_list_ff33_ref_BitGenRef_35b6d(
        this: *mut Self,
        val: *mut list_ff33,
        prng: BitGenRef,
    ) {
        list_ff33::__Cr_insert_T_T_13995(
            val,
            __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_new_T_0113b(
                internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<
                    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
                >(val, include_end::kYes, prng),
            ),
            &mut MapImpl_Lambda_06ff::internal_Init_BitGenRef_ff75d(&raw mut (*this).base.inner_, prng),
        );
    }
}

pub type SequenceContainerOfImplBase_311b = SequenceContainerOfImplBase<
    vector_u16,
    ArbitraryImpl<u16>,
    vector_u16,
    ContainerDictionary<vector_u16>,
    optional_DictionaryEntry_vector_u16,
>;

impl SequenceContainerOfImplBase_311b {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_311b_ref_f05f3(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_c3e7::internal_ctor_ContainerOfImplBase_c3e7_ref_4a1c5(
            this as *mut ContainerOfImplBase_c3e7,
            p1 as *const ContainerOfImplBase_c3e7,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_311b_ref_b7fbe(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_c3e7::internal_ctor_ContainerOfImplBase_c3e7_ref_37253(
            this as *mut ContainerOfImplBase_c3e7,
            p1 as *mut ContainerOfImplBase_c3e7,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_8105f(this: *mut Self) {
        ContainerOfImplBase_c3e7::internal_dtor_eeaae(this as *mut ContainerOfImplBase_c3e7);
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u16(this: *mut Self, inner: *mut ArbitraryImpl<u16>) {
        ContainerOfImplBase_c3e7::ctor_ArbitraryImpl_u16(
            this as *mut ContainerOfImplBase_c3e7,
            &mut rt::scoped(ArbitraryImpl::<u16>::new_ArbitraryImpl_u16_ref(inner)).0,
        );
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_5810c(ret: *mut vector_u16, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<vector_u16, __optional_move_base_vector_u16_0>);
            DomainBase_c53e::domain_implementor_MaybeGetRandomSeed_BitGenRef_8c83b(
                &raw mut seed,
                this as *mut DomainBase_c53e,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<vector_u16, __optional_move_base_vector_u16_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                vector_u16::__Cr_ctor_T_b7b0f(
                    ret,
                    __Cr_optional_695cf::<vector_u16, __optional_move_base_vector_u16_0>::__Cr_op_deref_6c06b(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_c3e7::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_c3e7, prng);
        *ret = vector_u16::new();
        let _val = rt::guard(ret);
        while vector_u16::size(ret) < size {
            vector_u16::__Cr_insert_T_T_500a3(
                ret,
                __wrap_iter::<*const u16>::new_T_56(vector_u16::end(ret)),
                &mut ArbitraryImpl::<u16>::internal_Init_BitGenRef_145bd(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_b5e0(
        ret: *mut StatusOr_vector_u16,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_vector_u16::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>,
        ) {
            if ContainerOfImplBase_c3e7::min_size(this as *const ContainerOfImplBase_c3e7) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>::domain_implementor_FailWithBudgetExceeded_aadc5(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16>,
                    );
                    StatusOr_vector_u16::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            StatusOr_vector_u16::absl_ctor_T_442_8166d(ret, &mut rt::scoped(vector_u16::new()).0);
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<vector_u16, __optional_move_base_vector_u16_0>);
            DomainBase_c53e::domain_implementor_MaybeGetRandomSeed_BitGenRef_8c83b(
                &raw mut seed,
                this as *mut DomainBase_c53e,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<vector_u16, __optional_move_base_vector_u16_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                StatusOr_vector_u16::absl_ctor_T_442_8166d(
                    ret,
                    __Cr_optional_695cf::<vector_u16, __optional_move_base_vector_u16_0>::__Cr_op_deref_a3bed(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_c3e7::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_c3e7, prng);
        let mut val = vector_u16::new();
        let _val = rt::guard(&raw mut val);
        while vector_u16::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_u16);
            DomainBase_ArbitraryImpl_u16_u16::InitWithTraversalCtx_InitTraversalContext_ArbitraryImpl_u16(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_ArbitraryImpl_u16_u16,
                prng,
                &mut rt::scoped(InitTraversalContext::<ArbitraryImpl<u16>>::new::<
                    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_u16::absl_ok_const_2a577(&raw const elem) {
                if vector_u16::size(&raw const val)
                    >= ContainerOfImplBase_c3e7::min_size(this as *const ContainerOfImplBase_c3e7)
                {
                    StatusOr_vector_u16::absl_ctor_T_442_8166d(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_2, Status);
                    StatusOr_u16::absl_status_97f4b(t_2.p(), &raw mut elem);
                    StatusOr_vector_u16::absl_ctor_Status_ref_374_99855(ret, t_2.live());
                }
                return;
            }
            vector_u16::__Cr_insert_T_T_500a3(
                &raw mut val,
                __wrap_iter::<*const u16>::new_T_56(vector_u16::end(&raw mut val)),
                OperatorBase::<u16>::internal_statusor_op_deref_8e5cd(&raw mut elem as *mut OperatorBase<u16>),
            );
        }
        StatusOr_vector_u16::absl_ctor_T_442_8166d(ret, &raw mut val);
    }

    #[inline]
    pub unsafe fn MutateElement_vector_u16_ref(
        this: *mut Self,
        p1: *mut vector_u16,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter<*mut u16>,
    ) {
        ArbitraryImpl::<u16>::Mutate_u16_ref(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

pub type SequenceContainerOfImplBase_5552 = SequenceContainerOfImplBase<
    vector_u16,
    internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    list_tuple_i8,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_5552 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_5552_ref_917ef(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_4c38::internal_ctor_ContainerOfImplBase_4c38_ref_5c6fe(
            this as *mut ContainerOfImplBase_4c38,
            p1 as *const ContainerOfImplBase_4c38,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_5552_ref_b8b18(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_4c38::internal_ctor_ContainerOfImplBase_4c38_ref_c54c7(
            this as *mut ContainerOfImplBase_4c38,
            p1 as *mut ContainerOfImplBase_4c38,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_fc154(this: *mut Self) {
        ContainerOfImplBase_4c38::internal_dtor_a7d4f(this as *mut ContainerOfImplBase_4c38);
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_64415(
        this: *mut Self,
        inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    ) {
        {
            rt::temp!(t_1, internal_MapImpl_Lambda_InRangeImpl_i8_ff510);
            internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_b0f9d(
                t_1.p(),
                inner,
            );
            ContainerOfImplBase_4c38::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_84cca(
                this as *mut ContainerOfImplBase_4c38,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_9a05e(ret: *mut list_tuple_i8, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>);
            DomainBase_b453::domain_implementor_MaybeGetRandomSeed_BitGenRef_322a2(
                &raw mut seed,
                this as *mut DomainBase_b453,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                list_tuple_i8::__Cr_ctor_T_f7d39(
                    ret,
                    __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_6c06b(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_4c38::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_4c38, prng);
        list_tuple_i8::ctor(ret);
        let _val = rt::guard(ret);
        while list_tuple_i8::size(ret) < size {
            list_tuple_i8::__Cr_insert_T_T_13995(
                ret,
                __list_const_iterator::<__Cr_tuple_39ed7<i8>>::__Cr_new_T_0113b(list_tuple_i8::end(ret)),
                &mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_Init_BitGenRef_7ef36(
                    &raw mut (*this).base.inner_,
                    prng,
                ),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_5df7(
        ret: *mut StatusOr_list_tuple_i8,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u16_fd77>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_u16_fd77>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u16_fd77>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_tuple_i8::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_u16_fd77>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u16_fd77>,
        ) {
            if ContainerOfImplBase_4c38::min_size(this as *const ContainerOfImplBase_4c38) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_u16_fd77>::domain_implementor_FailWithBudgetExceeded_227f3(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_u16_fd77>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_u16_fd77>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u16_fd77>,
                    );
                    StatusOr_list_tuple_i8::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_tuple_i8);
                list_tuple_i8::ctor(t_2.p());
                StatusOr_list_tuple_i8::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>);
            DomainBase_b453::domain_implementor_MaybeGetRandomSeed_BitGenRef_322a2(
                &raw mut seed,
                this as *mut DomainBase_b453,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                StatusOr_list_tuple_i8::absl_ctor_T_442_9ae1f(
                    ret,
                    __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_a3bed(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_4c38::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_4c38, prng);
        rt::local!(val, list_tuple_i8);
        list_tuple_i8::ctor(val);
        let _val = rt::guard(val);
        while list_tuple_i8::size(val) < size {
            let mut elem = rt::room!(StatusOr_tuple_i8);
            DomainBase_2aef::domain_implementor_InitWithTraversalCtx_BitGenRef_InitTraversalContext_MapImpl_Lambda_I_188c0(&raw mut elem, &raw mut (*this).base.inner_ as *mut DomainBase_2aef, prng, &mut rt::scoped(InitTraversalContext::<internal_MapImpl_Lambda_InRangeImpl_i8_ff510>::new::<SequenceContainerOfImpl_vector_u16_fd77>(ctx)).0);
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_tuple_i8::absl_ok_const_85209(&raw const elem) {
                if list_tuple_i8::size(val)
                    >= ContainerOfImplBase_4c38::min_size(this as *const ContainerOfImplBase_4c38)
                {
                    StatusOr_list_tuple_i8::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_tuple_i8::absl_status_667df(t_3.p(), &raw mut elem);
                    StatusOr_list_tuple_i8::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_tuple_i8::__Cr_insert_T_T_13995(
                val,
                __list_const_iterator::<__Cr_tuple_39ed7<i8>>::__Cr_new_T_0113b(list_tuple_i8::end(val)),
                OperatorBase::<__Cr_tuple_39ed7<i8>>::internal_statusor_op_deref_c126d(
                    &raw mut elem as *mut OperatorBase<__Cr_tuple_39ed7<i8>>,
                ),
            );
        }
        StatusOr_list_tuple_i8::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn internal_GrowOne_list_tuple_i8_ref_BitGenRef_2223b(
        this: *mut Self,
        val: *mut list_tuple_i8,
        prng: BitGenRef,
    ) {
        list_tuple_i8::__Cr_insert_T_T_13995(
            val,
            __list_const_iterator::<__Cr_tuple_39ed7<i8>>::__Cr_new_T_0113b(
                internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<__Cr_tuple_39ed7<i8>>(
                    val,
                    include_end::kYes,
                    prng,
                ),
            ),
            &mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_Init_BitGenRef_7ef36(
                &raw mut (*this).base.inner_,
                prng,
            ),
        );
    }
}

pub type SequenceContainerOfImplBase_4f32 =
    SequenceContainerOfImplBase<vector_u16, MapImpl_Lambda_3ac6, list_ff33, bool, __Cr_optional_15d95<bool>>;

impl SequenceContainerOfImplBase_4f32 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4f32_ref_a323a(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_0466::internal_ctor_ContainerOfImplBase_0466_ref_eb6e9(
            this as *mut ContainerOfImplBase_0466,
            p1 as *const ContainerOfImplBase_0466,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4f32_ref_d4053(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_0466::internal_ctor_ContainerOfImplBase_0466_ref_0fa5b(
            this as *mut ContainerOfImplBase_0466,
            p1 as *mut ContainerOfImplBase_0466,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_2a792(this: *mut Self) {
        ContainerOfImplBase_0466::internal_dtor_d86be(this as *mut ContainerOfImplBase_0466);
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_3ac6(this: *mut Self, inner: *mut MapImpl_Lambda_3ac6) {
        {
            rt::temp!(t_1, MapImpl_Lambda_3ac6);
            MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_2a47f(t_1.p(), inner);
            ContainerOfImplBase_0466::ctor_MapImpl_Lambda_3ac6(this as *mut ContainerOfImplBase_0466, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_a8bfe(ret: *mut list_ff33, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_ff33, __optional_move_base_8618>);
            DomainBase_861d::domain_implementor_MaybeGetRandomSeed_BitGenRef_5fa5d(
                &raw mut seed,
                this as *mut DomainBase_861d,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_ff33::__Cr_ctor_T_f7d39(
                    ret,
                    __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_0466::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_0466, prng);
        list_ff33::ctor(ret);
        let _val = rt::guard(ret);
        while list_ff33::size(ret) < size {
            list_ff33::__Cr_insert_T_T_13995(
                ret,
                __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_new_T_0113b(
                    list_ff33::end(ret),
                ),
                &mut MapImpl_Lambda_3ac6::internal_Init_BitGenRef_6c538(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_bb23(
        ret: *mut StatusOr_abb4,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_u16_fa3a>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_u16_fa3a>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u16_fa3a>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_abb4::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_u16_fa3a>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u16_fa3a>,
        ) {
            if ContainerOfImplBase_0466::min_size(this as *const ContainerOfImplBase_0466) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_u16_fa3a>::domain_implementor_FailWithBudgetExceeded_dde4e(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_u16_fa3a>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_u16_fa3a>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_u16_fa3a>,
                    );
                    StatusOr_abb4::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_ff33);
                list_ff33::ctor(t_2.p());
                StatusOr_abb4::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_ff33, __optional_move_base_8618>);
            DomainBase_861d::domain_implementor_MaybeGetRandomSeed_BitGenRef_5fa5d(
                &raw mut seed,
                this as *mut DomainBase_861d,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_abb4::absl_ctor_T_442_9ae1f(
                    ret,
                    __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_0466::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_0466, prng);
        rt::local!(val, list_ff33);
        list_ff33::ctor(val);
        let _val = rt::guard(val);
        while list_ff33::size(val) < size {
            let mut elem = rt::room!(StatusOr_feb7);
            DomainBase_7676::InitWithTraversalCtx_InitTraversalContext_687d(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_7676,
                prng,
                &mut rt::scoped(InitTraversalContext::<MapImpl_Lambda_3ac6>::new::<
                    SequenceContainerOfImpl_vector_u16_fa3a,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_feb7::absl_ok_const_2a577(&raw const elem) {
                if list_ff33::size(val) >= ContainerOfImplBase_0466::min_size(this as *const ContainerOfImplBase_0466) {
                    StatusOr_abb4::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_feb7::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_abb4::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_ff33::__Cr_insert_T_T_13995(
                val,
                __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_new_T_0113b(
                    list_ff33::end(val),
                ),
                OperatorBase::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
                ),
            );
        }
        StatusOr_abb4::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn internal_GrowOne_list_ff33_ref_BitGenRef_c799e(
        this: *mut Self,
        val: *mut list_ff33,
        prng: BitGenRef,
    ) {
        list_ff33::__Cr_insert_T_T_13995(
            val,
            __list_const_iterator::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_new_T_0113b(
                internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<
                    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
                >(val, include_end::kYes, prng),
            ),
            &mut MapImpl_Lambda_3ac6::internal_Init_BitGenRef_6c538(&raw mut (*this).base.inner_, prng),
        );
    }
}

pub type SequenceContainerOfImplBase_9174 = SequenceContainerOfImplBase<
    vector_DriverActionSpec,
    AggregateOfImpl_DriverActionSpec_3f17,
    list_tuple_ElementOfImplCorpusType_u8,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_9174 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_9174_ref_eb054(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_2a4c::internal_ctor_ContainerOfImplBase_2a4c_ref_59463(
            this as *mut ContainerOfImplBase_2a4c,
            p1 as *const ContainerOfImplBase_2a4c,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_9174_ref_0c331(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_2a4c::internal_ctor_ContainerOfImplBase_2a4c_ref_f2ed7(
            this as *mut ContainerOfImplBase_2a4c,
            p1 as *mut ContainerOfImplBase_2a4c,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_c6c4e(this: *mut Self) {
        ContainerOfImplBase_2a4c::internal_dtor_f20b1(this as *mut ContainerOfImplBase_2a4c);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_DriverActionSpec_3f17(
        this: *mut Self,
        inner: *mut AggregateOfImpl_DriverActionSpec_3f17,
    ) {
        {
            rt::temp!(t_1, AggregateOfImpl_DriverActionSpec_3f17);
            AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_eb7d8(
                t_1.p(),
                inner,
            );
            ContainerOfImplBase_2a4c::ctor_AggregateOfImpl_DriverActionSpec_3f17(
                this as *mut ContainerOfImplBase_2a4c,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_7c55a(
        ret: *mut list_tuple_ElementOfImplCorpusType_u8,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        {
            let mut seed =
                rt::room!(__Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>);
            DomainBase_0ed8::domain_implementor_MaybeGetRandomSeed_BitGenRef_4dea2(
                &raw mut seed,
                this as *mut DomainBase_0ed8,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_tuple_ElementOfImplCorpusType_u8::__Cr_ctor_T_f7d39(ret, __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_op_deref_6c06b(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_2a4c::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_2a4c, prng);
        list_tuple_ElementOfImplCorpusType_u8::ctor(ret);
        let _val = rt::guard(ret);
        while list_tuple_ElementOfImplCorpusType_u8::size(ret) < size {
            list_tuple_ElementOfImplCorpusType_u8::__Cr_insert_T_T_13995(
                ret,
                __list_const_iterator::<tuple_ElementOfImplCorpusType_u8>::__Cr_new_T_0113b(
                    list_tuple_ElementOfImplCorpusType_u8::end(ret),
                ),
                &mut AggregateOfImpl_DriverActionSpec_3f17::internal_Init_BitGenRef_0d1c0(
                    &raw mut (*this).base.inner_,
                    prng,
                ),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_67f1(
        ret: *mut StatusOr_4c5d,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_cccd>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_cccd>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_cccd>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_4c5d::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_cccd>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_cccd>,
        ) {
            if ContainerOfImplBase_2a4c::min_size(this as *const ContainerOfImplBase_2a4c) > 0 {
                TraversalContext::<SequenceContainerOfImpl_cccd>::domain_implementor_FailWithBudgetExceeded_dce73(
                    ctx as *mut TraversalContext<SequenceContainerOfImpl_cccd>,
                );
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_cccd>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_cccd>,
                    );
                    StatusOr_4c5d::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_tuple_ElementOfImplCorpusType_u8);
                list_tuple_ElementOfImplCorpusType_u8::ctor(t_2.p());
                StatusOr_4c5d::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed =
                rt::room!(__Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>);
            DomainBase_0ed8::domain_implementor_MaybeGetRandomSeed_BitGenRef_4dea2(
                &raw mut seed,
                this as *mut DomainBase_0ed8,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_4c5d::absl_ctor_T_442_9ae1f(ret, __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_op_deref_a3bed(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_2a4c::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_2a4c, prng);
        rt::local!(val, list_tuple_ElementOfImplCorpusType_u8);
        list_tuple_ElementOfImplCorpusType_u8::ctor(val);
        let _val = rt::guard(val);
        while list_tuple_ElementOfImplCorpusType_u8::size(val) < size {
            let mut elem = rt::room!(StatusOr_tuple_ElementOfImplCorpusType_u8);
            AggregateOfImpl_DriverActionSpec_3f17::InitWithTraversalCtx_InitTraversalContext_9755(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext::<AggregateOfImpl_DriverActionSpec_3f17>::new::<
                    SequenceContainerOfImpl_cccd,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_tuple_ElementOfImplCorpusType_u8::absl_ok_const_2a577(&raw const elem) {
                if list_tuple_ElementOfImplCorpusType_u8::size(val)
                    >= ContainerOfImplBase_2a4c::min_size(this as *const ContainerOfImplBase_2a4c)
                {
                    StatusOr_4c5d::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_tuple_ElementOfImplCorpusType_u8::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_4c5d::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_tuple_ElementOfImplCorpusType_u8::__Cr_insert_T_T_13995(
                val,
                __list_const_iterator::<tuple_ElementOfImplCorpusType_u8>::__Cr_new_T_0113b(
                    list_tuple_ElementOfImplCorpusType_u8::end(val),
                ),
                OperatorBase::<tuple_ElementOfImplCorpusType_u8>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<tuple_ElementOfImplCorpusType_u8>,
                ),
            );
        }
        StatusOr_4c5d::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn GrowOne_list_tuple_ElementOfImplCorpusType_u8_ref(
        this: *mut Self,
        val: *mut list_tuple_ElementOfImplCorpusType_u8,
        prng: BitGenRef,
    ) {
        list_tuple_ElementOfImplCorpusType_u8::__Cr_insert_T_T_13995(
            val,
            __list_const_iterator::<tuple_ElementOfImplCorpusType_u8>::__Cr_new_T_0113b(
                internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_ElementOfImplCorpusType_u8>(
                    val,
                    include_end::kYes,
                    prng,
                ),
            ),
            &mut AggregateOfImpl_DriverActionSpec_3f17::internal_Init_BitGenRef_0d1c0(
                &raw mut (*this).base.inner_,
                prng,
            ),
        );
    }

    #[inline]
    pub unsafe fn MutateElement_list_tuple_ElementOfImplCorpusType_u8_ref(
        this: *mut Self,
        p1: *mut list_tuple_ElementOfImplCorpusType_u8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<tuple_ElementOfImplCorpusType_u8>,
    ) {
        AggregateOfImpl_DriverActionSpec_3f17::Mutate_tuple_ElementOfImplCorpusType_u8_ref(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_4045 = SequenceContainerOfImplBase<
    vector_EdgeSpec,
    AggregateOfImpl_EdgeSpec_1_4dbe,
    list_tuple_u8_ElementOfImplCorpusType,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_4045 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4045_ref_5f373(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_89a0::internal_ctor_ContainerOfImplBase_89a0_ref_7f071(
            this as *mut ContainerOfImplBase_89a0,
            p1 as *const ContainerOfImplBase_89a0,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4045_ref_5a476(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_89a0::internal_ctor_ContainerOfImplBase_89a0_ref_7145e(
            this as *mut ContainerOfImplBase_89a0,
            p1 as *mut ContainerOfImplBase_89a0,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_351cd(this: *mut Self) {
        ContainerOfImplBase_89a0::internal_dtor_6d3cd(this as *mut ContainerOfImplBase_89a0);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_EdgeSpec_1_4dbe(this: *mut Self, inner: *mut AggregateOfImpl_EdgeSpec_1_4dbe) {
        {
            rt::temp!(t_1, AggregateOfImpl_EdgeSpec_1_4dbe);
            AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_415f0(t_1.p(), inner);
            ContainerOfImplBase_89a0::ctor_AggregateOfImpl_EdgeSpec_1_4dbe(
                this as *mut ContainerOfImplBase_89a0,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_983bf(
        ret: *mut list_tuple_u8_ElementOfImplCorpusType,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        {
            let mut seed =
                rt::room!(__Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>);
            DomainBase_5ae9::domain_implementor_MaybeGetRandomSeed_BitGenRef_57e42(
                &raw mut seed,
                this as *mut DomainBase_5ae9,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_tuple_u8_ElementOfImplCorpusType::__Cr_ctor_T_f7d39(ret, __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_op_deref_6c06b(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_89a0::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_89a0, prng);
        list_tuple_u8_ElementOfImplCorpusType::ctor(ret);
        let _val = rt::guard(ret);
        while list_tuple_u8_ElementOfImplCorpusType::size(ret) < size {
            list_tuple_u8_ElementOfImplCorpusType::__Cr_insert_T_T_13995(
                ret,
                __list_const_iterator_d148::__Cr_new_T_0113b(list_tuple_u8_ElementOfImplCorpusType::end(ret)),
                &mut AggregateOfImpl_EdgeSpec_1_4dbe::internal_Init_BitGenRef_3af3e(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_d64b(
        ret: *mut StatusOr_bec1,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_EdgeSpec_0b25>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_bec1::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_EdgeSpec_0b25>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25>,
        ) {
            if ContainerOfImplBase_89a0::min_size(this as *const ContainerOfImplBase_89a0) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_EdgeSpec_0b25>::domain_implementor_FailWithBudgetExceeded_e020e(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_EdgeSpec_0b25>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_EdgeSpec_0b25>,
                    );
                    StatusOr_bec1::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_tuple_u8_ElementOfImplCorpusType);
                list_tuple_u8_ElementOfImplCorpusType::ctor(t_2.p());
                StatusOr_bec1::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed =
                rt::room!(__Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>);
            DomainBase_5ae9::domain_implementor_MaybeGetRandomSeed_BitGenRef_57e42(
                &raw mut seed,
                this as *mut DomainBase_5ae9,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_bec1::absl_ctor_T_442_9ae1f(ret, __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_op_deref_a3bed(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_89a0::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_89a0, prng);
        rt::local!(val, list_tuple_u8_ElementOfImplCorpusType);
        list_tuple_u8_ElementOfImplCorpusType::ctor(val);
        let _val = rt::guard(val);
        while list_tuple_u8_ElementOfImplCorpusType::size(val) < size {
            let mut elem = rt::room!(StatusOr_tuple_u8_ElementOfImplCorpusType);
            AggregateOfImpl_EdgeSpec_1_4dbe::InitWithTraversalCtx_InitTraversalContext_e67d(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext::<AggregateOfImpl_EdgeSpec_1_4dbe>::new::<
                    SequenceContainerOfImpl_vector_EdgeSpec_0b25,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_tuple_u8_ElementOfImplCorpusType::absl_ok_const_2a577(&raw const elem) {
                if list_tuple_u8_ElementOfImplCorpusType::size(val)
                    >= ContainerOfImplBase_89a0::min_size(this as *const ContainerOfImplBase_89a0)
                {
                    StatusOr_bec1::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_tuple_u8_ElementOfImplCorpusType::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_bec1::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_tuple_u8_ElementOfImplCorpusType::__Cr_insert_T_T_13995(
                val,
                __list_const_iterator_d148::__Cr_new_T_0113b(list_tuple_u8_ElementOfImplCorpusType::end(val)),
                OperatorBase_tuple_u8_ElementOfImplCorpusType::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase_tuple_u8_ElementOfImplCorpusType,
                ),
            );
        }
        StatusOr_bec1::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn GrowOne_list_tuple_u8_ElementOfImplCorpusType_ref(
        this: *mut Self,
        val: *mut list_tuple_u8_ElementOfImplCorpusType,
        prng: BitGenRef,
    ) {
        list_tuple_u8_ElementOfImplCorpusType::__Cr_insert_T_T_13995(
            val,
            __list_const_iterator_d148::__Cr_new_T_0113b(internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<
                __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
            >(val, include_end::kYes, prng)),
            &mut AggregateOfImpl_EdgeSpec_1_4dbe::internal_Init_BitGenRef_3af3e(&raw mut (*this).base.inner_, prng),
        );
    }

    #[inline]
    pub unsafe fn MutateElement_list_tuple_u8_ElementOfImplCorpusType_ref(
        this: *mut Self,
        p1: *mut list_tuple_u8_ElementOfImplCorpusType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_c9d6,
    ) {
        AggregateOfImpl_EdgeSpec_1_4dbe::Mutate_tuple_u8_ElementOfImplCorpusType_ref(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_8cc0 = SequenceContainerOfImplBase<
    vector_SourceModuleSpec,
    AggregateOfImpl_SourceModuleSpec_d111,
    list_6dd3,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_8cc0 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_8cc0_ref_1c652(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_db18::internal_ctor_ContainerOfImplBase_db18_ref_170a6(
            this as *mut ContainerOfImplBase_db18,
            p1 as *const ContainerOfImplBase_db18,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_8cc0_ref_6ba17(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_db18::internal_ctor_ContainerOfImplBase_db18_ref_3900e(
            this as *mut ContainerOfImplBase_db18,
            p1 as *mut ContainerOfImplBase_db18,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_1aeb6(this: *mut Self) {
        ContainerOfImplBase_db18::internal_dtor_af5d4(this as *mut ContainerOfImplBase_db18);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_SourceModuleSpec_d111(
        this: *mut Self,
        inner: *mut AggregateOfImpl_SourceModuleSpec_d111,
    ) {
        {
            rt::temp!(t_1, AggregateOfImpl_SourceModuleSpec_d111);
            AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_d2495(
                t_1.p(),
                inner,
            );
            ContainerOfImplBase_db18::ctor_AggregateOfImpl_SourceModuleSpec_d111(
                this as *mut ContainerOfImplBase_db18,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_423c5(ret: *mut list_6dd3, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_6dd3, __optional_move_base_193f>);
            DomainBase_793b::domain_implementor_MaybeGetRandomSeed_BitGenRef_9fc37(
                &raw mut seed,
                this as *mut DomainBase_793b,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_6dd3::ctor_list_6dd3_ref(
                    ret,
                    __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_db18::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_db18, prng);
        list_6dd3::ctor(ret);
        let _val = rt::guard(ret);
        while list_6dd3::size(ret) < size {
            {
                rt::temp!(t_1, tuple_5bd2);
                list_6dd3::insert___list_const_iterator_1e47(
                    ret,
                    __list_const_iterator::<tuple_5bd2>::__Cr_new_T_0113b(list_6dd3::end(ret)),
                    {
                        AggregateOfImpl_SourceModuleSpec_d111::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                        t_1.live()
                    },
                );
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_3c3e(
        ret: *mut StatusOr_3c9e,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_4edc>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_4edc>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_4edc>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_3c9e::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_4edc>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_4edc>,
        ) {
            if ContainerOfImplBase_db18::min_size(this as *const ContainerOfImplBase_db18) > 0 {
                TraversalContext::<SequenceContainerOfImpl_4edc>::domain_implementor_FailWithBudgetExceeded_30e87(
                    ctx as *mut TraversalContext<SequenceContainerOfImpl_4edc>,
                );
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_4edc>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_4edc>,
                    );
                    StatusOr_3c9e::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_6dd3);
                list_6dd3::ctor(t_2.p());
                StatusOr_3c9e::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_6dd3, __optional_move_base_193f>);
            DomainBase_793b::domain_implementor_MaybeGetRandomSeed_BitGenRef_9fc37(
                &raw mut seed,
                this as *mut DomainBase_793b,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_3c9e::absl_ctor_T_442_9ae1f(
                    ret,
                    __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_db18::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_db18, prng);
        rt::local!(val, list_6dd3);
        list_6dd3::ctor(val);
        let _val = rt::guard(val);
        while list_6dd3::size(val) < size {
            let mut elem = rt::room!(StatusOr_bae4);
            AggregateOfImpl_SourceModuleSpec_d111::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext::<AggregateOfImpl_SourceModuleSpec_d111>::new::<
                    SequenceContainerOfImpl_4edc,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_bae4::absl_ok_const_2a577(&raw const elem) {
                if list_6dd3::size(val) >= ContainerOfImplBase_db18::min_size(this as *const ContainerOfImplBase_db18) {
                    StatusOr_3c9e::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_bae4::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_3c9e::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_6dd3::insert___list_const_iterator_1e47(
                val,
                __list_const_iterator::<tuple_5bd2>::__Cr_new_T_0113b(list_6dd3::end(val)),
                OperatorBase::<tuple_5bd2>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<tuple_5bd2>,
                ),
            );
        }
        StatusOr_3c9e::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn GrowOne_list_6dd3_ref(this: *mut Self, val: *mut list_6dd3, prng: BitGenRef) {
        {
            rt::temp!(t_1, tuple_5bd2);
            list_6dd3::insert___list_const_iterator_1e47(
                val,
                __list_const_iterator::<tuple_5bd2>::__Cr_new_T_0113b(
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_5bd2>(val, include_end::kYes, prng),
                ),
                {
                    AggregateOfImpl_SourceModuleSpec_d111::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn MutateElement_list_6dd3_ref(
        this: *mut Self,
        p1: *mut list_6dd3,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<tuple_5bd2>,
    ) {
        AggregateOfImpl_SourceModuleSpec_d111::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_3e66 = SequenceContainerOfImplBase<
    vector_StmtSpec,
    AggregateOfImpl_StmtSpec_1_041e,
    list_db77,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_3e66 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_3e66_ref_440c3(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_72c1::internal_ctor_ContainerOfImplBase_72c1_ref_09cf6(
            this as *mut ContainerOfImplBase_72c1,
            p1 as *const ContainerOfImplBase_72c1,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_3e66_ref_0a01d(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_72c1::internal_ctor_ContainerOfImplBase_72c1_ref_63cd2(
            this as *mut ContainerOfImplBase_72c1,
            p1 as *mut ContainerOfImplBase_72c1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_b410c(this: *mut Self) {
        ContainerOfImplBase_72c1::internal_dtor_176dd(this as *mut ContainerOfImplBase_72c1);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_StmtSpec_1_041e(this: *mut Self, inner: *mut AggregateOfImpl_StmtSpec_1_041e) {
        {
            rt::temp!(t_1, AggregateOfImpl_StmtSpec_1_041e);
            AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_de6ab(t_1.p(), inner);
            ContainerOfImplBase_72c1::ctor_AggregateOfImpl_StmtSpec_1_041e(
                this as *mut ContainerOfImplBase_72c1,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_5290f(ret: *mut list_db77, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_db77, __optional_move_base_a606>);
            DomainBase_e9ab::domain_implementor_MaybeGetRandomSeed_BitGenRef_10fb9(
                &raw mut seed,
                this as *mut DomainBase_e9ab,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_db77::__Cr_ctor_T_c76db(
                    ret,
                    __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_72c1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_72c1, prng);
        list_db77::ctor(ret);
        let _val = rt::guard(ret);
        while list_db77::size(ret) < size {
            list_db77::__Cr_insert_T_T_ade91(
                ret,
                __list_const_iterator::<tuple_59c5>::__Cr_new_T_0113b(list_db77::end(ret)),
                &mut AggregateOfImpl_StmtSpec_1_041e::internal_Init_BitGenRef_a1466(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_dd4c(
        ret: *mut StatusOr_47b1,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_StmtSpec_3667>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_47b1::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_StmtSpec_3667>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667>,
        ) {
            if ContainerOfImplBase_72c1::min_size(this as *const ContainerOfImplBase_72c1) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_StmtSpec_3667>::domain_implementor_FailWithBudgetExceeded_62cfa(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_StmtSpec_3667>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_StmtSpec_3667>,
                    );
                    StatusOr_47b1::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_db77);
                list_db77::ctor(t_2.p());
                StatusOr_47b1::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_db77, __optional_move_base_a606>);
            DomainBase_e9ab::domain_implementor_MaybeGetRandomSeed_BitGenRef_10fb9(
                &raw mut seed,
                this as *mut DomainBase_e9ab,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_47b1::absl_ctor_T_442_9ae1f(
                    ret,
                    __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_72c1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_72c1, prng);
        rt::local!(val, list_db77);
        list_db77::ctor(val);
        let _val = rt::guard(val);
        while list_db77::size(val) < size {
            let mut elem = rt::room!(StatusOr_cd92);
            AggregateOfImpl_StmtSpec_1_041e::InitWithTraversalCtx_InitTraversalContext_4274(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext::<AggregateOfImpl_StmtSpec_1_041e>::new::<
                    SequenceContainerOfImpl_vector_StmtSpec_3667,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_cd92::absl_ok_const_2a577(&raw const elem) {
                if list_db77::size(val) >= ContainerOfImplBase_72c1::min_size(this as *const ContainerOfImplBase_72c1) {
                    StatusOr_47b1::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_cd92::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_47b1::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_db77::__Cr_insert_T_T_ade91(
                val,
                __list_const_iterator::<tuple_59c5>::__Cr_new_T_0113b(list_db77::end(val)),
                OperatorBase::<tuple_59c5>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<tuple_59c5>,
                ),
            );
        }
        StatusOr_47b1::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn GrowOne_list_db77_ref(this: *mut Self, val: *mut list_db77, prng: BitGenRef) {
        list_db77::__Cr_insert_T_T_ade91(
            val,
            __list_const_iterator::<tuple_59c5>::__Cr_new_T_0113b(
                internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_59c5>(val, include_end::kYes, prng),
            ),
            &mut AggregateOfImpl_StmtSpec_1_041e::internal_Init_BitGenRef_a1466(&raw mut (*this).base.inner_, prng),
        );
    }

    #[inline]
    pub unsafe fn MutateElement_list_db77_ref(
        this: *mut Self,
        p1: *mut list_db77,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<tuple_59c5>,
    ) {
        AggregateOfImpl_StmtSpec_1_041e::Mutate_tuple_59c5_ref(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_af01 = SequenceContainerOfImplBase<
    vector_JsType,
    ElementOfImpl_SyntheticModuleKind,
    list_ElementOfImplCorpusType,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_af01 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_af01_ref_3eba1(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_eb73::internal_ctor_ContainerOfImplBase_eb73_ref_a8348(
            this as *mut ContainerOfImplBase_eb73,
            p1 as *const ContainerOfImplBase_eb73,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_af01_ref_c37e2(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_eb73::internal_ctor_ContainerOfImplBase_eb73_ref_c6537(
            this as *mut ContainerOfImplBase_eb73,
            p1 as *mut ContainerOfImplBase_eb73,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_bcf3e(this: *mut Self) {
        ContainerOfImplBase_eb73::internal_dtor_a32b7(this as *mut ContainerOfImplBase_eb73);
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_SyntheticModuleKind(
        this: *mut Self,
        inner: *mut ElementOfImpl_SyntheticModuleKind,
    ) {
        ContainerOfImplBase_eb73::ctor_ElementOfImpl_SyntheticModuleKind(
            this as *mut ContainerOfImplBase_eb73,
            &mut rt::scoped(ElementOfImpl_SyntheticModuleKind::new(inner)).0,
        );
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_80c02(
        ret: *mut list_ElementOfImplCorpusType,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>);
            DomainBase_e71a::domain_implementor_MaybeGetRandomSeed_BitGenRef_7460f(
                &raw mut seed,
                this as *mut DomainBase_e71a,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_ref(ret, __Cr_optional_695cf::<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>::__Cr_op_deref_6c06b(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_eb73::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_eb73, prng);
        list_ElementOfImplCorpusType::ctor(ret);
        let _val = rt::guard(ret);
        while list_ElementOfImplCorpusType::size(ret) < size {
            list_ElementOfImplCorpusType::insert___list_const_iterator_ElementOfImplCorpusType_void_ptr(
                ret,
                __list_const_iterator::<ElementOfImplCorpusType>::__Cr_new_T_0113b(list_ElementOfImplCorpusType::end(
                    ret,
                )),
                &mut ElementOfImpl_SyntheticModuleKind::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_d169(
        ret: *mut StatusOr_list_ElementOfImplCorpusType,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_0fef>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_0fef>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_0fef>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_ElementOfImplCorpusType::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_0fef>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_0fef>,
        ) {
            if ContainerOfImplBase_eb73::min_size(this as *const ContainerOfImplBase_eb73) > 0 {
                TraversalContext::<SequenceContainerOfImpl_0fef>::domain_implementor_FailWithBudgetExceeded_bfef8(
                    ctx as *mut TraversalContext<SequenceContainerOfImpl_0fef>,
                );
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_0fef>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_0fef>,
                    );
                    StatusOr_list_ElementOfImplCorpusType::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_ElementOfImplCorpusType);
                list_ElementOfImplCorpusType::ctor(t_2.p());
                StatusOr_list_ElementOfImplCorpusType::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>);
            DomainBase_e71a::domain_implementor_MaybeGetRandomSeed_BitGenRef_7460f(
                &raw mut seed,
                this as *mut DomainBase_e71a,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_list_ElementOfImplCorpusType::absl_ctor_T_442_9ae1f(ret, __Cr_optional_695cf::<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>::__Cr_op_deref_a3bed(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_eb73::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_eb73, prng);
        rt::local!(val, list_ElementOfImplCorpusType);
        list_ElementOfImplCorpusType::ctor(val);
        let _val = rt::guard(val);
        while list_ElementOfImplCorpusType::size(val) < size {
            let mut elem = rt::room!(StatusOr_ElementOfImplCorpusType);
            DomainBase_9756::InitWithTraversalCtx_InitTraversalContext_5a64(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_9756,
                prng,
                &mut rt::scoped(InitTraversalContext_5a64::new_2951(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_ElementOfImplCorpusType::absl_ok_const_2a577(&raw const elem) {
                if list_ElementOfImplCorpusType::size(val)
                    >= ContainerOfImplBase_eb73::min_size(this as *const ContainerOfImplBase_eb73)
                {
                    StatusOr_list_ElementOfImplCorpusType::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_ElementOfImplCorpusType::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_list_ElementOfImplCorpusType::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_ElementOfImplCorpusType::insert___list_const_iterator_ElementOfImplCorpusType_void_ptr(
                val,
                __list_const_iterator::<ElementOfImplCorpusType>::__Cr_new_T_0113b(list_ElementOfImplCorpusType::end(
                    val,
                )),
                OperatorBase::<usize>::internal_statusor_op_deref_8e5cd(&raw mut elem as *mut OperatorBase<usize>),
            );
        }
        StatusOr_list_ElementOfImplCorpusType::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn GrowOne_list_ElementOfImplCorpusType_ref(
        this: *mut Self,
        val: *mut list_ElementOfImplCorpusType,
        prng: BitGenRef,
    ) {
        list_ElementOfImplCorpusType::insert___list_const_iterator_ElementOfImplCorpusType_void_ptr(
            val,
            __list_const_iterator::<ElementOfImplCorpusType>::__Cr_new_T_0113b(
                internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<ElementOfImplCorpusType>(
                    val,
                    include_end::kYes,
                    prng,
                ),
            ),
            &mut ElementOfImpl_SyntheticModuleKind::Init(&raw mut (*this).base.inner_, prng),
        );
    }

    #[inline]
    pub unsafe fn MutateElement_list_ElementOfImplCorpusType_ref(
        this: *mut Self,
        p1: *mut list_ElementOfImplCorpusType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<ElementOfImplCorpusType>,
    ) {
        ElementOfImpl_SyntheticModuleKind::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_9b5e = SequenceContainerOfImplBase<
    vector_FuzzBinopOp,
    Domain<FuzzBinopOp>,
    list_CopyableAny,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_9b5e {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_9b5e_ref_5afbe(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_d0f4::internal_ctor_ContainerOfImplBase_d0f4_ref_d834a(
            this as *mut ContainerOfImplBase_d0f4,
            p1 as *const ContainerOfImplBase_d0f4,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_9b5e_ref_fdfeb(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_d0f4::internal_ctor_ContainerOfImplBase_d0f4_ref_888a4(
            this as *mut ContainerOfImplBase_d0f4,
            p1 as *mut ContainerOfImplBase_d0f4,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_30611(this: *mut Self) {
        ContainerOfImplBase_d0f4::internal_dtor_29c8e(this as *mut ContainerOfImplBase_d0f4);
    }

    #[inline]
    pub unsafe fn ctor_Domain_FuzzBinopOp(this: *mut Self, inner: *mut Domain<FuzzBinopOp>) {
        {
            rt::temp!(t_1, Domain<FuzzBinopOp>);
            Domain::<FuzzBinopOp>::ctor_Domain_FuzzBinopOp_ref(t_1.p(), inner);
            ContainerOfImplBase_d0f4::ctor_Domain_FuzzBinopOp(this as *mut ContainerOfImplBase_d0f4, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_12e03(ret: *mut list_CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
            domain_implementor_DomainBase_0147_00147::domain_implementor_MaybeGetRandomSeed_BitGenRef_bff99(
                &raw mut seed,
                this as *mut domain_implementor_DomainBase_0147_00147,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_CopyableAny::ctor_list_CopyableAny_ref(ret, __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_op_deref_6c06b(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_d0f4::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_d0f4, prng);
        list_CopyableAny::ctor(ret);
        let _val = rt::guard(ret);
        while list_CopyableAny::size(ret) < size {
            {
                rt::temp!(t_1, CopyableAny);
                list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                    ret,
                    __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(list_CopyableAny::end(ret)),
                    {
                        Domain::<FuzzBinopOp>::fuzztest_Init_BitGenRef_2f384(
                            t_1.p(),
                            &raw mut (*this).base.inner_,
                            prng,
                        );
                        t_1.live()
                    },
                );
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_252e(
        ret: *mut StatusOr_list_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_a678>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_a678>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_a678>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_CopyableAny::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_a678>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_a678>,
        ) {
            if ContainerOfImplBase_d0f4::min_size(this as *const ContainerOfImplBase_d0f4) > 0 {
                TraversalContext::<SequenceContainerOfImpl_a678>::domain_implementor_FailWithBudgetExceeded_decc0(
                    ctx as *mut TraversalContext<SequenceContainerOfImpl_a678>,
                );
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_a678>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_a678>,
                    );
                    StatusOr_list_CopyableAny::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_CopyableAny);
                list_CopyableAny::ctor(t_2.p());
                StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
            domain_implementor_DomainBase_0147_00147::domain_implementor_MaybeGetRandomSeed_BitGenRef_bff99(
                &raw mut seed,
                this as *mut domain_implementor_DomainBase_0147_00147,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_op_deref_a3bed(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_d0f4::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_d0f4, prng);
        rt::local!(val, list_CopyableAny);
        list_CopyableAny::ctor(val);
        let _val = rt::guard(val);
        while list_CopyableAny::size(val) < size {
            let mut elem = rt::room!(StatusOr_CopyableAny);
            Domain::<FuzzBinopOp>::InitWithTraversalCtx_InitTraversalContext_Domain_FuzzBinopOp(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext::<Domain<FuzzBinopOp>>::new::<SequenceContainerOfImpl_a678>(ctx))
                    .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_CopyableAny::absl_ok_const_2a577(&raw const elem) {
                if list_CopyableAny::size(val)
                    >= ContainerOfImplBase_d0f4::min_size(this as *const ContainerOfImplBase_d0f4)
                {
                    StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_CopyableAny::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_list_CopyableAny::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                val,
                __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(list_CopyableAny::end(val)),
                OperatorBase::<CopyableAny>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<CopyableAny>,
                ),
            );
        }
        StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn internal_CountNumberOfFields_list_CopyableAny_ref_2054c(
        this: *mut Self,
        val: *mut list_CopyableAny,
    ) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while __Cr_op_ne_T_T_62e59::<CopyableAny>(begin_1, end_1) {
            let i = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(Domain::<FuzzBinopOp>::fuzztest_CountNumberOfFields_CopyableAny_ref_324b5(
                    &raw mut (*this).base.inner_,
                    i,
                ));
            __list_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        total_weight
    }

    #[inline]
    pub unsafe fn internal_MutateSelectedField_list_CopyableAny_ref_BitGenRef_MutationMetadata_c211d(
        this: *mut Self,
        val: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while __Cr_op_ne_T_T_62e59::<CopyableAny>(begin_1, end_1) {
            let i = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(Domain::<FuzzBinopOp>::fuzztest_MutateSelectedField_CopyableAny_ref_BitGenRef_MutationMetadata_ref__56e14(&raw mut (*this).base.inner_, i, prng, metadata, only_shrink, selected_field_index.wrapping_sub(field_counter)));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        field_counter
    }

    #[inline]
    pub unsafe fn internal_GrowOne_list_CopyableAny_ref_BitGenRef_2affc(
        this: *mut Self,
        val: *mut list_CopyableAny,
        prng: BitGenRef,
    ) {
        {
            rt::temp!(t_1, CopyableAny);
            list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                val,
                __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<CopyableAny>(
                        val,
                        include_end::kYes,
                        prng,
                    ),
                ),
                {
                    Domain::<FuzzBinopOp>::fuzztest_Init_BitGenRef_2f384(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn internal_MutateElement_list_CopyableAny_ref_BitGenRef_MutationMetadata_17793(
        this: *mut Self,
        p1: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<CopyableAny>,
    ) {
        Domain::<FuzzBinopOp>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__68c0c(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_b436 = SequenceContainerOfImplBase<
    vector_FieldType,
    AggregateOfImpl_FieldType_1_661c,
    list_c801,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl SequenceContainerOfImplBase_b436 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_b436_ref_3facc(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_806d::internal_ctor_ContainerOfImplBase_806d_ref_2552f(
            this as *mut ContainerOfImplBase_806d,
            p1 as *const ContainerOfImplBase_806d,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_b436_ref_07d2f(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_806d::internal_ctor_ContainerOfImplBase_806d_ref_5b531(
            this as *mut ContainerOfImplBase_806d,
            p1 as *mut ContainerOfImplBase_806d,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_e329d(this: *mut Self) {
        ContainerOfImplBase_806d::internal_dtor_6d044(this as *mut ContainerOfImplBase_806d);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_FieldType_1_661c(this: *mut Self, inner: *mut AggregateOfImpl_FieldType_1_661c) {
        {
            rt::temp!(t_1, AggregateOfImpl_FieldType_1_661c);
            AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_99dff(t_1.p(), inner);
            ContainerOfImplBase_806d::ctor_AggregateOfImpl_FieldType_1_661c(
                this as *mut ContainerOfImplBase_806d,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_273f4(ret: *mut list_c801, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_c801, __optional_move_base_6a5a>);
            DomainBase_fff4::domain_implementor_MaybeGetRandomSeed_BitGenRef_f12bd(
                &raw mut seed,
                this as *mut DomainBase_fff4,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_c801::__Cr_ctor_T_c76db(
                    ret,
                    __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_806d::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_806d, prng);
        list_c801::ctor(ret);
        let _val = rt::guard(ret);
        while list_c801::size(ret) < size {
            list_c801::__Cr_insert_T_T_ade91(
                ret,
                __list_const_iterator::<tuple_f893>::__Cr_new_T_0113b(list_c801::end(ret)),
                &mut AggregateOfImpl_FieldType_1_661c::internal_Init_BitGenRef_abaa1(
                    &raw mut (*this).base.inner_,
                    prng,
                ),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_842d(
        ret: *mut StatusOr_bd8f,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_FieldType_ad7d>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_bd8f::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_FieldType_ad7d>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d>,
        ) {
            if ContainerOfImplBase_806d::min_size(this as *const ContainerOfImplBase_806d) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_FieldType_ad7d>::domain_implementor_FailWithBudgetExceeded_286d0(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_FieldType_ad7d>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_FieldType_ad7d>,
                    );
                    StatusOr_bd8f::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_c801);
                list_c801::ctor(t_2.p());
                StatusOr_bd8f::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_c801, __optional_move_base_6a5a>);
            DomainBase_fff4::domain_implementor_MaybeGetRandomSeed_BitGenRef_f12bd(
                &raw mut seed,
                this as *mut DomainBase_fff4,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_bd8f::absl_ctor_T_442_9ae1f(
                    ret,
                    __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_806d::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_806d, prng);
        rt::local!(val, list_c801);
        list_c801::ctor(val);
        let _val = rt::guard(val);
        while list_c801::size(val) < size {
            let mut elem = rt::room!(StatusOr_02d2);
            AggregateOfImpl_FieldType_1_661c::InitWithTraversalCtx_InitTraversalContext_234f(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext::<AggregateOfImpl_FieldType_1_661c>::new::<
                    SequenceContainerOfImpl_vector_FieldType_ad7d,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_02d2::absl_ok_const_2a577(&raw const elem) {
                if list_c801::size(val) >= ContainerOfImplBase_806d::min_size(this as *const ContainerOfImplBase_806d) {
                    StatusOr_bd8f::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_02d2::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_bd8f::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_c801::__Cr_insert_T_T_ade91(
                val,
                __list_const_iterator::<tuple_f893>::__Cr_new_T_0113b(list_c801::end(val)),
                OperatorBase::<tuple_f893>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<tuple_f893>,
                ),
            );
        }
        StatusOr_bd8f::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn GrowOne_list_c801_ref(this: *mut Self, val: *mut list_c801, prng: BitGenRef) {
        list_c801::__Cr_insert_T_T_ade91(
            val,
            __list_const_iterator::<tuple_f893>::__Cr_new_T_0113b(
                internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_f893>(val, include_end::kYes, prng),
            ),
            &mut AggregateOfImpl_FieldType_1_661c::internal_Init_BitGenRef_abaa1(&raw mut (*this).base.inner_, prng),
        );
    }

    #[inline]
    pub unsafe fn MutateElement_list_c801_ref(
        this: *mut Self,
        p1: *mut list_c801,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<tuple_f893>,
    ) {
        AggregateOfImpl_FieldType_1_661c::Mutate_tuple_f893_ref(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_a286 =
    SequenceContainerOfImplBase<vector_Module, Domain<Module>, list_CopyableAny, bool, __Cr_optional_15d95<bool>>;

impl SequenceContainerOfImplBase_a286 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_a286_ref_62ce6(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_4c63::internal_ctor_ContainerOfImplBase_4c63_ref_7c6c7(
            this as *mut ContainerOfImplBase_4c63,
            p1 as *const ContainerOfImplBase_4c63,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_a286_ref_00c93(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_4c63::internal_ctor_ContainerOfImplBase_4c63_ref_d024e(
            this as *mut ContainerOfImplBase_4c63,
            p1 as *mut ContainerOfImplBase_4c63,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_0d730(this: *mut Self) {
        ContainerOfImplBase_4c63::internal_dtor_575d7(this as *mut ContainerOfImplBase_4c63);
    }

    #[inline]
    pub unsafe fn ctor_Domain_Module(this: *mut Self, inner: *mut Domain<Module>) {
        {
            rt::temp!(t_1, Domain<Module>);
            Domain::<Module>::ctor_Domain_Module_ref(t_1.p(), inner);
            ContainerOfImplBase_4c63::ctor_Domain_Module(this as *mut ContainerOfImplBase_4c63, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_92cad(ret: *mut list_CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
            DomainBase_8806::domain_implementor_MaybeGetRandomSeed_BitGenRef_efd82(
                &raw mut seed,
                this as *mut DomainBase_8806,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_CopyableAny::ctor_list_CopyableAny_ref(ret, __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_op_deref_6c06b(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_4c63::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_4c63, prng);
        list_CopyableAny::ctor(ret);
        let _val = rt::guard(ret);
        while list_CopyableAny::size(ret) < size {
            {
                rt::temp!(t_1, CopyableAny);
                list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                    ret,
                    __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(list_CopyableAny::end(ret)),
                    {
                        Domain::<Module>::fuzztest_Init_BitGenRef_1c730(t_1.p(), &raw mut (*this).base.inner_, prng);
                        t_1.live()
                    },
                );
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_e249(
        ret: *mut StatusOr_list_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_Module_Domain_Module>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_CopyableAny::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_Module_Domain_Module>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module>,
        ) {
            if ContainerOfImplBase_4c63::min_size(this as *const ContainerOfImplBase_4c63) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_Module_Domain_Module>::domain_implementor_FailWithBudgetExceeded_07b21(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_Module_Domain_Module>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_Module_Domain_Module>,
                    );
                    StatusOr_list_CopyableAny::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_CopyableAny);
                list_CopyableAny::ctor(t_2.p());
                StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
            DomainBase_8806::domain_implementor_MaybeGetRandomSeed_BitGenRef_efd82(
                &raw mut seed,
                this as *mut DomainBase_8806,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_op_deref_a3bed(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_4c63::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_4c63, prng);
        rt::local!(val, list_CopyableAny);
        list_CopyableAny::ctor(val);
        let _val = rt::guard(val);
        while list_CopyableAny::size(val) < size {
            let mut elem = rt::room!(StatusOr_CopyableAny);
            Domain::<Module>::InitWithTraversalCtx_InitTraversalContext_Domain_Module(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext::<Domain<Module>>::new::<
                    SequenceContainerOfImpl_vector_Module_Domain_Module,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_CopyableAny::absl_ok_const_2a577(&raw const elem) {
                if list_CopyableAny::size(val)
                    >= ContainerOfImplBase_4c63::min_size(this as *const ContainerOfImplBase_4c63)
                {
                    StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_CopyableAny::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_list_CopyableAny::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                val,
                __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(list_CopyableAny::end(val)),
                OperatorBase::<CopyableAny>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<CopyableAny>,
                ),
            );
        }
        StatusOr_list_CopyableAny::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn internal_CountNumberOfFields_list_CopyableAny_ref_b4295(
        this: *mut Self,
        val: *mut list_CopyableAny,
    ) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while __Cr_op_ne_T_T_62e59::<CopyableAny>(begin_1, end_1) {
            let i = begin_1.op_deref();
            total_weight = total_weight.wrapping_add(
                Domain::<Module>::fuzztest_CountNumberOfFields_CopyableAny_ref_617ca(&raw mut (*this).base.inner_, i),
            );
            __list_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        total_weight
    }

    #[inline]
    pub unsafe fn internal_MutateSelectedField_list_CopyableAny_ref_BitGenRef_MutationMetadata_b5392(
        this: *mut Self,
        val: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while __Cr_op_ne_T_T_62e59::<CopyableAny>(begin_1, end_1) {
            let i = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(
                Domain::<Module>::fuzztest_MutateSelectedField_CopyableAny_ref_BitGenRef_MutationMetadata_ref__76281(
                    &raw mut (*this).base.inner_,
                    i,
                    prng,
                    metadata,
                    only_shrink,
                    selected_field_index.wrapping_sub(field_counter),
                ),
            );
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator::<CopyableAny>::op_inc(&raw mut begin_1);
        }
        field_counter
    }

    #[inline]
    pub unsafe fn internal_GrowOne_list_CopyableAny_ref_BitGenRef_8b985(
        this: *mut Self,
        val: *mut list_CopyableAny,
        prng: BitGenRef,
    ) {
        {
            rt::temp!(t_1, CopyableAny);
            list_CopyableAny::insert___list_const_iterator_CopyableAny_void_ptr(
                val,
                __list_const_iterator::<CopyableAny>::__Cr_new_T_0113b(
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<CopyableAny>(
                        val,
                        include_end::kYes,
                        prng,
                    ),
                ),
                {
                    Domain::<Module>::fuzztest_Init_BitGenRef_1c730(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn internal_MutateElement_list_CopyableAny_ref_BitGenRef_MutationMetadata_6a0e2(
        this: *mut Self,
        p1: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<CopyableAny>,
    ) {
        Domain::<Module>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__80a2d(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_8242 =
    SequenceContainerOfImplBase<vector_RecursionGroup, OneOfImpl_8399, list_24c3, bool, __Cr_optional_15d95<bool>>;

impl SequenceContainerOfImplBase_8242 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_8242_ref_80efc(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_7eda::internal_ctor_ContainerOfImplBase_7eda_ref_f2dd3(
            this as *mut ContainerOfImplBase_7eda,
            p1 as *const ContainerOfImplBase_7eda,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_8242_ref_e70e3(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_7eda::internal_ctor_ContainerOfImplBase_7eda_ref_1658f(
            this as *mut ContainerOfImplBase_7eda,
            p1 as *mut ContainerOfImplBase_7eda,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_da148(this: *mut Self) {
        ContainerOfImplBase_7eda::internal_dtor_118e9(this as *mut ContainerOfImplBase_7eda);
    }

    #[inline]
    pub unsafe fn ctor_OneOfImpl_8399(this: *mut Self, inner: *mut OneOfImpl_8399) {
        {
            rt::temp!(t_1, OneOfImpl_8399);
            OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_11e0f(t_1.p(), inner);
            ContainerOfImplBase_7eda::ctor_OneOfImpl_8399(this as *mut ContainerOfImplBase_7eda, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_f082c(ret: *mut list_24c3, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_24c3, __optional_move_base_7014>);
            DomainBase_b825::domain_implementor_MaybeGetRandomSeed_BitGenRef_43516(
                &raw mut seed,
                this as *mut DomainBase_b825,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_24c3::__Cr_ctor_list_24c3_ref_889f8(
                    ret,
                    __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_7eda::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_7eda, prng);
        list_24c3::ctor(ret);
        let _val = rt::guard(ret);
        while list_24c3::size(ret) < size {
            {
                rt::temp!(t_1, variant_37e9);
                list_24c3::insert(ret, __list_const_iterator::<variant_37e9>::__Cr_new_T_0113b(list_24c3::end(ret)), {
                    OneOfImpl_8399::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                });
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_ce8f(
        ret: *mut StatusOr_81aa,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_6df2>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_6df2>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_6df2>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_81aa::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_6df2>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_6df2>,
        ) {
            if ContainerOfImplBase_7eda::min_size(this as *const ContainerOfImplBase_7eda) > 0 {
                TraversalContext::<SequenceContainerOfImpl_6df2>::domain_implementor_FailWithBudgetExceeded_a2086(
                    ctx as *mut TraversalContext<SequenceContainerOfImpl_6df2>,
                );
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_6df2>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_6df2>,
                    );
                    StatusOr_81aa::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_24c3);
                list_24c3::ctor(t_2.p());
                StatusOr_81aa::ctor_86da(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_24c3, __optional_move_base_7014>);
            DomainBase_b825::domain_implementor_MaybeGetRandomSeed_BitGenRef_43516(
                &raw mut seed,
                this as *mut DomainBase_b825,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_81aa::ctor_86da(
                    ret,
                    __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_7eda::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_7eda, prng);
        rt::local!(val, list_24c3);
        list_24c3::ctor(val);
        let _val = rt::guard(val);
        while list_24c3::size(val) < size {
            let mut elem = rt::room!(StatusOr_068a);
            DomainBase_9140::InitWithTraversalCtx_InitTraversalContext_13b0(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_9140,
                prng,
                &mut rt::scoped(InitTraversalContext::<OneOfImpl_8399>::new::<SequenceContainerOfImpl_6df2>(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_068a::ok(&raw const elem) {
                if list_24c3::size(val) >= ContainerOfImplBase_7eda::min_size(this as *const ContainerOfImplBase_7eda) {
                    StatusOr_81aa::ctor_86da(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_068a::status(t_3.p(), &raw mut elem);
                    StatusOr_81aa::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_24c3::insert(
                val,
                __list_const_iterator::<variant_37e9>::__Cr_new_T_0113b(list_24c3::end(val)),
                OperatorBase::<variant_37e9>::internal_statusor_op_deref_b5e66(
                    &raw mut elem as *mut OperatorBase<variant_37e9>,
                ),
            );
        }
        StatusOr_81aa::ctor_86da(ret, val);
    }

    #[inline]
    pub unsafe fn CountNumberOfFields_list_24c3_ref(this: *mut Self, val: *mut list_24c3) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_24c3::begin(val);
        let end_1 = list_24c3::end(val);
        while __Cr_op_ne_T_T_62e59::<variant_37e9>(begin_1, end_1) {
            let i = begin_1.op_deref();
            total_weight = total_weight.wrapping_add(DomainBase_9140::CountNumberOfFields(
                &raw mut (*this).base.inner_ as *mut DomainBase_9140,
                i,
            ));
            __list_iterator::<variant_37e9>::op_inc(&raw mut begin_1);
        }
        total_weight
    }

    #[inline]
    pub unsafe fn MutateSelectedField_list_24c3_ref(
        this: *mut Self,
        val: *mut list_24c3,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_24c3::begin(val);
        let end_1 = list_24c3::end(val);
        while __Cr_op_ne_T_T_62e59::<variant_37e9>(begin_1, end_1) {
            let i = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_9140::MutateSelectedField(
                &raw mut (*this).base.inner_ as *mut DomainBase_9140,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator::<variant_37e9>::op_inc(&raw mut begin_1);
        }
        field_counter
    }

    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_24c3, prng: BitGenRef) {
        {
            rt::temp!(t_1, variant_37e9);
            list_24c3::insert(
                val,
                __list_const_iterator::<variant_37e9>::__Cr_new_T_0113b(ChoosePosition_aa1b(
                    val,
                    include_end::kYes,
                    prng,
                )),
                {
                    OneOfImpl_8399::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn MutateElement_list_24c3_ref(
        this: *mut Self,
        p1: *mut list_24c3,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<variant_37e9>,
    ) {
        OneOfImpl_8399::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

pub type SequenceContainerOfImplBase_a70e =
    SequenceContainerOfImplBase<vector_SubType, MapImpl_Lambda_4042, list_c7b7, bool, __Cr_optional_15d95<bool>>;

impl SequenceContainerOfImplBase_a70e {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_a70e_ref_6078f(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_3ae1::internal_ctor_ContainerOfImplBase_3ae1_ref_4160d(
            this as *mut ContainerOfImplBase_3ae1,
            p1 as *const ContainerOfImplBase_3ae1,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_a70e_ref_c32ec(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_3ae1::internal_ctor_ContainerOfImplBase_3ae1_ref_ce040(
            this as *mut ContainerOfImplBase_3ae1,
            p1 as *mut ContainerOfImplBase_3ae1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_85367(this: *mut Self) {
        ContainerOfImplBase_3ae1::internal_dtor_133f8(this as *mut ContainerOfImplBase_3ae1);
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_4042(this: *mut Self, inner: *mut MapImpl_Lambda_4042) {
        {
            rt::temp!(t_1, MapImpl_Lambda_4042);
            MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_9cd71(t_1.p(), inner);
            ContainerOfImplBase_3ae1::ctor_MapImpl_Lambda_4042(this as *mut ContainerOfImplBase_3ae1, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_90cb9(ret: *mut list_c7b7, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_c7b7, __optional_move_base_a676>);
            DomainBase_63e2::domain_implementor_MaybeGetRandomSeed_BitGenRef_adaf7(
                &raw mut seed,
                this as *mut DomainBase_63e2,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_c7b7::ctor_list_c7b7_ref(
                    ret,
                    __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_3ae1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_3ae1, prng);
        list_c7b7::ctor(ret);
        let _val = rt::guard(ret);
        while list_c7b7::size(ret) < size {
            {
                rt::temp!(t_1, tuple_d73d);
                list_c7b7::insert___list_const_iterator_f75f(
                    ret,
                    __list_const_iterator::<tuple_d73d>::__Cr_new_T_0113b(list_c7b7::end(ret)),
                    {
                        MapImpl_Lambda_4042::internal_Init_BitGenRef_72162(t_1.p(), &raw mut (*this).base.inner_, prng);
                        t_1.live()
                    },
                );
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_5681(
        ret: *mut StatusOr_66a2,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_SubType_db79>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_SubType_db79>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_SubType_db79>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_66a2::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_SubType_db79>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_SubType_db79>,
        ) {
            if ContainerOfImplBase_3ae1::min_size(this as *const ContainerOfImplBase_3ae1) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_SubType_db79>::domain_implementor_FailWithBudgetExceeded_0b2cf(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_SubType_db79>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_SubType_db79>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_SubType_db79>,
                    );
                    StatusOr_66a2::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_c7b7);
                list_c7b7::ctor(t_2.p());
                StatusOr_66a2::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_c7b7, __optional_move_base_a676>);
            DomainBase_63e2::domain_implementor_MaybeGetRandomSeed_BitGenRef_adaf7(
                &raw mut seed,
                this as *mut DomainBase_63e2,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_66a2::absl_ctor_T_442_9ae1f(
                    ret,
                    __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_3ae1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_3ae1, prng);
        rt::local!(val, list_c7b7);
        list_c7b7::ctor(val);
        let _val = rt::guard(val);
        while list_c7b7::size(val) < size {
            rt::local!(elem, StatusOr_e301);
            DomainBase_0266::InitWithTraversalCtx_InitTraversalContext_e1fe(
                elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_0266,
                prng,
                &mut rt::scoped(InitTraversalContext::<MapImpl_Lambda_4042>::new::<
                    SequenceContainerOfImpl_vector_SubType_db79,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(elem);
            if !StatusOr_e301::absl_ok_const_2a577(elem) {
                if list_c7b7::size(val) >= ContainerOfImplBase_3ae1::min_size(this as *const ContainerOfImplBase_3ae1) {
                    StatusOr_66a2::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_e301::absl_status_97f4b(t_3.p(), elem);
                    StatusOr_66a2::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_c7b7::insert___list_const_iterator_f75f(
                val,
                __list_const_iterator::<tuple_d73d>::__Cr_new_T_0113b(list_c7b7::end(val)),
                OperatorBase::<tuple_d73d>::internal_statusor_op_deref_8e5cd(elem as *mut OperatorBase<tuple_d73d>),
            );
        }
        StatusOr_66a2::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn GrowOne_list_c7b7_ref(this: *mut Self, val: *mut list_c7b7, prng: BitGenRef) {
        {
            rt::temp!(t_1, tuple_d73d);
            list_c7b7::insert___list_const_iterator_f75f(
                val,
                __list_const_iterator::<tuple_d73d>::__Cr_new_T_0113b(
                    internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<tuple_d73d>(val, include_end::kYes, prng),
                ),
                {
                    MapImpl_Lambda_4042::internal_Init_BitGenRef_72162(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn MutateElement_list_c7b7_ref(
        this: *mut Self,
        p1: *mut list_c7b7,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<tuple_d73d>,
    ) {
        MapImpl_Lambda_4042::Mutate_tuple_d73d_ref(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBase_f4b8 =
    SequenceContainerOfImplBase<vector_ValType, MapImpl_Lambda_5faa, list_98dd, bool, __Cr_optional_15d95<bool>>;

impl SequenceContainerOfImplBase_f4b8 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_f4b8_ref_212cc(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_3040::internal_ctor_ContainerOfImplBase_3040_ref_9591f(
            this as *mut ContainerOfImplBase_3040,
            p1 as *const ContainerOfImplBase_3040,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_f4b8_ref_bd1d4(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_3040::internal_ctor_ContainerOfImplBase_3040_ref_6ce3e(
            this as *mut ContainerOfImplBase_3040,
            p1 as *mut ContainerOfImplBase_3040,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_4f1d4(this: *mut Self) {
        ContainerOfImplBase_3040::internal_dtor_5485d(this as *mut ContainerOfImplBase_3040);
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_5faa(this: *mut Self, inner: *mut MapImpl_Lambda_5faa) {
        {
            rt::temp!(t_1, MapImpl_Lambda_5faa);
            MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_79ced(t_1.p(), inner);
            ContainerOfImplBase_3040::ctor_MapImpl_Lambda_5faa(this as *mut ContainerOfImplBase_3040, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_32e61(ret: *mut list_98dd, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>);
            DomainBase_d883::domain_implementor_MaybeGetRandomSeed_BitGenRef_f7298(
                &raw mut seed,
                this as *mut DomainBase_d883,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                list_98dd::__Cr_ctor_T_c76db(
                    ret,
                    __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_3040::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_3040, prng);
        list_98dd::ctor(ret);
        let _val = rt::guard(ret);
        while list_98dd::size(ret) < size {
            list_98dd::__Cr_insert_T_T_ade91(
                ret,
                __list_const_iterator::<__Cr_tuple_39ed7<variant_09ab>>::__Cr_new_T_0113b(list_98dd::end(ret)),
                &mut MapImpl_Lambda_5faa::internal_Init_BitGenRef_bcf7d(&raw mut (*this).base.inner_, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_bba2,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl_vector_ValType_dc8a>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_bba2::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl_vector_ValType_dc8a>::IsResourceExhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a>,
        ) {
            if ContainerOfImplBase_3040::min_size(this as *const ContainerOfImplBase_3040) > 0 {
                TraversalContext::<SequenceContainerOfImpl_vector_ValType_dc8a>::domain_implementor_FailWithBudgetExceeded_03559(ctx as *mut TraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a>);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext::<SequenceContainerOfImpl_vector_ValType_dc8a>::status(
                        t_1.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImpl_vector_ValType_dc8a>,
                    );
                    StatusOr_bba2::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_98dd);
                list_98dd::ctor(t_2.p());
                StatusOr_bba2::absl_ctor_T_442_9ae1f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>);
            DomainBase_d883::domain_implementor_MaybeGetRandomSeed_BitGenRef_f7298(
                &raw mut seed,
                this as *mut DomainBase_d883,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                StatusOr_bba2::absl_ctor_T_442_9ae1f(
                    ret,
                    __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_op_deref_a3bed(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_3040::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_3040, prng);
        rt::local!(val, list_98dd);
        list_98dd::ctor(val);
        let _val = rt::guard(val);
        while list_98dd::size(val) < size {
            let mut elem = rt::room!(StatusOr_00e4);
            DomainBase_1a5a::InitWithTraversalCtx_InitTraversalContext_2682(
                &raw mut elem,
                &raw mut (*this).base.inner_ as *mut DomainBase_1a5a,
                prng,
                &mut rt::scoped(InitTraversalContext::<MapImpl_Lambda_5faa>::new::<
                    SequenceContainerOfImpl_vector_ValType_dc8a,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_00e4::absl_ok_const_2a577(&raw const elem) {
                if list_98dd::size(val) >= ContainerOfImplBase_3040::min_size(this as *const ContainerOfImplBase_3040) {
                    StatusOr_bba2::absl_ctor_T_442_9ae1f(ret, val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_00e4::absl_status_97f4b(t_3.p(), &raw mut elem);
                    StatusOr_bba2::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            list_98dd::__Cr_insert_T_T_ade91(
                val,
                __list_const_iterator::<__Cr_tuple_39ed7<variant_09ab>>::__Cr_new_T_0113b(list_98dd::end(val)),
                OperatorBase::<__Cr_tuple_39ed7<variant_09ab>>::internal_statusor_op_deref_8e5cd(
                    &raw mut elem as *mut OperatorBase<__Cr_tuple_39ed7<variant_09ab>>,
                ),
            );
        }
        StatusOr_bba2::absl_ctor_T_442_9ae1f(ret, val);
    }

    #[inline]
    pub unsafe fn GrowOne_list_98dd_ref(this: *mut Self, val: *mut list_98dd, prng: BitGenRef) {
        list_98dd::__Cr_insert_T_T_ade91(
            val,
            __list_const_iterator::<__Cr_tuple_39ed7<variant_09ab>>::__Cr_new_T_0113b(
                internal_ChoosePosition_T_IncludeEnd_BitGenRef_57_d98bf::<__Cr_tuple_39ed7<variant_09ab>>(
                    val,
                    include_end::kYes,
                    prng,
                ),
            ),
            &mut MapImpl_Lambda_5faa::internal_Init_BitGenRef_bcf7d(&raw mut (*this).base.inner_, prng),
        );
    }

    #[inline]
    pub unsafe fn MutateElement_list_98dd_ref(
        this: *mut Self,
        p1: *mut list_98dd,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<__Cr_tuple_39ed7<variant_09ab>>,
    ) {
        MapImpl_Lambda_5faa::Mutate_tuple_8365_ref(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl<InnerDomain: Copy>
    SequenceContainerOfImplBase<
        string,
        InnerDomain,
        string,
        ContainerDictionary<string>,
        optional_DictionaryEntry_string,
    >
{
    #[inline]
    pub unsafe fn CountNumberOfFields_string_ref(this: *mut Self, val: *mut string) -> usize {
        let mut total_weight: usize = 0;
        for i in rt::each(string::__Cr_begin_97e26(val).__i_, string::end(val).__i_) {
            total_weight = total_weight.wrapping_add(
                DomainBase::<InnerDomain, i8, i8, vector_i8, vector_i8>::CountNumberOfFields(
                    &raw mut (*this).base.inner_ as *mut DomainBase<InnerDomain, i8, i8, vector_i8, vector_i8>,
                    i,
                ),
            );
        }
        total_weight
    }

    #[inline]
    pub unsafe fn MutateSelectedField_string_ref(
        this: *mut Self,
        val: *mut string,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        for i in rt::each(string::__Cr_begin_97e26(val).__i_, string::end(val).__i_) {
            field_counter = field_counter.wrapping_add(
                DomainBase::<InnerDomain, i8, i8, vector_i8, vector_i8>::MutateSelectedField(
                    &raw mut (*this).base.inner_ as *mut DomainBase<InnerDomain, i8, i8, vector_i8, vector_i8>,
                    i,
                    prng,
                    metadata,
                    only_shrink,
                    selected_field_index.wrapping_sub(field_counter),
                ),
            );
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }
}

impl<T: Copy, InnerDomain: Copy>
    SequenceContainerOfImplBase<
        __Cr_vector_a38e9<T, allocator<T>>,
        InnerDomain,
        __Cr_vector_a38e9<T, allocator<T>>,
        ContainerDictionary<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr_optional_695cf<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn internal_CountNumberOfFields_T_1d16b(
        this: *mut Self,
        val: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> usize {
        let mut total_weight: usize = 0;
        for i in rt::each(
            __Cr_vector_a38e9::<T, allocator<T>>::begin(val).__i_,
            __Cr_vector_a38e9::<T, allocator<T>>::end(val).__i_,
        ) {
            total_weight = total_weight.wrapping_add(DomainBase::<
                InnerDomain,
                T,
                T,
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >::CountNumberOfFields(
                &raw mut (*this).base.inner_
                    as *mut DomainBase<
                        InnerDomain,
                        T,
                        T,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                i,
            ));
        }
        total_weight
    }

    #[inline]
    pub unsafe fn internal_MutateSelectedField_T_BitGenRef_MutationMetadata_ref_bool_usize_02853(
        this: *mut Self,
        val: *mut __Cr_vector_a38e9<T, allocator<T>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        for i in rt::each(
            __Cr_vector_a38e9::<T, allocator<T>>::begin(val).__i_,
            __Cr_vector_a38e9::<T, allocator<T>>::end(val).__i_,
        ) {
            field_counter = field_counter.wrapping_add(DomainBase::<
                InnerDomain,
                T,
                T,
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >::MutateSelectedField(
                &raw mut (*this).base.inner_
                    as *mut DomainBase<
                        InnerDomain,
                        T,
                        T,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy>
    SequenceContainerOfImplBase<
        __Cr_vector_a38e9<T, allocator<T>>,
        InnerDomain,
        __Cr_list_f801f<U, allocator<U>>,
        bool,
        __Cr_optional_15d95<bool>,
    >
{
    #[inline]
    pub unsafe fn internal_CountNumberOfFields_T_2e325(
        this: *mut Self,
        val: *mut __Cr_list_f801f<U, allocator<U>>,
    ) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = __Cr_list_f801f::<U, allocator<U>>::begin(val);
        let end_1 = __Cr_list_f801f::<U, allocator<U>>::end(val);
        while __Cr_op_ne_T_T_62e59::<U>(begin_1, end_1) {
            let i = begin_1.op_deref();
            total_weight = total_weight.wrapping_add(DomainBase::<
                InnerDomain,
                T,
                U,
                __Cr_vector_a38e9<U, allocator<U>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >::CountNumberOfFields(
                &raw mut (*this).base.inner_
                    as *mut DomainBase<
                        InnerDomain,
                        T,
                        U,
                        __Cr_vector_a38e9<U, allocator<U>>,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                i,
            ));
            __list_iterator::<U>::op_inc(&raw mut begin_1);
        }
        total_weight
    }

    #[inline]
    pub unsafe fn internal_MutateSelectedField_T_BitGenRef_MutationMetadata_ref_bool_usize_b3573(
        this: *mut Self,
        val: *mut __Cr_list_f801f<U, allocator<U>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = __Cr_list_f801f::<U, allocator<U>>::begin(val);
        let end_1 = __Cr_list_f801f::<U, allocator<U>>::end(val);
        while __Cr_op_ne_T_T_62e59::<U>(begin_1, end_1) {
            let i = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase::<
                InnerDomain,
                T,
                U,
                __Cr_vector_a38e9<U, allocator<U>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >::MutateSelectedField(
                &raw mut (*this).base.inner_
                    as *mut DomainBase<
                        InnerDomain,
                        T,
                        U,
                        __Cr_vector_a38e9<U, allocator<U>>,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator::<U>::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl<T: Copy>
    SequenceContainerOfImplBase<
        __Cr_vector_a38e9<T, allocator<T>>,
        internal_MapImpl_1f82f<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>, T, i8, __Cr_vector_a38e9<T, allocator<T>>>,
        list_tuple_i8,
        bool,
        __Cr_optional_15d95<bool>,
    >
{
    #[inline]
    pub unsafe fn MutateElement_list_tuple_i8_ref(
        this: *mut Self,
        p1: *mut list_tuple_i8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<__Cr_tuple_39ed7<i8>>,
    ) {
        internal_MapImpl_1f82f::<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>, T, i8, __Cr_vector_a38e9<T, allocator<T>>>::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl<T: Copy>
    SequenceContainerOfImplBase<
        __Cr_vector_a38e9<T, allocator<T>>,
        internal_MapImpl_1f82f<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            T,
            variant_i8_ElementOfImplCorpusType,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        list_ff33,
        bool,
        __Cr_optional_15d95<bool>,
    >
{
    #[inline]
    pub unsafe fn MutateElement_list_ff33_ref(
        this: *mut Self,
        p1: *mut list_ff33,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
    ) {
        internal_MapImpl_1f82f::<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            T,
            variant_i8_ElementOfImplCorpusType,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::Mutate_tuple_e895_ref(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl<T, InnerDomain, U, V, W> {
    pub base: SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
}

pub type SequenceContainerOfImpl_string_ArbitraryImpl_i8 = SequenceContainerOfImpl<
    string,
    ArbitraryImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_DictionaryEntry_string,
>;

impl SequenceContainerOfImpl_string_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SequenceContainerOfImplBase_727b::ctor(this as *mut SequenceContainerOfImplBase_727b);
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_string_ArbitraryImpl_i8_a79db(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_727b::internal_ctor_SequenceContainerOfImplBase_727b_ref_f4554(
            this as *mut SequenceContainerOfImplBase_727b,
            p1 as *const SequenceContainerOfImplBase_727b,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_string_ArbitraryImpl_i8_3ed1b(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_727b::internal_ctor_SequenceContainerOfImplBase_727b_ref_89092(
            this as *mut SequenceContainerOfImplBase_727b,
            p1 as *mut SequenceContainerOfImplBase_727b,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_4dff9(this: *mut Self) {
        SequenceContainerOfImplBase_727b::internal_dtor_57292(this as *mut SequenceContainerOfImplBase_727b);
    }
}

pub type SequenceContainerOfImpl_string_InRangeImpl_i8 = SequenceContainerOfImpl<
    string,
    InRangeImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_DictionaryEntry_string,
>;

impl rt::Destroy for SequenceContainerOfImpl_string_InRangeImpl_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_string_InRangeImpl_i8) {
        SequenceContainerOfImpl_string_InRangeImpl_i8::internal_dtor_b7ad8(this)
    }
}

impl SequenceContainerOfImpl_string_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_50df9(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_3606::internal_ctor_SequenceContainerOfImplBase_3606_ref_47cbe(
            this as *mut SequenceContainerOfImplBase_3606,
            p1 as *const SequenceContainerOfImplBase_3606,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_ef42e(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_3606::internal_ctor_SequenceContainerOfImplBase_3606_ref_670b6(
            this as *mut SequenceContainerOfImplBase_3606,
            p1 as *mut SequenceContainerOfImplBase_3606,
        );
    }

    #[inline]
    pub unsafe fn ctor_InRangeImpl_i8(this: *mut Self, p1: *mut InRangeImpl<i8>) {
        SequenceContainerOfImplBase_3606::ctor_InRangeImpl_i8(this as *mut SequenceContainerOfImplBase_3606, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_b7ad8(this: *mut Self) {
        SequenceContainerOfImplBase_3606::internal_dtor_76b74(this as *mut SequenceContainerOfImplBase_3606);
    }
}

pub type SequenceContainerOfImpl_vector_Value_Domain_Value =
    SequenceContainerOfImpl<__Cr_vector_Value_e452e, Domain<Value>, list_CopyableAny, bool, __Cr_optional_15d95<bool>>;

impl rt::Destroy for SequenceContainerOfImpl_vector_Value_Domain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_Value_Domain_Value) {
        SequenceContainerOfImpl_vector_Value_Domain_Value::internal_dtor_8acea(this)
    }
}

impl SequenceContainerOfImpl_vector_Value_Domain_Value {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_Value_Domain_Val_bce2b(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_b9c3::internal_ctor_SequenceContainerOfImplBase_b9c3_ref_af810(
            this as *mut SequenceContainerOfImplBase_b9c3,
            p1 as *const SequenceContainerOfImplBase_b9c3,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_Value_Domain_Val_d6f69(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_b9c3::internal_ctor_SequenceContainerOfImplBase_b9c3_ref_974d0(
            this as *mut SequenceContainerOfImplBase_b9c3,
            p1 as *mut SequenceContainerOfImplBase_b9c3,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_Value(this: *mut Self, p1: *mut Domain<Value>) {
        SequenceContainerOfImplBase_b9c3::ctor_Domain_Value(this as *mut SequenceContainerOfImplBase_b9c3, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_8acea(this: *mut Self) {
        SequenceContainerOfImplBase_b9c3::internal_dtor_e52da(this as *mut SequenceContainerOfImplBase_b9c3);
    }
}

pub type SequenceContainerOfImpl_vector_i32_InRangeImpl_i32 = SequenceContainerOfImpl<
    vector_i32,
    InRangeImpl<i32>,
    vector_i32,
    ContainerDictionary<vector_i32>,
    optional_DictionaryEntry_vector_i32,
>;

impl rt::Destroy for SequenceContainerOfImpl_vector_i32_InRangeImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32) {
        SequenceContainerOfImpl_vector_i32_InRangeImpl_i32::internal_dtor_f301b(this)
    }
}

impl SequenceContainerOfImpl_vector_i32_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_i32_InRangeImpl__4156d(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_4cf3::internal_ctor_SequenceContainerOfImplBase_4cf3_ref_80aff(
            this as *mut SequenceContainerOfImplBase_4cf3,
            p1 as *const SequenceContainerOfImplBase_4cf3,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_i32_InRangeImpl__777b6(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_4cf3::internal_ctor_SequenceContainerOfImplBase_4cf3_ref_28e05(
            this as *mut SequenceContainerOfImplBase_4cf3,
            p1 as *mut SequenceContainerOfImplBase_4cf3,
        );
    }

    #[inline]
    pub unsafe fn ctor_InRangeImpl_i32(this: *mut Self, p1: *mut InRangeImpl<i32>) {
        SequenceContainerOfImplBase_4cf3::ctor_InRangeImpl_i32(this as *mut SequenceContainerOfImplBase_4cf3, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_f301b(this: *mut Self) {
        SequenceContainerOfImplBase_4cf3::internal_dtor_b7ace(this as *mut SequenceContainerOfImplBase_4cf3);
    }
}

pub type SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 = SequenceContainerOfImpl<
    vector_JsType,
    ArbitraryImpl<u8>,
    vector_JsType,
    ContainerDictionary<vector_JsType>,
    optional_DictionaryEntry_vector_u8,
>;

impl rt::Destroy for SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8) {
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_dtor_9e333(this)
    }
}

impl SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_f0125(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_d233::internal_ctor_SequenceContainerOfImplBase_d233_ref_83ae6(
            this as *mut SequenceContainerOfImplBase_d233,
            p1 as *const SequenceContainerOfImplBase_d233,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_2bbb5(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_d233::internal_ctor_SequenceContainerOfImplBase_d233_ref_1c039(
            this as *mut SequenceContainerOfImplBase_d233,
            p1 as *mut SequenceContainerOfImplBase_d233,
        );
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u8(this: *mut Self, p1: *mut ArbitraryImpl<u8>) {
        SequenceContainerOfImplBase_d233::ctor_ArbitraryImpl_u8(this as *mut SequenceContainerOfImplBase_d233, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_9e333(this: *mut Self) {
        SequenceContainerOfImplBase_d233::internal_dtor_016bb(this as *mut SequenceContainerOfImplBase_d233);
    }
}

pub type SequenceContainerOfImpl_vector_u8_7bbb = SequenceContainerOfImpl<
    vector_JsType,
    internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    list_tuple_i8,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl rt::Destroy for SequenceContainerOfImpl_vector_u8_7bbb {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u8_7bbb) {
        SequenceContainerOfImpl_vector_u8_7bbb::internal_dtor_85861(this)
    }
}

impl SequenceContainerOfImpl_vector_u8_7bbb {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_7bbb_ref_3bdf6(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_03ff::internal_ctor_SequenceContainerOfImplBase_03ff_ref_6ad78(
            this as *mut SequenceContainerOfImplBase_03ff,
            p1 as *const SequenceContainerOfImplBase_03ff,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_7bbb_ref_2ded2(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_03ff::internal_ctor_SequenceContainerOfImplBase_03ff_ref_f0a3a(
            this as *mut SequenceContainerOfImplBase_03ff,
            p1 as *mut SequenceContainerOfImplBase_03ff,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_130b3(
        this: *mut Self,
        p1: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    ) {
        SequenceContainerOfImplBase_03ff::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_0607c(
            this as *mut SequenceContainerOfImplBase_03ff,
            p1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_85861(this: *mut Self) {
        SequenceContainerOfImplBase_03ff::internal_dtor_ee5c2(this as *mut SequenceContainerOfImplBase_03ff);
    }
}

pub type SequenceContainerOfImpl_vector_u8_8317 =
    SequenceContainerOfImpl<vector_JsType, MapImpl_Lambda_06ff, list_ff33, bool, __Cr_optional_15d95<bool>>;

impl rt::Destroy for SequenceContainerOfImpl_vector_u8_8317 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u8_8317) {
        SequenceContainerOfImpl_vector_u8_8317::internal_dtor_ffdc3(this)
    }
}

impl SequenceContainerOfImpl_vector_u8_8317 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_8317_ref_21685(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_83d6::internal_ctor_SequenceContainerOfImplBase_83d6_ref_d51ff(
            this as *mut SequenceContainerOfImplBase_83d6,
            p1 as *const SequenceContainerOfImplBase_83d6,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_8317_ref_f304c(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_83d6::internal_ctor_SequenceContainerOfImplBase_83d6_ref_eb819(
            this as *mut SequenceContainerOfImplBase_83d6,
            p1 as *mut SequenceContainerOfImplBase_83d6,
        );
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_06ff(this: *mut Self, p1: *mut MapImpl_Lambda_06ff) {
        SequenceContainerOfImplBase_83d6::ctor_MapImpl_Lambda_06ff(this as *mut SequenceContainerOfImplBase_83d6, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_ffdc3(this: *mut Self) {
        SequenceContainerOfImplBase_83d6::internal_dtor_2be71(this as *mut SequenceContainerOfImplBase_83d6);
    }
}

pub type SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 = SequenceContainerOfImpl<
    vector_u16,
    ArbitraryImpl<u16>,
    vector_u16,
    ContainerDictionary<vector_u16>,
    optional_DictionaryEntry_vector_u16,
>;

impl rt::Destroy for SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16) {
        SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16::internal_dtor_1c3fd(this)
    }
}

impl SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_ArbitraryImp_b6304(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_311b::internal_ctor_SequenceContainerOfImplBase_311b_ref_f05f3(
            this as *mut SequenceContainerOfImplBase_311b,
            p1 as *const SequenceContainerOfImplBase_311b,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_ArbitraryImp_7b59b(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_311b::internal_ctor_SequenceContainerOfImplBase_311b_ref_b7fbe(
            this as *mut SequenceContainerOfImplBase_311b,
            p1 as *mut SequenceContainerOfImplBase_311b,
        );
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u16(this: *mut Self, p1: *mut ArbitraryImpl<u16>) {
        SequenceContainerOfImplBase_311b::ctor_ArbitraryImpl_u16(this as *mut SequenceContainerOfImplBase_311b, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_1c3fd(this: *mut Self) {
        SequenceContainerOfImplBase_311b::internal_dtor_8105f(this as *mut SequenceContainerOfImplBase_311b);
    }
}

pub type SequenceContainerOfImpl_vector_u16_fd77 = SequenceContainerOfImpl<
    vector_u16,
    internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    list_tuple_i8,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl rt::Destroy for SequenceContainerOfImpl_vector_u16_fd77 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u16_fd77) {
        SequenceContainerOfImpl_vector_u16_fd77::internal_dtor_d95c9(this)
    }
}

impl SequenceContainerOfImpl_vector_u16_fd77 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_fd77_ref_5e12a(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_5552::internal_ctor_SequenceContainerOfImplBase_5552_ref_917ef(
            this as *mut SequenceContainerOfImplBase_5552,
            p1 as *const SequenceContainerOfImplBase_5552,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_fd77_ref_f7284(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_5552::internal_ctor_SequenceContainerOfImplBase_5552_ref_b8b18(
            this as *mut SequenceContainerOfImplBase_5552,
            p1 as *mut SequenceContainerOfImplBase_5552,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_172d2(
        this: *mut Self,
        p1: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    ) {
        SequenceContainerOfImplBase_5552::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_64415(
            this as *mut SequenceContainerOfImplBase_5552,
            p1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_d95c9(this: *mut Self) {
        SequenceContainerOfImplBase_5552::internal_dtor_fc154(this as *mut SequenceContainerOfImplBase_5552);
    }
}

pub type SequenceContainerOfImpl_vector_u16_fa3a =
    SequenceContainerOfImpl<vector_u16, MapImpl_Lambda_3ac6, list_ff33, bool, __Cr_optional_15d95<bool>>;

impl rt::Destroy for SequenceContainerOfImpl_vector_u16_fa3a {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u16_fa3a) {
        SequenceContainerOfImpl_vector_u16_fa3a::internal_dtor_d3e3a(this)
    }
}

impl SequenceContainerOfImpl_vector_u16_fa3a {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_fa3a_ref_ec5f5(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_4f32::internal_ctor_SequenceContainerOfImplBase_4f32_ref_a323a(
            this as *mut SequenceContainerOfImplBase_4f32,
            p1 as *const SequenceContainerOfImplBase_4f32,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_fa3a_ref_c50e8(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_4f32::internal_ctor_SequenceContainerOfImplBase_4f32_ref_d4053(
            this as *mut SequenceContainerOfImplBase_4f32,
            p1 as *mut SequenceContainerOfImplBase_4f32,
        );
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_3ac6(this: *mut Self, p1: *mut MapImpl_Lambda_3ac6) {
        SequenceContainerOfImplBase_4f32::ctor_MapImpl_Lambda_3ac6(this as *mut SequenceContainerOfImplBase_4f32, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_d3e3a(this: *mut Self) {
        SequenceContainerOfImplBase_4f32::internal_dtor_2a792(this as *mut SequenceContainerOfImplBase_4f32);
    }
}

pub type SequenceContainerOfImpl_cccd = SequenceContainerOfImpl<
    vector_DriverActionSpec,
    AggregateOfImpl_DriverActionSpec_3f17,
    list_tuple_ElementOfImplCorpusType_u8,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl rt::Destroy for SequenceContainerOfImpl_cccd {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_cccd) {
        SequenceContainerOfImpl_cccd::internal_dtor_9c2d0(this)
    }
}

impl SequenceContainerOfImpl_cccd {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_cccd_ref_770d9(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_9174::internal_ctor_SequenceContainerOfImplBase_9174_ref_eb054(
            this as *mut SequenceContainerOfImplBase_9174,
            p1 as *const SequenceContainerOfImplBase_9174,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_cccd_ref_939a1(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_9174::internal_ctor_SequenceContainerOfImplBase_9174_ref_0c331(
            this as *mut SequenceContainerOfImplBase_9174,
            p1 as *mut SequenceContainerOfImplBase_9174,
        );
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_DriverActionSpec_3f17(
        this: *mut Self,
        p1: *mut AggregateOfImpl_DriverActionSpec_3f17,
    ) {
        SequenceContainerOfImplBase_9174::ctor_AggregateOfImpl_DriverActionSpec_3f17(
            this as *mut SequenceContainerOfImplBase_9174,
            p1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_9c2d0(this: *mut Self) {
        SequenceContainerOfImplBase_9174::internal_dtor_c6c4e(this as *mut SequenceContainerOfImplBase_9174);
    }
}

pub type SequenceContainerOfImpl_vector_EdgeSpec_0b25 = SequenceContainerOfImpl<
    vector_EdgeSpec,
    AggregateOfImpl_EdgeSpec_1_4dbe,
    list_tuple_u8_ElementOfImplCorpusType,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl rt::Destroy for SequenceContainerOfImpl_vector_EdgeSpec_0b25 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25) {
        SequenceContainerOfImpl_vector_EdgeSpec_0b25::internal_dtor_31d57(this)
    }
}

impl SequenceContainerOfImpl_vector_EdgeSpec_0b25 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_EdgeSpec_0b25_re_143be(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_4045::internal_ctor_SequenceContainerOfImplBase_4045_ref_5f373(
            this as *mut SequenceContainerOfImplBase_4045,
            p1 as *const SequenceContainerOfImplBase_4045,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_EdgeSpec_0b25_re_971c6(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_4045::internal_ctor_SequenceContainerOfImplBase_4045_ref_5a476(
            this as *mut SequenceContainerOfImplBase_4045,
            p1 as *mut SequenceContainerOfImplBase_4045,
        );
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_EdgeSpec_1_4dbe(this: *mut Self, p1: *mut AggregateOfImpl_EdgeSpec_1_4dbe) {
        SequenceContainerOfImplBase_4045::ctor_AggregateOfImpl_EdgeSpec_1_4dbe(
            this as *mut SequenceContainerOfImplBase_4045,
            p1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_31d57(this: *mut Self) {
        SequenceContainerOfImplBase_4045::internal_dtor_351cd(this as *mut SequenceContainerOfImplBase_4045);
    }
}

pub type SequenceContainerOfImpl_4edc = SequenceContainerOfImpl<
    vector_SourceModuleSpec,
    AggregateOfImpl_SourceModuleSpec_d111,
    list_6dd3,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl rt::Destroy for SequenceContainerOfImpl_4edc {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_4edc) {
        SequenceContainerOfImpl_4edc::internal_dtor_fc7c2(this)
    }
}

impl SequenceContainerOfImpl_4edc {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_4edc_ref_7dc9f(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_8cc0::internal_ctor_SequenceContainerOfImplBase_8cc0_ref_1c652(
            this as *mut SequenceContainerOfImplBase_8cc0,
            p1 as *const SequenceContainerOfImplBase_8cc0,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_4edc_ref_c61fb(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_8cc0::internal_ctor_SequenceContainerOfImplBase_8cc0_ref_6ba17(
            this as *mut SequenceContainerOfImplBase_8cc0,
            p1 as *mut SequenceContainerOfImplBase_8cc0,
        );
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_SourceModuleSpec_d111(
        this: *mut Self,
        p1: *mut AggregateOfImpl_SourceModuleSpec_d111,
    ) {
        SequenceContainerOfImplBase_8cc0::ctor_AggregateOfImpl_SourceModuleSpec_d111(
            this as *mut SequenceContainerOfImplBase_8cc0,
            p1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_fc7c2(this: *mut Self) {
        SequenceContainerOfImplBase_8cc0::internal_dtor_1aeb6(this as *mut SequenceContainerOfImplBase_8cc0);
    }
}

pub type SequenceContainerOfImpl_vector_StmtSpec_3667 = SequenceContainerOfImpl<
    vector_StmtSpec,
    AggregateOfImpl_StmtSpec_1_041e,
    list_db77,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl rt::Destroy for SequenceContainerOfImpl_vector_StmtSpec_3667 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_StmtSpec_3667) {
        SequenceContainerOfImpl_vector_StmtSpec_3667::internal_dtor_683bf(this)
    }
}

impl SequenceContainerOfImpl_vector_StmtSpec_3667 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_StmtSpec_3667_re_f23d2(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_3e66::internal_ctor_SequenceContainerOfImplBase_3e66_ref_440c3(
            this as *mut SequenceContainerOfImplBase_3e66,
            p1 as *const SequenceContainerOfImplBase_3e66,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_StmtSpec_3667_re_91110(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_3e66::internal_ctor_SequenceContainerOfImplBase_3e66_ref_0a01d(
            this as *mut SequenceContainerOfImplBase_3e66,
            p1 as *mut SequenceContainerOfImplBase_3e66,
        );
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_StmtSpec_1_041e(this: *mut Self, p1: *mut AggregateOfImpl_StmtSpec_1_041e) {
        SequenceContainerOfImplBase_3e66::ctor_AggregateOfImpl_StmtSpec_1_041e(
            this as *mut SequenceContainerOfImplBase_3e66,
            p1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_683bf(this: *mut Self) {
        SequenceContainerOfImplBase_3e66::internal_dtor_b410c(this as *mut SequenceContainerOfImplBase_3e66);
    }
}

pub type SequenceContainerOfImpl_0fef = SequenceContainerOfImpl<
    vector_JsType,
    ElementOfImpl_SyntheticModuleKind,
    list_ElementOfImplCorpusType,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl rt::Destroy for SequenceContainerOfImpl_0fef {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_0fef) {
        SequenceContainerOfImpl_0fef::internal_dtor_30cb4(this)
    }
}

impl SequenceContainerOfImpl_0fef {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_0fef_ref_58f32(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_af01::internal_ctor_SequenceContainerOfImplBase_af01_ref_3eba1(
            this as *mut SequenceContainerOfImplBase_af01,
            p1 as *const SequenceContainerOfImplBase_af01,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_0fef_ref_9ac2b(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_af01::internal_ctor_SequenceContainerOfImplBase_af01_ref_c37e2(
            this as *mut SequenceContainerOfImplBase_af01,
            p1 as *mut SequenceContainerOfImplBase_af01,
        );
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_SyntheticModuleKind(this: *mut Self, p1: *mut ElementOfImpl_SyntheticModuleKind) {
        SequenceContainerOfImplBase_af01::ctor_ElementOfImpl_SyntheticModuleKind(
            this as *mut SequenceContainerOfImplBase_af01,
            p1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_30cb4(this: *mut Self) {
        SequenceContainerOfImplBase_af01::internal_dtor_bcf3e(this as *mut SequenceContainerOfImplBase_af01);
    }
}

pub type SequenceContainerOfImpl_a678 =
    SequenceContainerOfImpl<vector_FuzzBinopOp, Domain<FuzzBinopOp>, list_CopyableAny, bool, __Cr_optional_15d95<bool>>;

impl rt::Destroy for SequenceContainerOfImpl_a678 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_a678) {
        SequenceContainerOfImpl_a678::internal_dtor_48bdf(this)
    }
}

impl SequenceContainerOfImpl_a678 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_a678_ref_e4717(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_9b5e::internal_ctor_SequenceContainerOfImplBase_9b5e_ref_5afbe(
            this as *mut SequenceContainerOfImplBase_9b5e,
            p1 as *const SequenceContainerOfImplBase_9b5e,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_a678_ref_67e65(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_9b5e::internal_ctor_SequenceContainerOfImplBase_9b5e_ref_fdfeb(
            this as *mut SequenceContainerOfImplBase_9b5e,
            p1 as *mut SequenceContainerOfImplBase_9b5e,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_FuzzBinopOp(this: *mut Self, p1: *mut Domain<FuzzBinopOp>) {
        SequenceContainerOfImplBase_9b5e::ctor_Domain_FuzzBinopOp(this as *mut SequenceContainerOfImplBase_9b5e, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_48bdf(this: *mut Self) {
        SequenceContainerOfImplBase_9b5e::internal_dtor_30611(this as *mut SequenceContainerOfImplBase_9b5e);
    }
}

pub type SequenceContainerOfImpl_vector_FieldType_ad7d = SequenceContainerOfImpl<
    vector_FieldType,
    AggregateOfImpl_FieldType_1_661c,
    list_c801,
    bool,
    __Cr_optional_15d95<bool>,
>;

impl rt::Destroy for SequenceContainerOfImpl_vector_FieldType_ad7d {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_FieldType_ad7d) {
        SequenceContainerOfImpl_vector_FieldType_ad7d::internal_dtor_5aefb(this)
    }
}

impl SequenceContainerOfImpl_vector_FieldType_ad7d {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_FieldType_ad7d_r_24cf2(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_b436::internal_ctor_SequenceContainerOfImplBase_b436_ref_3facc(
            this as *mut SequenceContainerOfImplBase_b436,
            p1 as *const SequenceContainerOfImplBase_b436,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_FieldType_ad7d_r_af885(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_b436::internal_ctor_SequenceContainerOfImplBase_b436_ref_07d2f(
            this as *mut SequenceContainerOfImplBase_b436,
            p1 as *mut SequenceContainerOfImplBase_b436,
        );
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_FieldType_1_661c(this: *mut Self, p1: *mut AggregateOfImpl_FieldType_1_661c) {
        SequenceContainerOfImplBase_b436::ctor_AggregateOfImpl_FieldType_1_661c(
            this as *mut SequenceContainerOfImplBase_b436,
            p1,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_5aefb(this: *mut Self) {
        SequenceContainerOfImplBase_b436::internal_dtor_e329d(this as *mut SequenceContainerOfImplBase_b436);
    }
}

pub type SequenceContainerOfImpl_vector_Module_Domain_Module =
    SequenceContainerOfImpl<vector_Module, Domain<Module>, list_CopyableAny, bool, __Cr_optional_15d95<bool>>;

impl rt::Destroy for SequenceContainerOfImpl_vector_Module_Domain_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_Module_Domain_Module) {
        SequenceContainerOfImpl_vector_Module_Domain_Module::internal_dtor_ac681(this)
    }
}

impl SequenceContainerOfImpl_vector_Module_Domain_Module {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_Module_Domain_Mo_f1715(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_a286::internal_ctor_SequenceContainerOfImplBase_a286_ref_62ce6(
            this as *mut SequenceContainerOfImplBase_a286,
            p1 as *const SequenceContainerOfImplBase_a286,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_Module_Domain_Mo_7a06f(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_a286::internal_ctor_SequenceContainerOfImplBase_a286_ref_00c93(
            this as *mut SequenceContainerOfImplBase_a286,
            p1 as *mut SequenceContainerOfImplBase_a286,
        );
    }

    #[inline]
    pub unsafe fn ctor_Domain_Module(this: *mut Self, p1: *mut Domain<Module>) {
        SequenceContainerOfImplBase_a286::ctor_Domain_Module(this as *mut SequenceContainerOfImplBase_a286, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_ac681(this: *mut Self) {
        SequenceContainerOfImplBase_a286::internal_dtor_0d730(this as *mut SequenceContainerOfImplBase_a286);
    }
}

pub type SequenceContainerOfImpl_6df2 =
    SequenceContainerOfImpl<vector_RecursionGroup, OneOfImpl_8399, list_24c3, bool, __Cr_optional_15d95<bool>>;

impl rt::Destroy for SequenceContainerOfImpl_6df2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_6df2) {
        SequenceContainerOfImpl_6df2::internal_dtor_90808(this)
    }
}

impl SequenceContainerOfImpl_6df2 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_6df2_ref_c6ef4(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_8242::internal_ctor_SequenceContainerOfImplBase_8242_ref_80efc(
            this as *mut SequenceContainerOfImplBase_8242,
            p1 as *const SequenceContainerOfImplBase_8242,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_6df2_ref_e9c87(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_8242::internal_ctor_SequenceContainerOfImplBase_8242_ref_e70e3(
            this as *mut SequenceContainerOfImplBase_8242,
            p1 as *mut SequenceContainerOfImplBase_8242,
        );
    }

    #[inline]
    pub unsafe fn ctor_OneOfImpl_8399(this: *mut Self, p1: *mut OneOfImpl_8399) {
        SequenceContainerOfImplBase_8242::ctor_OneOfImpl_8399(this as *mut SequenceContainerOfImplBase_8242, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_90808(this: *mut Self) {
        SequenceContainerOfImplBase_8242::internal_dtor_da148(this as *mut SequenceContainerOfImplBase_8242);
    }
}

pub type SequenceContainerOfImpl_vector_SubType_db79 =
    SequenceContainerOfImpl<vector_SubType, MapImpl_Lambda_4042, list_c7b7, bool, __Cr_optional_15d95<bool>>;

impl rt::Destroy for SequenceContainerOfImpl_vector_SubType_db79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_SubType_db79) {
        SequenceContainerOfImpl_vector_SubType_db79::internal_dtor_7717f(this)
    }
}

impl SequenceContainerOfImpl_vector_SubType_db79 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_SubType_db79_ref_548e4(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_a70e::internal_ctor_SequenceContainerOfImplBase_a70e_ref_6078f(
            this as *mut SequenceContainerOfImplBase_a70e,
            p1 as *const SequenceContainerOfImplBase_a70e,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_SubType_db79_ref_2f364(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_a70e::internal_ctor_SequenceContainerOfImplBase_a70e_ref_c32ec(
            this as *mut SequenceContainerOfImplBase_a70e,
            p1 as *mut SequenceContainerOfImplBase_a70e,
        );
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_4042(this: *mut Self, p1: *mut MapImpl_Lambda_4042) {
        SequenceContainerOfImplBase_a70e::ctor_MapImpl_Lambda_4042(this as *mut SequenceContainerOfImplBase_a70e, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_7717f(this: *mut Self) {
        SequenceContainerOfImplBase_a70e::internal_dtor_85367(this as *mut SequenceContainerOfImplBase_a70e);
    }
}

pub type SequenceContainerOfImpl_vector_ValType_dc8a =
    SequenceContainerOfImpl<vector_ValType, MapImpl_Lambda_5faa, list_98dd, bool, __Cr_optional_15d95<bool>>;

impl rt::Destroy for SequenceContainerOfImpl_vector_ValType_dc8a {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_ValType_dc8a) {
        SequenceContainerOfImpl_vector_ValType_dc8a::internal_dtor_aff7e(this)
    }
}

impl SequenceContainerOfImpl_vector_ValType_dc8a {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_47469(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_f4b8::internal_ctor_SequenceContainerOfImplBase_f4b8_ref_212cc(
            this as *mut SequenceContainerOfImplBase_f4b8,
            p1 as *const SequenceContainerOfImplBase_f4b8,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_37cd0(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_f4b8::internal_ctor_SequenceContainerOfImplBase_f4b8_ref_bd1d4(
            this as *mut SequenceContainerOfImplBase_f4b8,
            p1 as *mut SequenceContainerOfImplBase_f4b8,
        );
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_5faa(this: *mut Self, p1: *mut MapImpl_Lambda_5faa) {
        SequenceContainerOfImplBase_f4b8::ctor_MapImpl_Lambda_5faa(this as *mut SequenceContainerOfImplBase_f4b8, p1);
    }

    #[inline]
    pub unsafe fn internal_dtor_aff7e(this: *mut Self) {
        SequenceContainerOfImplBase_f4b8::internal_dtor_4f1d4(this as *mut SequenceContainerOfImplBase_f4b8);
    }
}
