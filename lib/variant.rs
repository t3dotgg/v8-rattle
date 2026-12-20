// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/variant

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_local_handle::Local;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::__functional::operations::{__Cr_equal_to_ba65a, not_equal_to};
use crate::lib::__fwd::variant::variant_npos;
use crate::lib::__memory::allocation_guard::__allocation_guard;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_in_place_index_t_0_ref_T_43_cb09f, __Cr___construct_at_T_in_place_index_t_1_ref_T_43_d0a7d,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate,
    unique_ptr_ParsedDateTime, unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime,
    unique_ptr_PlainMonthDay, unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_Provider,
    unique_ptr_ZonedDateTime,
};
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_T_88_4e449, __Cr___invoke_Lambda_ref_T_88_c0d25, __invoke___convert_to_bool_equal_to_ref,
    __invoke___value_visitor___convert_to_bool_equal_to_ref,
};
use crate::lib::__utility::in_place::{in_place, in_place_index_t, in_place_t};
use crate::lib::__utility::pair::pair;
use crate::lib::__variant::monostate::monostate;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType, vector__ConstructTransaction, vector_u16};
use crate::lib::list::{__Cr_list_f801f, __list_node, list_tuple_i8};
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::temporal_rs_TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err_,
Ok_};
use crate::lib::tuple::__Cr_tuple_39ed7;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::js_operator::{hash_value_Lambda, op_shl_Lambda};
use crate::src::compiler::js_type_hint_lowering::JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda;
use crate::src::compiler::turboshaft::index::{FloatWithBits, OpIndex, V, Word, WordWithBits};
use crate::src::compiler::turboshaft::operation_matcher::{
    OptionMatch_Wildcard, ValueMatch_Wildcard, ValueMatch_Word_0_Wildcard,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_768fc,
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_7edd4,
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_a67e8, __invoke_1f66, __invoke_Lambda_0642,
    __invoke_Lambda_124f, __invoke_Lambda_764b, __invoke_Lambda_85ed, __invoke_Lambda_9975, __invoke_Lambda_9c53,
    __invoke_Lambda_BinaryOperationHint_ref, __invoke_Lambda_CompareOperationHint_ref,
    __invoke_Lambda___alt_0_Ok__string_ref, __invoke_Lambda_afae, __invoke_Lambda_b927, __invoke_Lambda_c04e,
    __invoke_Lambda_c81c, __invoke_Lambda_c9f1, __invoke_Lambda_cb09, __invoke_Lambda_dcd6, __invoke_d52c,
};
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::logging::counters::{
    DelayedCounterUpdates_HistogramUpdate, DelayedCounterUpdates_StatsCounterUpdate,
    DelayedCounterUpdates_TimedHistogramUpdate,
};
use crate::src::objects::type_hints::{
    BinaryOperationHint, CompareOperationHint, binary_operation_hint, compare_operation_hint,
};
use crate::src::wasm::value_type::{GenericKind, ValueKind};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_in_place_index_t_0_ref_ElementOfImplCorpusTyp_92a97,
    __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_52215,
    __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_ed6f3,
    __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_27011,
    __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_80c23,
    __Cr___construct_at_T_in_place_index_t_3_ref_T_43_28e39, __Cr___construct_at_T_in_place_index_t_3_ref_T_43_97085,
    __Cr___construct_at___union_1_0_monostate_3ca4_ptr_in_place_index_t_4950d,
    __Cr___construct_at___union_1_0_monostate_3ca4_ptr_in_place_index_t_bce7f,
    __Cr___construct_at___union_1_0_monostate_3ca4_ptr_in_place_index_t_d31b3,
    __construct_at___union_1_0_monostate_959e_ptr,
};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::{__Cr_vector_Edge_d92ad, vector_ASTNode, vector_IRObject};
#[cfg(feature = "unittests")]
use crate::lib::list::{list_CopyableAny, list_c801, list_ff33, list_tuple_string_CopyableAny};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{tuple_4b37, tuple_7018, tuple_7caf, tuple_cefd, tuple_f893};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__utility::in_place::in_place_index_4;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{
    __base_1_monostate_a896, __ctor_9bd8___generic_construct_0fa4_Lambda, __ctor_9bd8___generic_construct_38be_Lambda,
    __impl_5f4a, __traits_monostate_usize_26d2, __union_1_0_88a5, __union_1_0_CopyableAny_8e33,
    __union_1_0_monostate_3ca4, variant_09ab, variant_1f78, variant_NumType_RefType, variant_monostate_usize_0d8c,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{ArrayType, FunctionType, NumType, RefType, StructType};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;

/// Light N-dimensional array of function pointers. Used in place of std::array to avoid
/// adding a dependency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __farray<_Tp, const _Size: usize> {
    pub __buf_: [_Tp; _Size],
}

pub type __Cr___farray_fn_2_6a247 = __farray<
    Option<
        unsafe fn(
            *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
            *const __base_1_i32_string,
            *const __base_1_i32_string,
        ) -> bool,
    >,
    2,
>;

pub type __Cr___farray_fn_3_56c67 = __farray<
    Option<
        unsafe fn(
            *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
            *const __base_0_monostate_f173,
            *const __base_0_monostate_f173,
        ) -> bool,
    >,
    3,
>;

pub type __Cr___farray_fn_2_a8916 = __farray<
    Option<
        unsafe fn(
            *mut __variant___value_visitor<__convert_to_bool<not_equal_to>>,
            *const __base_1_i32_string,
            *const __base_1_i32_string,
        ) -> bool,
    >,
    2,
>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_4_e2eea = __farray<
    Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_CopyableAny_2370>, *mut __base_1_CopyableAny_c312)>,
    4,
>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_df8d5 = __farray<
    Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_CopyableAny_afc7>, *mut __base_1_CopyableAny_5146)>,
    3,
>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_4_4c57a =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_4550>, *mut __base_1_49a7)>, 4>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_4_5c892 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_7b04>, *mut __base_1_9e50)>, 4>;

pub type __Cr___farray_fn_2_92062 =
    __farray<Option<unsafe fn(*mut __dtor___traits_i32_string_1___destroy_Lambda, *mut __base_1_i32_string)>, 2>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_b1583 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_monostate_25bd>, *mut __base_1_monostate_dce1)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_5_d1dfe = __farray<
    Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_monostate_usize_26d2>, *mut __base_1_monostate_a896)>,
    5,
>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_b4c5c =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_e027>, *mut __base_1_2ded)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_2_b0dc8 =
    __farray<Option<unsafe fn(*mut __dtor_7f1e___destroy_Lambda, *mut __base_1_9fc3)>, 2>;

pub type __Cr___farray_fn_2_132ec = __farray<
    Option<
        unsafe fn(
            *mut __dtor___destroy_Lambda<__traits_Ok__string_Err__TemporalError>,
            *mut __base_1_Ok__string_Err__TemporalError,
        ),
    >,
    2,
>;

pub type __Cr___farray_fn_2_e7153 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_93c5>, *mut __base_1_35f7)>, 2>;

pub type __Cr___farray_fn_2_5a2ba =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_b1dd>, *mut __base_1_a0c7)>, 2>;

pub type __Cr___farray_fn_2_ba7f4 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_35c4>, *mut __base_1_6b92)>, 2>;

pub type __Cr___farray_fn_2_499a3 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_a032>, *mut __base_1_ffd6)>, 2>;

pub type __Cr___farray_fn_2_bfe84 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_271a>, *mut __base_1_3fdb)>, 2>;

pub type __Cr___farray_fn_2_326ac =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_5836>, *mut __base_1_09c9)>, 2>;

pub type __Cr___farray_fn_2_79d45 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_75ce>, *mut __base_1_c10e)>, 2>;

pub type __Cr___farray_fn_2_74d38 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_d2d6>, *mut __base_1_d2eb)>, 2>;

pub type __Cr___farray_fn_2_a7292 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_83c0>, *mut __base_1_bf79)>, 2>;

pub type __Cr___farray_fn_2_22a14 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_2af9>, *mut __base_1_bb6b)>, 2>;

pub type __Cr___farray_fn_2_ff6e6 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_6db2>, *mut __base_1_022d)>, 2>;

pub type __Cr___farray_fn_2_2b30f =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_96c0>, *mut __base_1_556e)>, 2>;

pub type __Cr___farray_fn_2_4b293 =
    __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_72b8>, *mut __base_1_5b56)>, 2>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_4dbe2 = __farray<
    Option<unsafe fn(*mut __dtor___destroy_Lambda<__traits_FunctionType_17e1>, *mut __base_1_FunctionType_a40a)>,
    3,
>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_4_de1dc =
    __farray<Option<unsafe fn(*mut __ctor_7157___generic_construct_05c6_Lambda, *const __base_1_CopyableAny_c312)>, 4>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_a8f36 =
    __farray<Option<unsafe fn(*mut __ctor_5be1___generic_construct_7c08_Lambda, *const __base_1_CopyableAny_5146)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_4_bb9ee =
    __farray<Option<unsafe fn(*mut __ctor_d71c___generic_construct_c408_Lambda, *const __base_1_49a7)>, 4>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_4_7be99 =
    __farray<Option<unsafe fn(*mut __ctor_9966___generic_construct_15e9_Lambda, *const __base_1_9e50)>, 4>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_2d0cd =
    __farray<Option<unsafe fn(*mut __ctor_aca6___generic_construct_9479_Lambda, *const __base_1_monostate_dce1)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_5_2eacb =
    __farray<Option<unsafe fn(*mut __ctor_fefc___generic_construct_9641_Lambda, *const __base_1_monostate_a896)>, 5>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_d6db3 =
    __farray<Option<unsafe fn(*mut __ctor_659e___generic_construct_db0e_Lambda, *const __base_1_2ded)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_2_929a3 =
    __farray<Option<unsafe fn(*mut __ctor_9bd8___generic_construct_38be_Lambda, *const __base_1_9fc3)>, 2>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_e223c =
    __farray<Option<unsafe fn(*mut __ctor_c3ab___generic_construct_f304_Lambda, *const __base_1_FunctionType_a40a)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_4_24f1f =
    __farray<Option<unsafe fn(*mut __ctor_7157___generic_construct_bcd9_Lambda, *mut __base_1_CopyableAny_c312)>, 4>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_ff923 =
    __farray<Option<unsafe fn(*mut __ctor_5be1___generic_construct_2e81_Lambda, *mut __base_1_CopyableAny_5146)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_4_be02c =
    __farray<Option<unsafe fn(*mut __ctor_d71c___generic_construct_ea7e_Lambda, *mut __base_1_49a7)>, 4>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_4_a2481 =
    __farray<Option<unsafe fn(*mut __ctor_9966___generic_construct_f2bf_Lambda, *mut __base_1_9e50)>, 4>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_a5579 =
    __farray<Option<unsafe fn(*mut __ctor_aca6___generic_construct_1a17_Lambda, *mut __base_1_monostate_dce1)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_5_3b970 =
    __farray<Option<unsafe fn(*mut __ctor_fefc___generic_construct_30a9_Lambda, *mut __base_1_monostate_a896)>, 5>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_f07a3 =
    __farray<Option<unsafe fn(*mut __ctor_659e___generic_construct_e9f4_Lambda, *mut __base_1_2ded)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_2_b1117 =
    __farray<Option<unsafe fn(*mut __ctor_9bd8___generic_construct_0fa4_Lambda, *mut __base_1_9fc3)>, 2>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_41682 =
    __farray<Option<unsafe fn(*mut __ctor_c3ab___generic_construct_7013_Lambda, *mut __base_1_FunctionType_a40a)>, 3>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_a33bd = __farray<
    Option<
        unsafe fn(
            *mut __assignment_a117___generic_assign_5ec1_Lambda,
            *mut __base_1_monostate_dce1,
            *const __base_1_monostate_dce1,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_309c6 = __farray<
    Option<
        unsafe fn(
            *mut __assignment_a117___generic_assign_d70a_Lambda,
            *mut __base_1_monostate_dce1,
            *mut __base_1_monostate_dce1,
        ),
    >,
    3,
>;

#[cfg(feature = "unittests")]
pub type __Cr___farray_fn_3_c67c0 = __farray<
    Option<
        unsafe fn(
            *mut __assignment_5254___generic_assign_dbd6_Lambda,
            *mut __base_1_FunctionType_a40a,
            *mut __base_1_FunctionType_a40a,
        ),
    >,
    3,
>;

impl<T: Copy, const _Size: usize> __farray<Option<T>, _Size> {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const Option<T> {
        (&raw const (*this).__buf_ as *const Option<T>).add(__n)
    }
}

#[inline]
pub unsafe fn __throw_bad_variant_access(__msg: *const i8) -> ! {
    __libcpp_verbose_abort_87ddb(c"bad_variant_access was thrown in -fno-exceptions mode: %s".as_ptr(), __msg)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __valueless_t {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___traits_1b87b<_Types0, _Types1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___traits_3951b<_Types0, _Types1, _Types2, _Types3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[cfg(feature = "unittests")]
pub type __traits_CopyableAny_2370 =
    __variant_detail___traits_3951b<CopyableAny, CopyableAny, CopyableAny, CopyableAny>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___traits_205bf<_Types0, _Types1, _Types2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type __traits_CopyableAny_afc7 = __variant_detail___traits_205bf<
    CopyableAny,
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __traits_296e = __variant_detail___traits_205bf<ElementOfImplCorpusType, ElementOfImplCorpusType, tuple_cefd>;

#[cfg(feature = "unittests")]
pub type __traits_4550 =
    __variant_detail___traits_3951b<ElementOfImplCorpusType, list_ff33, list_tuple_i8, vector_JsType>;

#[cfg(feature = "unittests")]
pub type __traits_7b04 = __variant_detail___traits_3951b<ElementOfImplCorpusType, list_ff33, list_tuple_i8, vector_u16>;

pub type __traits_i32_pair_Register_ValueKind = __variant_detail___traits_1b87b<i32, pair<Register, ValueKind>>;

#[cfg(feature = "unittests")]
pub type __traits_monostate_25bd = __variant_detail___traits_205bf<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode>;

pub type __traits_monostate_4db2 =
    __variant_detail___traits_205bf<monostate, CompareOperationHint, BinaryOperationHint>;

#[cfg(feature = "unittests")]
pub type __traits_668c = __variant_detail___traits_1b87b<__Cr_tuple_39ed7<usize>, tuple_7caf>;

#[cfg(feature = "unittests")]
pub type __traits_e027 =
    __variant_detail___traits_205bf<tuple_4b37, __Cr_tuple_39ed7<list_c801>, __Cr_tuple_39ed7<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type __traits_4b88 =
    __variant_detail___traits_1b87b<__Cr_tuple_39ed7<variant_09ab>, __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

pub type __traits_Ok__bool_Err__TemporalError =
    __variant_detail___traits_1b87b<Ok_<bool>, Err_<temporal_rs_TemporalError>>;

pub type __traits_Ok__f64_Err__TemporalError =
    __variant_detail___traits_1b87b<Ok_<f64>, Err_<temporal_rs_TemporalError>>;

pub type __traits_Ok__isize_Err__TemporalError =
    __variant_detail___traits_1b87b<Ok_<isize>, Err_<temporal_rs_TemporalError>>;

pub type __traits_Ok__i8_Err__TemporalError = __variant_detail___traits_1b87b<Ok_<i8>, Err_<temporal_rs_TemporalError>>;

pub type __traits_Ok__string_Err__TemporalError =
    __variant_detail___traits_1b87b<Ok_<string>, Err_<temporal_rs_TemporalError>>;

pub type __traits_93c5 = __variant_detail___traits_1b87b<Ok_<unique_ptr_Duration>, Err_<temporal_rs_TemporalError>>;

pub type __traits_b1dd = __variant_detail___traits_1b87b<Ok_<unique_ptr_Instant>, Err_<temporal_rs_TemporalError>>;

pub type __traits_35c4 = __variant_detail___traits_1b87b<Ok_<unique_ptr_ParsedDate>, Err_<temporal_rs_TemporalError>>;

pub type __traits_a032 =
    __variant_detail___traits_1b87b<Ok_<unique_ptr_ParsedDateTime>, Err_<temporal_rs_TemporalError>>;

pub type __traits_271a =
    __variant_detail___traits_1b87b<Ok_<unique_ptr_ParsedZonedDateTime>, Err_<temporal_rs_TemporalError>>;

pub type __traits_5836 = __variant_detail___traits_1b87b<Ok_<unique_ptr_PlainDate>, Err_<temporal_rs_TemporalError>>;

pub type __traits_75ce =
    __variant_detail___traits_1b87b<Ok_<unique_ptr_PlainDateTime>, Err_<temporal_rs_TemporalError>>;

pub type __traits_d2d6 =
    __variant_detail___traits_1b87b<Ok_<unique_ptr_PlainMonthDay>, Err_<temporal_rs_TemporalError>>;

pub type __traits_83c0 = __variant_detail___traits_1b87b<Ok_<unique_ptr_PlainTime>, Err_<temporal_rs_TemporalError>>;

pub type __traits_2af9 =
    __variant_detail___traits_1b87b<Ok_<unique_ptr_PlainYearMonth>, Err_<temporal_rs_TemporalError>>;

pub type __traits_6db2 = __variant_detail___traits_1b87b<Ok_<unique_ptr_Provider>, Err_<monostate>>;

pub type __traits_96c0 =
    __variant_detail___traits_1b87b<Ok_<unique_ptr_ZonedDateTime>, Err_<temporal_rs_TemporalError>>;

pub type __traits_72b8 =
    __variant_detail___traits_1b87b<Ok_<temporal_rs_OwnedRelativeTo>, Err_<temporal_rs_TemporalError>>;

pub type __traits_Ok__TimeZone_Err__TemporalError =
    __variant_detail___traits_1b87b<Ok_<temporal_rs_TimeZone>, Err_<temporal_rs_TemporalError>>;

pub type __traits_2144 = __variant_detail___traits_1b87b<Local<WasmModuleObject>, Local<Value>>;

pub type __traits_HistogramUpdate_84f8 = __variant_detail___traits_205bf<
    DelayedCounterUpdates_HistogramUpdate,
    DelayedCounterUpdates_TimedHistogramUpdate,
    DelayedCounterUpdates_StatsCounterUpdate,
>;

pub type __traits_PageIterator_LargePageIterator = __variant_detail___traits_1b87b<
    PageIteratorImpl<NormalPage, *mut NormalPage>,
    PageIteratorImpl<LargePage, *mut LargePage>,
>;

pub type __traits_Wildcard_8b43 = __variant_detail___traits_205bf<OptionMatch_Wildcard<u8>, u8, *mut u8>;

pub type __traits_Wildcard_47cc = __variant_detail___traits_205bf<
    OptionMatch_Wildcard<RegisterRepresentation>,
    RegisterRepresentation,
    *mut RegisterRepresentation,
>;

pub type __traits_Wildcard_4a44 = __variant_detail___traits_205bf<
    OptionMatch_Wildcard<WordRepresentation>,
    WordRepresentation,
    *mut WordRepresentation,
>;

pub type __traits_Wildcard_OpIndex_OpIndex_ptr_f32 =
    __variant_detail___traits_3951b<ValueMatch_Wildcard<FloatWithBits<32>>, OpIndex, *mut OpIndex, f32>;

pub type __traits_Wildcard_OpIndex_OpIndex_ptr =
    __variant_detail___traits_205bf<ValueMatch_Word_0_Wildcard, OpIndex, *mut OpIndex>;

pub type __traits_Wildcard_OpIndex_OpIndex_ptr_u32 =
    __variant_detail___traits_3951b<ValueMatch_Wildcard<WordWithBits<32>>, OpIndex, *mut OpIndex, u32>;

pub type __traits_Wildcard_OpIndex_391a =
    __variant_detail___traits_3951b<ValueMatch_Wildcard<WordWithBits<64>>, OpIndex, *mut OpIndex, usize>;

#[cfg(feature = "unittests")]
pub type __traits_FunctionType_17e1 = __variant_detail___traits_205bf<FunctionType, StructType, ArrayType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __access___union {
    pub _empty: u8,
}

impl __access___union {
    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_7310b<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *const __variant_detail___union_5e2bd<N, T, U, V, M, K, L>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_8b569<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        __v: *const __variant_detail___union_d70fb<N, T, U, __Cr_vector_a38e9<V, allocator<V>>, W>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, usize> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_8b5db<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *const __variant_detail___union_12629<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_0563b<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *const __variant_detail___union_8360d<N, T, U, __variant_detail___union_79a2d<M, U, K>>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_e9de9<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        __v: *const __variant_detail___union_c1de9<N, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_99719<const N: usize, T: Copy, const M: usize>(
        __v: *const __variant_detail___union_79a2d<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_72c05<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *const __variant_detail___union_ee079<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_cfadd<T: Copy, U: Copy, V: Copy, W: Copy>(
        __v: *const __variant_detail___union_7b3af<0, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_366a5<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *const __variant_detail___union_39f7b<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_04cbf<const N: usize, T: Copy, const M: usize>(
        __v: *const __variant_detail___union_185af<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *const __alt<N, T> {
        &raw const (*__v).__head
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_b6b75(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, CopyableAny> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_968cf<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *mut __variant_detail___union_5e2bd<N, T, U, V, M, K, L>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_62727<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        __v: *mut __variant_detail___union_d70fb<N, T, U, __Cr_vector_a38e9<V, allocator<V>>, W>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, usize> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_bc319<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *mut __variant_detail___union_12629<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt___union_1_0_88a5_ref_in_place_index_t_0_476(
        __v: *mut __union_1_0_88a5,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, tuple_4b37> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_0d447<const N: usize, T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___union_8360d<N, T, U, V>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_41395<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *mut __variant_detail___union_b582d<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_e4355<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        __v: *mut __variant_detail___union_c1de9<N, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_0e5e5<const N: usize, T: Copy, const M: usize>(
        __v: *mut __variant_detail___union_79a2d<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_75f71<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *mut __variant_detail___union_ee079<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_32e3d<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        __v: *mut __variant_detail___union_7b3af<N, T, U, V, W>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_50e45<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *mut __variant_detail___union_39f7b<N, T, U, M, K>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_746cd<T: Copy>(
        __v: *mut __variant_detail___union_c272f<Ok_<T>>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<0, Ok_<T>> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_0_476_7fbc5<const N: usize, T: Copy, const M: usize>(
        __v: *mut __variant_detail___union_185af<N, T, M>,
        p2: in_place_index_t<0>,
    ) -> *mut __alt<N, T> {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_2013f<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *const __variant_detail___union_5e2bd<N, T, U, V, M, K, L>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_0563b::<M, U, V, K, L>(
            &raw const (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_2_481_b5e09<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *const __variant_detail___union_5e2bd<N, T, U, V, M, K, L>,
        p2: in_place_index_t<2>,
    ) -> *const __alt<K, V> {
        Self::__access___get_alt_T_in_place_index_t_1_481_7bd6f::<M, U, V, K, L>(
            &raw const (*__v).__tail,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_00d73<T: Copy>(
        __v: *const __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, list_ff33> {
        Self::__access___get_alt_T_in_place_index_t_0_476_e9de9::<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >(&raw const (*__v).__tail, in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_2_481_9e405<T: Copy>(
        __v: *const __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, list_tuple_i8> {
        Self::__access___get_alt_T_in_place_index_t_1_481_1bcf9::<
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >(&raw const (*__v).__tail, in_place_index_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_3_481_e101d<T: Copy>(
        __v: *const __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        p2: in_place_index_t<3>,
    ) -> *const __alt<3, __Cr_vector_a38e9<T, allocator<T>>> {
        Self::__access___get_alt_T_in_place_index_t_2_481_b1e6f::<
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >(&raw const (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_f9879<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *const __variant_detail___union_12629<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_99719::<M, U, K>(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_7bd6f<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *const __variant_detail___union_8360d<N, T, U, __variant_detail___union_79a2d<M, U, K>>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_99719::<M, U, K>((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_1bcf9<T: Copy, U: Copy, V: Copy>(
        __v: *const __variant_detail___union_c1de9<
            1,
            T,
            U,
            V,
            __variant_detail___union_8360d<2, U, V, __variant_detail___union_79a2d<3, V, 4>>,
        >,
        p2: in_place_index_t<1>,
    ) -> *const __alt<2, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_0563b::<2, U, V, 3, 4>((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_2_481_b1e6f<T: Copy, U: Copy, V: Copy>(
        __v: *const __variant_detail___union_c1de9<
            1,
            T,
            U,
            V,
            __variant_detail___union_8360d<2, U, V, __variant_detail___union_79a2d<3, V, 4>>,
        >,
        p2: in_place_index_t<2>,
    ) -> *const __alt<3, V> {
        Self::__access___get_alt_T_in_place_index_t_1_481_7bd6f::<2, U, V, 3, 4>((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_89ea9<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *const __variant_detail___union_ee079<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_04cbf::<M, U, K>(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_a9233<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *const __variant_detail___union_39f7b<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *const __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_04cbf::<M, U, K>((*__v).__tail(), in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_95995(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, CopyableAny> {
        Self::__access___get_alt_T_in_place_index_t_0_476_e4355::<
            1,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            __union_1_2_CopyableAny_CopyableAny,
        >((*__v).__tail(), in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_64fc3(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, CopyableAny> {
        Self::__access___get_alt_T_in_place_index_t_1_481_c7c71::<CopyableAny, CopyableAny, CopyableAny>(
            (*__v).__tail(),
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_ad947(
        __v: *mut __union_1_0_CopyableAny_8e33,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, CopyableAny> {
        Self::__access___get_alt_T_in_place_index_t_2_481_5b16f::<CopyableAny, CopyableAny, CopyableAny>(
            (*__v).__tail(),
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_3062d<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *mut __variant_detail___union_5e2bd<N, T, U, V, M, K, L>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_0d447::<M, U, V, __variant_detail___union_79a2d<K, V, L>>(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_2_481_9eb4f<
        const N: usize,
        T: Copy,
        U: Copy,
        V: Copy,
        const M: usize,
        const K: usize,
        const L: usize,
    >(
        __v: *mut __variant_detail___union_5e2bd<N, T, U, V, M, K, L>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<K, V> {
        Self::__access___get_alt_T_in_place_index_t_1_481_74113::<M, U, V, K, L>(
            &raw mut (*__v).__tail,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_2f4cb<T: Copy>(
        __v: *mut __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, list_ff33> {
        Self::__access___get_alt_T_in_place_index_t_0_476_e4355::<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_2_481_2287f<T: Copy>(
        __v: *mut __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, list_tuple_i8> {
        Self::__access___get_alt_T_in_place_index_t_1_481_c7c71::<
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_3_481_24e37<T: Copy>(
        __v: *mut __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, __Cr_vector_a38e9<T, allocator<T>>> {
        Self::__access___get_alt_T_in_place_index_t_2_481_5b16f::<
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_ff86b<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *mut __variant_detail___union_12629<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_0e5e5::<M, U, K>(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_04833(
        __v: *mut __union_1_0_monostate_3ca4,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, usize> {
        Self::__access___get_alt_T_in_place_index_t_0_476_62727::<
            1,
            f64,
            string,
            IRObject,
            __union_1_2_f64_string_vector_IRObject,
        >(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_f6aaf(
        __v: *mut __union_1_0_monostate_3ca4,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, f64> {
        Self::__access___get_alt___union_1_1_usize_f64_07af_ref_in_place_index_t_ba7db(
            &raw mut (*__v).__tail,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_b956d(
        __v: *mut __union_1_0_monostate_3ca4,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, string> {
        Self::__access___get_alt___union_1_1_usize_f64_07af_ref_in_place_index_t_d7053(
            &raw mut (*__v).__tail,
            in_place_index_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_20b63(
        __v: *mut __union_1_0_monostate_3ca4,
        p2: in_place_index_t<4>,
    ) -> *mut __alt<4, vector_IRObject> {
        Self::__access___get_alt___union_1_1_usize_f64_07af_ref_in_place_index_t_12bfb(
            &raw mut (*__v).__tail,
            in_place_index_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt___union_1_0_88a5_ref_in_place_index_t_1_481(
        __v: *mut __union_1_0_88a5,
        p2: in_place_index_t<1>,
    ) -> *mut __alt_1_67f6 {
        Self::__access___get_alt_T_in_place_index_t_0_476_bc319::<
            1,
            __Cr_tuple_39ed7<list_c801>,
            __Cr_tuple_39ed7<tuple_f893>,
            2,
            3,
        >((*__v).__tail(), in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt___union_1_0_88a5_ref_in_place_index_t_2_481(
        __v: *mut __union_1_0_88a5,
        p2: in_place_index_t<2>,
    ) -> *mut __alt_2_56a9 {
        Self::__access___get_alt_T_in_place_index_t_1_481_ff86b::<
            1,
            __Cr_tuple_39ed7<list_c801>,
            __Cr_tuple_39ed7<tuple_f893>,
            2,
            3,
        >((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_74113<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *mut __variant_detail___union_8360d<N, T, U, __variant_detail___union_79a2d<M, U, K>>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_0e5e5::<M, U, K>((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_91a45<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *mut __variant_detail___union_b582d<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_0e5e5::<M, U, K>((*__v).__tail(), in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_FunctionType_3b3d_ref_in_place_inde_91d57(
        __v: *mut __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, StructType> {
        Self::__access___get_alt_T_in_place_index_t_0_476_41395::<1, StructType, ArrayType, 2, 3>(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_0_FunctionType_3b3d_ref_in_place_inde_a8d51(
        __v: *mut __union_1_0_FunctionType_3b3d,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, ArrayType> {
        Self::__access___get_alt_T_in_place_index_t_1_481_91a45::<1, StructType, ArrayType, 2, 3>(
            (*__v).__tail(),
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_c7c71<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___union_c1de9<
            1,
            T,
            U,
            V,
            __variant_detail___union_8360d<2, U, V, __variant_detail___union_79a2d<3, V, 4>>,
        >,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<2, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_0d447::<2, U, V, __variant_detail___union_79a2d<3, V, 4>>(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_2_481_5b16f<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___union_c1de9<
            1,
            T,
            U,
            V,
            __variant_detail___union_8360d<2, U, V, __variant_detail___union_79a2d<3, V, 4>>,
        >,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<3, V> {
        Self::__access___get_alt_T_in_place_index_t_1_481_74113::<2, U, V, 3, 4>((*__v).__tail(), in_place_index_1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_1_usize_f64_07af_ref_in_place_index_t_ba7db(
        __v: *mut __union_1_1_usize_f64_07af,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<2, f64> {
        Self::__access___get_alt_T_in_place_index_t_0_476_968cf::<2, f64, string, vector_IRObject, 3, 4, 5>(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_1_usize_f64_07af_ref_in_place_index_t_d7053(
        __v: *mut __union_1_1_usize_f64_07af,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<3, string> {
        Self::__access___get_alt_T_in_place_index_t_1_481_3062d::<2, f64, string, vector_IRObject, 3, 4, 5>(
            &raw mut (*__v).__tail,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___union_1_1_usize_f64_07af_ref_in_place_index_t_12bfb(
        __v: *mut __union_1_1_usize_f64_07af,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<4, vector_IRObject> {
        Self::__access___get_alt_T_in_place_index_t_2_481_9eb4f::<2, f64, string, vector_IRObject, 3, 4, 5>(
            &raw mut (*__v).__tail,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_072cf<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *mut __variant_detail___union_ee079<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_7fbc5::<M, U, K>(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_2ddef<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_75f71::<1, U, V, 2, 3>(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_2_481_bf5d7<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, V> {
        Self::__access___get_alt_T_in_place_index_t_1_481_072cf::<1, U, V, 2, 3>(
            &raw mut (*__v).__tail,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_5a80d<
        const N: usize,
        T: Copy,
        U: Copy,
        const M: usize,
        const K: usize,
    >(
        __v: *mut __variant_detail___union_39f7b<N, T, U, M, K>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<M, U> {
        Self::__access___get_alt_T_in_place_index_t_0_476_7fbc5::<M, U, K>((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_1ee9d<T: Copy>(
        __v: *mut __variant_detail___union_c272f<Ok_<T>>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__access___get_alt_T_in_place_index_t_0_476_7fbc5::<1, Err_<temporal_rs_TemporalError>, 2>(
            (*__v).__tail(),
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_61af5<T: Copy, U: Copy>(
        __v: *mut __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<1, OpIndex> {
        Self::__access___get_alt_T_in_place_index_t_0_476_32e3d::<
            1,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___union_39f7b<2, *mut OpIndex, U, 3, 4>,
        >(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_2_481_1d8a9<T: Copy, U: Copy>(
        __v: *mut __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<2, *mut OpIndex> {
        Self::__access___get_alt_T_in_place_index_t_1_481_7f96f::<U>(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_3_481_46d69<T: Copy, U: Copy>(
        __v: *mut __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
        p2: in_place_index_t<3>,
    ) -> *mut __alt<3, U> {
        Self::__access___get_alt_T_in_place_index_t_2_481_9d1e3::<U>(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_1_481_7f96f<T: Copy>(
        __v: *mut __variant_detail___union_7b3af<
            1,
            OpIndex,
            *mut OpIndex,
            T,
            __variant_detail___union_39f7b<2, *mut OpIndex, T, 3, 4>,
        >,
        p2: in_place_index_t<1>,
    ) -> *mut __alt<2, *mut OpIndex> {
        Self::__access___get_alt_T_in_place_index_t_0_476_50e45::<2, *mut OpIndex, T, 3, 4>(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_in_place_index_t_2_481_9d1e3<T: Copy>(
        __v: *mut __variant_detail___union_7b3af<
            1,
            OpIndex,
            *mut OpIndex,
            T,
            __variant_detail___union_39f7b<2, *mut OpIndex, T, 3, 4>,
        >,
        p2: in_place_index_t<2>,
    ) -> *mut __alt<3, T> {
        Self::__access___get_alt_T_in_place_index_t_1_481_5a80d::<2, *mut OpIndex, T, 3, 4>(
            &raw mut (*__v).__tail,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_a8c9(
        __v: *const __union_0_0_monostate_f731,
        p2: in_place_index_t<0>,
    ) -> *const __alt<0, monostate> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_cc2b(__v: *const __union_0_1_038a, p2: in_place_index_t<0>) -> *const __alt<1, u8> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_ff39(
        __v: *const __union_0_2_BinaryOperationHint,
        p2: in_place_index_t<0>,
    ) -> *const __alt<2, BinaryOperationHint> {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_4562(
        __v: *const __union_0_0_monostate_f731,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, u8> {
        Self::__get_alt_cc2b((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_6411(
        __v: *const __union_0_0_monostate_f731,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, BinaryOperationHint> {
        Self::__get_alt_0f91((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_e1e7(
        __v: *const __union_0_0_078a,
        p2: in_place_index_t<1>,
    ) -> *const __alt<1, DelayedCounterUpdates_TimedHistogramUpdate> {
        Self::__access___get_alt_T_in_place_index_t_0_476_366a5::<
            1,
            DelayedCounterUpdates_TimedHistogramUpdate,
            DelayedCounterUpdates_StatsCounterUpdate,
            2,
            3,
        >(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_ff40(
        __v: *const __union_0_0_078a,
        p2: in_place_index_t<2>,
    ) -> *const __alt<2, DelayedCounterUpdates_StatsCounterUpdate> {
        Self::__access___get_alt_T_in_place_index_t_1_481_a9233::<
            1,
            DelayedCounterUpdates_TimedHistogramUpdate,
            DelayedCounterUpdates_StatsCounterUpdate,
            2,
            3,
        >(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_0f91(
        __v: *const __union_0_1_038a,
        p2: in_place_index_t<1>,
    ) -> *const __alt<2, BinaryOperationHint> {
        Self::__get_alt_ff39((*__v).__tail(), in_place_index_0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __access___base {
    pub _empty: u8,
}

impl __access___base {
    #[inline]
    pub unsafe fn __access___get_alt_T_488_bca7b<T: Copy, U: Copy, V: Copy>(
        __v: *const __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
    ) -> *const __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_7310b::<0, T, U, V, 1, 2, 3>(
            &raw const (*__v).__data,
            in_place_index_0,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_7f28d<T: Copy>(
        __v: *const __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<0, ElementOfImplCorpusType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_8b569::<
            0,
            list_ff33,
            list_tuple_i8,
            T,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_c79b9<T: Copy, U: Copy>(
        __v: *const __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *const __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_72c05::<0, T, U, 1, 2>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_c5061<T: Copy, U: Copy, V: Copy>(
        __v: *const __variant_detail___impl_daf05<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *const __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_7310b::<0, T, U, V, 1, 2, 3>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_93aa7<T: Copy, U: Copy>(
        __v: *const __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *const __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_366a5::<0, T, U, 1, 2>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_bb503<T: Copy>(
        __v: *const __variant_detail___impl_61b8f<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<0, ElementOfImplCorpusType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_8b569::<
            0,
            list_ff33,
            list_tuple_i8,
            T,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_2bf6f<T: Copy, U: Copy, V: Copy>(
        __v: *mut __assignment<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
            >,
        >,
    ) -> *mut __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_968cf::<0, T, U, V, 1, 2, 3>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_b8367<T: Copy>(__v: *mut T) -> *mut __alt<0, ElementOfImplCorpusType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_32e3d::<
            0,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            tuple_cefd,
            __union_0_1_4488,
        >(&raw mut (*(__v as *mut __base_0_af66)).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_226b9<T: Copy, U: Copy>(
        __v: *mut __assignment<
            __variant_detail___traits_1b87b<T, U>,
            __variant_detail___copy_constructor_de01d<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *mut __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_50e45::<0, T, U, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_db22b<T: Copy>(
        __v: *mut __assignment<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<0, ElementOfImplCorpusType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_62727::<
            0,
            list_ff33,
            list_tuple_i8,
            T,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_CopyableAny_c312_ref_488_7b34d(
        __v: *mut __base_1_CopyableAny_c312,
    ) -> *mut __alt<0, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_b6b75(
            &raw mut (*__v).__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_51aaf<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
    ) -> *mut __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_968cf::<0, T, U, V, 1, 2, 3>(
            &raw mut (*__v).__data,
            in_place_index_0,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_eca8d<T: Copy>(
        __v: *mut __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<0, ElementOfImplCorpusType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_62727::<
            0,
            list_ff33,
            list_tuple_i8,
            T,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >(&raw mut (*__v).__data, in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_2ded_ref_488_e9a83(__v: *mut __base_1_2ded) -> *mut __alt<0, tuple_4b37> {
        __access___union::__get_alt___union_1_0_88a5_ref_in_place_index_t_0_476(
            &raw mut (*__v).__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_4179b<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___base_42433<1, T, U, __variant_detail___union_8360d<0, T, U, V>>,
    ) -> *mut __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_0d447::<0, T, U, V>(
            &raw mut (*__v).__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_d1077<T: Copy>(
        __v: *mut __variant_detail___base_42433<
            1,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    ) -> *mut __alt<0, Ok_<T>> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_41395::<
            0,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            1,
            2,
        >(&raw mut (*__v).__data, in_place_index_0)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_FunctionType_a40a_ref_488_33de7(
        __v: *mut __base_1_FunctionType_a40a,
    ) -> *mut __alt<0, FunctionType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_e4355::<
            0,
            FunctionType,
            StructType,
            ArrayType,
            __union_1_1_StructType_ArrayType,
        >(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_78109<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *mut __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_75f71::<0, T, U, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_11e7b<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *mut __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_50e45::<0, T, U, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_9a9d3<T: Copy>(
        __v: *mut __variant_detail___impl_61b8f<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<0, ElementOfImplCorpusType> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_62727::<
            0,
            list_ff33,
            list_tuple_i8,
            T,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_73b71<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
                >,
            >,
        >,
    ) -> *mut __alt<0, T> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_50e45::<0, T, U, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_326f9<T: Copy>(
        __v: *mut __variant_detail___impl_01213<
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >,
        >,
    ) -> *mut __alt<0, Ok_<T>> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_746cd::<T>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_b51f9<T: Copy>(
        __v: *mut __variant_detail___impl_01213<
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___copy_assignment_4c251<
                T,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >,
        >,
    ) -> *mut __alt<0, Ok_<T>> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_41395::<
            0,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            1,
            2,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_bfbfb<T: Copy, U: Copy, V: Copy>(
        __v: *const __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
    ) -> *const __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_2013f::<0, T, U, V, 1, 2, 3>(
            &raw const (*__v).__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_895f3<T: Copy>(
        __v: *const __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<1, list_ff33> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_00d73::<T>(
            &raw const (*__v).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_ed33f<T: Copy, U: Copy>(
        __v: *const __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *const __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_89ea9::<0, T, U, 1, 2>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_302c9<T: Copy, U: Copy, V: Copy>(
        __v: *const __variant_detail___impl_daf05<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *const __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_2013f::<0, T, U, V, 1, 2, 3>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_aa615<T: Copy, U: Copy>(
        __v: *const __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *const __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_a9233::<0, T, U, 1, 2>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_3bcd1<T: Copy>(
        __v: *const __variant_detail___impl_61b8f<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<1, list_ff33> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_00d73::<T>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_330ff<T: Copy, U: Copy, V: Copy>(
        __v: *mut __assignment<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
            >,
        >,
    ) -> *mut __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_3062d::<0, T, U, V, 1, 2, 3>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_3b933<T: Copy>(__v: *mut T) -> *mut __alt<1, usize> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_2ddef::<
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            tuple_cefd,
        >(&raw mut (*(__v as *mut __base_0_af66)).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_a89f5<T: Copy, U: Copy>(
        __v: *mut __assignment<
            __variant_detail___traits_1b87b<T, U>,
            __variant_detail___copy_constructor_de01d<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *mut __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_5a80d::<0, T, U, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_3ca07<T: Copy>(
        __v: *mut __assignment<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<1, list_ff33> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_2f4cb::<T>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_CopyableAny_c312_ref_488_7eb6f(
        __v: *mut __base_1_CopyableAny_c312,
    ) -> *mut __alt<1, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_95995(
            &raw mut (*__v).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_eecfb<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
    ) -> *mut __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_3062d::<0, T, U, V, 1, 2, 3>(
            &raw mut (*__v).__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_077dd<T: Copy>(
        __v: *mut __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<1, list_ff33> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_2f4cb::<T>(
            &raw mut (*__v).__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_2ded_ref_488_c3811(__v: *mut __base_1_2ded) -> *mut __alt_1_67f6 {
        __access___union::__get_alt___union_1_0_88a5_ref_in_place_index_t_1_481(
            &raw mut (*__v).__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __get_alt___base_1_9fc3_ref(__v: *mut __base_1_9fc3) -> *mut __alt<1, tuple_7018> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_74113::<0, tuple_7018, tuple_7018, 1, 2>(
            &raw mut (*__v).__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_FunctionType_a40a_ref_488_36b6b(
        __v: *mut __base_1_FunctionType_a40a,
    ) -> *mut __alt<1, StructType> {
        __access___union::__access___get_alt___union_1_0_FunctionType_3b3d_ref_in_place_inde_91d57(
            &raw mut (*__v).__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_d13c1<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *mut __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_072cf::<0, T, U, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_d7f0f<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___impl_daf05<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_3062d::<0, T, U, V, 1, 2, 3>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_979a7<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >,
        >,
    ) -> *mut __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_5a80d::<0, T, U, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_dd63b<T: Copy>(
        __v: *mut __variant_detail___impl_61b8f<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<1, list_ff33> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_2f4cb::<T>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_b2fc1<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_01213<
            T,
            U,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
                >,
            >,
        >,
    ) -> *mut __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_5a80d::<0, T, U, 1, 2>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_856cb<T: Copy>(
        __v: *mut __variant_detail___impl_01213<
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >,
        >,
    ) -> *mut __alt_1_Err__TemporalError {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_1ee9d::<T>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_6a3e5<T: Copy>(
        __v: *mut __variant_detail___impl_01213<
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___copy_assignment_4c251<
                T,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >,
        >,
    ) -> *mut __alt_1_Err__TemporalError {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_91a45::<
            0,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            1,
            2,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_a51b3<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_daf05<
            T,
            U,
            *mut U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_205bf<T, U, *mut U>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    *mut U,
                    __variant_detail___union_7b3af<0, T, U, *mut U, __variant_detail___union_ee079<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<1, U> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_2ddef::<T, U, *mut U>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_ab763<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_61b8f<
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >,
        >,
    ) -> *mut __alt<1, OpIndex> {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_61af5::<T, U>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_6bbdf<T: Copy, U: Copy, V: Copy>(
        __v: *const __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
    ) -> *const __alt<2, V> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_b5e09::<0, T, U, V, 1, 2, 3>(
            &raw const (*__v).__data,
            in_place_index_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_3af7d<T: Copy>(
        __v: *const __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<2, list_tuple_i8> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_9e405::<T>(
            &raw const (*__v).__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_842f5<T: Copy, U: Copy, V: Copy>(
        __v: *const __variant_detail___impl_daf05<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *const __alt<2, V> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_b5e09::<0, T, U, V, 1, 2, 3>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_08699<T: Copy>(
        __v: *const __variant_detail___impl_61b8f<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<2, list_tuple_i8> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_9e405::<T>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_b164b<T: Copy, U: Copy, V: Copy>(
        __v: *mut __assignment<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
            >,
        >,
    ) -> *mut __alt<2, V> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_9eb4f::<0, T, U, V, 1, 2, 3>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_5faef<T: Copy>(__v: *mut T) -> *mut __alt<2, tuple_cefd> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_bf5d7::<
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            tuple_cefd,
        >(&raw mut (*(__v as *mut __base_0_af66)).__data, in_place_index_2)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_d78e3<T: Copy>(
        __v: *mut __assignment<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<2, list_tuple_i8> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_2287f::<T>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_CopyableAny_c312_ref_488_09371(
        __v: *mut __base_1_CopyableAny_c312,
    ) -> *mut __alt<2, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_64fc3(
            &raw mut (*__v).__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_a0353<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
    ) -> *mut __alt<2, V> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_9eb4f::<0, T, U, V, 1, 2, 3>(
            &raw mut (*__v).__data,
            in_place_index_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_85d87<T: Copy>(
        __v: *mut __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<2, list_tuple_i8> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_2287f::<T>(
            &raw mut (*__v).__data,
            in_place_index_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_FunctionType_a40a_ref_488_6c141(
        __v: *mut __base_1_FunctionType_a40a,
    ) -> *mut __alt<2, ArrayType> {
        __access___union::__access___get_alt___union_1_0_FunctionType_3b3d_ref_in_place_inde_a8d51(
            &raw mut (*__v).__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_2f16f<T: Copy, U: Copy, V: Copy>(
        __v: *mut __variant_detail___impl_daf05<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<2, V> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_9eb4f::<0, T, U, V, 1, 2, 3>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_11b41<T: Copy>(
        __v: *mut __variant_detail___impl_61b8f<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<2, list_tuple_i8> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_2287f::<T>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_bf471<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_daf05<
            T,
            U,
            *mut U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_205bf<T, U, *mut U>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    *mut U,
                    __variant_detail___union_7b3af<0, T, U, *mut U, __variant_detail___union_ee079<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<2, *mut U> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_bf5d7::<T, U, *mut U>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_0e01f<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_61b8f<
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >,
        >,
    ) -> *mut __alt<2, *mut OpIndex> {
        __access___union::__access___get_alt_T_in_place_index_t_2_481_1d8a9::<T, U>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_b76ef<T: Copy>(
        __v: *const __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<3, __Cr_vector_a38e9<T, allocator<T>>> {
        __access___union::__access___get_alt_T_in_place_index_t_3_481_e101d::<T>(
            &raw const (*__v).__data,
            in_place_index_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_3ac2b<T: Copy>(
        __v: *const __variant_detail___impl_61b8f<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<3, __Cr_vector_a38e9<T, allocator<T>>> {
        __access___union::__access___get_alt_T_in_place_index_t_3_481_e101d::<T>(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_911d9<T: Copy>(
        __v: *mut __assignment<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<3, __Cr_vector_a38e9<T, allocator<T>>> {
        __access___union::__access___get_alt_T_in_place_index_t_3_481_24e37::<T>(
            &raw mut (*__v).base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_CopyableAny_c312_ref_488_ab259(
        __v: *mut __base_1_CopyableAny_c312,
    ) -> *mut __alt<3, CopyableAny> {
        __access___union::__access___get_alt___union_1_0_CopyableAny_8e33_ref_in_place_index_ad947(
            &raw mut (*__v).__data,
            in_place_index_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_8dd57<T: Copy>(
        __v: *mut __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<3, __Cr_vector_a38e9<T, allocator<T>>> {
        __access___union::__access___get_alt_T_in_place_index_t_3_481_24e37::<T>(
            &raw mut (*__v).__data,
            in_place_index_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_monostate_a896_ref_488_b692d(
        __v: *mut __base_1_monostate_a896,
    ) -> *mut __alt<3, string> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_b956d(
            &raw mut (*__v).__data,
            in_place_index_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_488_7a463<T: Copy>(
        __v: *mut __variant_detail___impl_61b8f<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<3, __Cr_vector_a38e9<T, allocator<T>>> {
        __access___union::__access___get_alt_T_in_place_index_t_3_481_24e37::<T>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_488_52841<T: Copy, U: Copy>(
        __v: *mut __variant_detail___impl_61b8f<
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >,
        >,
    ) -> *mut __alt<3, U> {
        __access___union::__access___get_alt_T_in_place_index_t_3_481_46d69::<T, U>(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt___base_1_monostate_a896_ref_488_0a917(
        __v: *mut __base_1_monostate_a896,
    ) -> *mut __alt<4, vector_IRObject> {
        __access___union::__access___get_alt___union_1_0_monostate_3ca4_ref_in_place_index_t_20b63(
            &raw mut (*__v).__data,
            in_place_index_4,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_fed7(__v: *const __base_0_monostate_f173) -> *const __alt<0, monostate> {
        __access___union::__get_alt_a8c9(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_62d8(__v: *const __impl_monostate_cf6f) -> *const __alt<0, monostate> {
        __access___union::__get_alt_a8c9(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_f3b5(
        __v: *const __impl_HistogramUpdate_ad7a,
    ) -> *const __alt<0, DelayedCounterUpdates_HistogramUpdate> {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_cfadd::<
            DelayedCounterUpdates_HistogramUpdate,
            DelayedCounterUpdates_TimedHistogramUpdate,
            DelayedCounterUpdates_StatsCounterUpdate,
            __union_0_1_b4ed,
        >(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_eb3f(__v: *mut __impl_Ok__string_Err__TemporalError) -> *mut __alt_0_Ok__string {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_41395::<
            0,
            Ok_<string>,
            Err_<temporal_rs_TemporalError>,
            1,
            2,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6274(__v: *mut __impl_8990) -> *mut __alt_0_Ok__unique_ptr_Provider {
        __access___union::__access___get_alt_T_in_place_index_t_0_476_0d447::<
            0,
            Ok_<unique_ptr_Provider>,
            Err_<monostate>,
            __union_1_1_Err__monostate,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2908(__v: *const __base_0_monostate_f173) -> *const __alt<1, u8> {
        __access___union::__get_alt_4562(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_27ac(__v: *const __impl_monostate_cf6f) -> *const __alt<1, u8> {
        __access___union::__get_alt_4562(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_e3e5(
        __v: *const __impl_HistogramUpdate_ad7a,
    ) -> *const __alt<1, DelayedCounterUpdates_TimedHistogramUpdate> {
        __access___union::__get_alt_e1e7(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_1_a6d4(__v: *mut __impl_Ok__string_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __access___union::__access___get_alt_T_in_place_index_t_1_481_91a45::<
            0,
            Ok_<string>,
            Err_<temporal_rs_TemporalError>,
            1,
            2,
        >(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_2_2e74(__v: *const __base_0_monostate_f173) -> *const __alt<2, BinaryOperationHint> {
        __access___union::__get_alt_6411(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_9035(__v: *const __impl_monostate_cf6f) -> *const __alt<2, BinaryOperationHint> {
        __access___union::__get_alt_6411(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_2_1f88(
        __v: *const __impl_HistogramUpdate_ad7a,
    ) -> *const __alt<2, DelayedCounterUpdates_StatsCounterUpdate> {
        __access___union::__get_alt_ff40(
            &raw const (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __access___variant {
    pub _empty: u8,
}

impl __access___variant {
    #[inline]
    pub unsafe fn __access___get_alt_T_495_48295<T: Copy, U: Copy, V: Copy>(
        __v: *const __Cr_variant_8a68b<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *const __alt<0, T> {
        __access___base::__access___get_alt_T_488_c5061::<T, U, V>(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_36f33<T: Copy, U: Copy>(
        __v: *const __Cr_variant_38731<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
    ) -> *const __alt<0, T> {
        __access___base::__access___get_alt_T_488_93aa7::<T, U>(&raw const (*__v).__impl_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_495_04ee1<T: Copy>(
        __v: *const __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<0, ElementOfImplCorpusType> {
        __access___base::__access___get_alt_T_488_bb503::<T>(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_62f2f<T: Copy, U: Copy>(
        __v: *mut __Cr_variant_38731<T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
    ) -> *mut __alt<0, T> {
        __access___base::__access___get_alt_T_488_78109::<T, U>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_0c8bd<T: Copy, U: Copy>(
        __v: *mut __Cr_variant_38731<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
    ) -> *mut __alt<0, T> {
        __access___base::__access___get_alt_T_488_11e7b::<T, U>(&raw mut (*__v).__impl_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_495_6342b<T: Copy>(
        __v: *mut __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<0, ElementOfImplCorpusType> {
        __access___base::__access___get_alt_T_488_9a9d3::<T>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_da489<T: Copy>(
        __v: *mut __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>,
    ) -> *mut __alt<0, Ok_<T>> {
        __access___base::__access___get_alt_T_488_326f9::<T>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_7f683<T: Copy>(
        __v: *mut __Cr_variant_cdab3<
            T,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    ) -> *mut __alt<0, Ok_<T>> {
        __access___base::__access___get_alt_T_488_b51f9::<T>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_944c9<T: Copy, U: Copy, V: Copy>(
        __v: *const __Cr_variant_8a68b<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *const __alt<1, U> {
        __access___base::__access___get_alt_T_488_302c9::<T, U, V>(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_a7427<T: Copy, U: Copy>(
        __v: *const __Cr_variant_38731<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
    ) -> *const __alt<1, U> {
        __access___base::__access___get_alt_T_488_aa615::<T, U>(&raw const (*__v).__impl_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_495_43dc7<T: Copy>(
        __v: *const __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<1, list_ff33> {
        __access___base::__access___get_alt_T_488_3bcd1::<T>(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_7083d<T: Copy, U: Copy>(
        __v: *mut __Cr_variant_38731<T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
    ) -> *mut __alt<1, U> {
        __access___base::__access___get_alt_T_488_d13c1::<T, U>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_92a97<T: Copy, U: Copy, V: Copy>(
        __v: *mut __Cr_variant_8a68b<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<1, U> {
        __access___base::__access___get_alt_T_488_d7f0f::<T, U, V>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_c5d53<T: Copy, U: Copy>(
        __v: *mut __Cr_variant_38731<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
    ) -> *mut __alt<1, U> {
        __access___base::__access___get_alt_T_488_979a7::<T, U>(&raw mut (*__v).__impl_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_495_4a73d<T: Copy>(
        __v: *mut __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<1, list_ff33> {
        __access___base::__access___get_alt_T_488_dd63b::<T>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_e2bb9<T: Copy>(
        __v: *mut __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>,
    ) -> *mut __alt_1_Err__TemporalError {
        __access___base::__access___get_alt_T_488_856cb::<T>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_142f7<T: Copy>(
        __v: *mut __Cr_variant_cdab3<
            T,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    ) -> *mut __alt_1_Err__TemporalError {
        __access___base::__access___get_alt_T_488_6a3e5::<T>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_3717b<T: Copy, U: Copy>(
        __v: *mut __Cr_variant_8a68b<
            T,
            U,
            *mut U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_205bf<T, U, *mut U>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    *mut U,
                    __variant_detail___union_7b3af<0, T, U, *mut U, __variant_detail___union_ee079<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<1, U> {
        __access___base::__access___get_alt_T_488_a51b3::<T, U>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_f3b9b<T: Copy, U: Copy>(
        __v: *mut __Cr_variant_f03ad<
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >,
        >,
    ) -> *mut __alt<1, OpIndex> {
        __access___base::__access___get_alt_T_488_ab763::<T, U>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_2a18f<T: Copy, U: Copy, V: Copy>(
        __v: *const __Cr_variant_8a68b<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *const __alt<2, V> {
        __access___base::__access___get_alt_T_488_842f5::<T, U, V>(&raw const (*__v).__impl_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_495_397eb<T: Copy>(
        __v: *const __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<2, list_tuple_i8> {
        __access___base::__access___get_alt_T_488_08699::<T>(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_9e35b<T: Copy, U: Copy, V: Copy>(
        __v: *mut __Cr_variant_8a68b<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<2, V> {
        __access___base::__access___get_alt_T_488_2f16f::<T, U, V>(&raw mut (*__v).__impl_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_495_dd92f<T: Copy>(
        __v: *mut __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<2, list_tuple_i8> {
        __access___base::__access___get_alt_T_488_11b41::<T>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_6cd13<T: Copy, U: Copy>(
        __v: *mut __Cr_variant_8a68b<
            T,
            U,
            *mut U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_205bf<T, U, *mut U>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    *mut U,
                    __variant_detail___union_7b3af<0, T, U, *mut U, __variant_detail___union_ee079<1, U, *mut U, 2, 3>>,
                >,
            >,
        >,
    ) -> *mut __alt<2, *mut U> {
        __access___base::__access___get_alt_T_488_bf471::<T, U>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_202c3<T: Copy, U: Copy>(
        __v: *mut __Cr_variant_f03ad<
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >,
        >,
    ) -> *mut __alt<2, *mut OpIndex> {
        __access___base::__access___get_alt_T_488_0e01f::<T, U>(&raw mut (*__v).__impl_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_495_8d5e7<T: Copy>(
        __v: *const __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *const __alt<3, __Cr_vector_a38e9<T, allocator<T>>> {
        __access___base::__access___get_alt_T_488_3ac2b::<T>(&raw const (*__v).__impl_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __access___get_alt_T_495_a3541<T: Copy>(
        __v: *mut __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    ) -> *mut __alt<3, __Cr_vector_a38e9<T, allocator<T>>> {
        __access___base::__access___get_alt_T_488_7a463::<T>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __access___get_alt_T_495_f8b15<T: Copy, U: Copy>(
        __v: *mut __Cr_variant_f03ad<
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >,
        >,
    ) -> *mut __alt<3, U> {
        __access___base::__access___get_alt_T_488_52841::<T, U>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_334c(__v: *const variant_monostate_1e5d) -> *const __alt<0, monostate> {
        __access___base::__get_alt_0_62d8(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_a82c(
        __v: *const variant_HistogramUpdate_4b84,
    ) -> *const __alt<0, DelayedCounterUpdates_HistogramUpdate> {
        __access___base::__get_alt_0_f3b5(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_87fd(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut __alt<0, i32> {
        __access___base::__access___get_alt_T_488_73b71::<i32, pair<Register, ValueKind>>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3418(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut __alt_0_Ok__string {
        __access___base::__get_alt_0_eb3f(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_f8b2(__v: *mut variant_41cd) -> *mut __alt_0_Ok__unique_ptr_Provider {
        __access___base::__get_alt_0_6274(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_01a8(__v: *const variant_monostate_1e5d) -> *const __alt<1, u8> {
        __access___base::__get_alt_1_27ac(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_aae7(
        __v: *const variant_HistogramUpdate_4b84,
    ) -> *const __alt<1, DelayedCounterUpdates_TimedHistogramUpdate> {
        __access___base::__get_alt_1_e3e5(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_a4c5(
        __v: *mut variant_i32_pair_Register_ValueKind,
    ) -> *mut __alt_1_pair_Register_ValueKind {
        __access___base::__access___get_alt_T_488_b2fc1::<i32, pair<Register, ValueKind>>(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5f59(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_a6d4(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_58e7(__v: *const variant_monostate_1e5d) -> *const __alt<2, BinaryOperationHint> {
        __access___base::__get_alt_2_9035(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_6700(
        __v: *const variant_HistogramUpdate_4b84,
    ) -> *const __alt<2, DelayedCounterUpdates_StatsCounterUpdate> {
        __access___base::__get_alt_2_1f88(&raw const (*__v).__impl_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __visitation___base {
    pub _empty: u8,
}

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_at_9e26(
        __index: usize,
        __visitor: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
        __vs: *const __impl_monostate_cf6f,
        __vs_4: *const __impl_monostate_cf6f,
    ) -> bool {
        rt::known(*__Cr___farray_fn_3_56c67::op_index(__base___visit_alt_at_9e26___fdiagonal.p(), __index))(
            __visitor,
            __base_0_monostate_f173::__as_base_const(&raw const (*__vs).base.base.base.base.base.base.base.base),
            __base_0_monostate_f173::__as_base_const(&raw const (*__vs_4).base.base.base.base.base.base.base.base),
        )
    }
}

pub static __base___visit_alt_at_9e26___fdiagonal: rt::Const<__Cr___farray_fn_3_56c67> =
    rt::Const::new(__Cr___farray_fn_3_56c67 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_281e9::<0>::__dispatch_6709
                    as unsafe fn(
                        *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
                        *const __base_0_monostate_f173,
                        *const __base_0_monostate_f173,
                    ) -> bool,
            ),
            Some(
                __visitation___base___dispatcher_281e9::<1>::__dispatch_83b7
                    as unsafe fn(
                        *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
                        *const __base_0_monostate_f173,
                        *const __base_0_monostate_f173,
                    ) -> bool,
            ),
            Some(
                __visitation___base___dispatcher_281e9::<2>::__dispatch_d251
                    as unsafe fn(
                        *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
                        *const __base_0_monostate_f173,
                        *const __base_0_monostate_f173,
                    ) -> bool,
            ),
        ],
    });

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_Lambda_f239(
        __visitor: *mut __dtor___destroy_Lambda<__traits_Ok__string_Err__TemporalError>,
        __vs: *mut __variant_detail___dtor_ec50d<
            __traits_Ok__string_Err__TemporalError,
            __base_1_Ok__string_Err__TemporalError,
        >,
    ) {
        rt::known(*Self::__at::<__traits_Ok__string_Err__TemporalError, __base_1_Ok__string_Err__TemporalError, 2>(
            __base___visit_alt_Lambda_f239___fmatrix.p(),
            __base_1_Ok__string_Err__TemporalError::__variant_detail_index_const_ed213(
                __vs as *const __base_1_Ok__string_Err__TemporalError,
            ),
        ))(
            __visitor,
            __base_1_Ok__string_Err__TemporalError::__variant_detail___as_base_a5827(
                __vs as *mut __base_1_Ok__string_Err__TemporalError,
            ),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_4822(
        __visitor: *mut __dtor___destroy_Lambda<__traits_93c5>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_93c5, __base_1_35f7>,
    ) {
        rt::known(*Self::__at::<__traits_93c5, __base_1_35f7, 2>(
            __base___visit_alt_Lambda_4822___fmatrix.p(),
            __base_1_35f7::__variant_detail_index_const_ed213(__vs as *const __base_1_35f7),
        ))(__visitor, __base_1_35f7::__variant_detail___as_base_a5827(__vs as *mut __base_1_35f7));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_ee18(
        __visitor: *mut __dtor___destroy_Lambda<__traits_b1dd>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_b1dd, __base_1_a0c7>,
    ) {
        rt::known(*Self::__at::<__traits_b1dd, __base_1_a0c7, 2>(
            __base___visit_alt_Lambda_ee18___fmatrix.p(),
            __base_1_a0c7::__variant_detail_index_const_ed213(__vs as *const __base_1_a0c7),
        ))(__visitor, __base_1_a0c7::__variant_detail___as_base_a5827(__vs as *mut __base_1_a0c7));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_4273(
        __visitor: *mut __dtor___destroy_Lambda<__traits_35c4>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_35c4, __base_1_6b92>,
    ) {
        rt::known(*Self::__at::<__traits_35c4, __base_1_6b92, 2>(
            __base___visit_alt_Lambda_4273___fmatrix.p(),
            __base_1_6b92::__variant_detail_index_const_ed213(__vs as *const __base_1_6b92),
        ))(__visitor, __base_1_6b92::__variant_detail___as_base_a5827(__vs as *mut __base_1_6b92));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_c24f(
        __visitor: *mut __dtor___destroy_Lambda<__traits_a032>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_a032, __base_1_ffd6>,
    ) {
        rt::known(*Self::__at::<__traits_a032, __base_1_ffd6, 2>(
            __base___visit_alt_Lambda_c24f___fmatrix.p(),
            __base_1_ffd6::__variant_detail_index_const_ed213(__vs as *const __base_1_ffd6),
        ))(__visitor, __base_1_ffd6::__variant_detail___as_base_a5827(__vs as *mut __base_1_ffd6));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_cc0b(
        __visitor: *mut __dtor___destroy_Lambda<__traits_271a>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_271a, __base_1_3fdb>,
    ) {
        rt::known(*Self::__at::<__traits_271a, __base_1_3fdb, 2>(
            __base___visit_alt_Lambda_cc0b___fmatrix.p(),
            __base_1_3fdb::__variant_detail_index_const_ed213(__vs as *const __base_1_3fdb),
        ))(__visitor, __base_1_3fdb::__variant_detail___as_base_a5827(__vs as *mut __base_1_3fdb));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_d43a(
        __visitor: *mut __dtor___destroy_Lambda<__traits_5836>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_5836, __base_1_09c9>,
    ) {
        rt::known(*Self::__at::<__traits_5836, __base_1_09c9, 2>(
            __base___visit_alt_Lambda_d43a___fmatrix.p(),
            __base_1_09c9::__variant_detail_index_const_ed213(__vs as *const __base_1_09c9),
        ))(__visitor, __base_1_09c9::__variant_detail___as_base_a5827(__vs as *mut __base_1_09c9));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_64f1(
        __visitor: *mut __dtor___destroy_Lambda<__traits_75ce>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_75ce, __base_1_c10e>,
    ) {
        rt::known(*Self::__at::<__traits_75ce, __base_1_c10e, 2>(
            __base___visit_alt_Lambda_64f1___fmatrix.p(),
            __base_1_c10e::__variant_detail_index_const_ed213(__vs as *const __base_1_c10e),
        ))(__visitor, __base_1_c10e::__variant_detail___as_base_a5827(__vs as *mut __base_1_c10e));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_cfbc(
        __visitor: *mut __dtor___destroy_Lambda<__traits_d2d6>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_d2d6, __base_1_d2eb>,
    ) {
        rt::known(*Self::__at::<__traits_d2d6, __base_1_d2eb, 2>(
            __base___visit_alt_Lambda_cfbc___fmatrix.p(),
            __base_1_d2eb::__variant_detail_index_const_ed213(__vs as *const __base_1_d2eb),
        ))(__visitor, __base_1_d2eb::__variant_detail___as_base_a5827(__vs as *mut __base_1_d2eb));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_b73f(
        __visitor: *mut __dtor___destroy_Lambda<__traits_83c0>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_83c0, __base_1_bf79>,
    ) {
        rt::known(*Self::__at::<__traits_83c0, __base_1_bf79, 2>(
            __base___visit_alt_Lambda_b73f___fmatrix.p(),
            __base_1_bf79::__variant_detail_index_const_ed213(__vs as *const __base_1_bf79),
        ))(__visitor, __base_1_bf79::__variant_detail___as_base_a5827(__vs as *mut __base_1_bf79));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_772c(
        __visitor: *mut __dtor___destroy_Lambda<__traits_2af9>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_2af9, __base_1_bb6b>,
    ) {
        rt::known(*Self::__at::<__traits_2af9, __base_1_bb6b, 2>(
            __base___visit_alt_Lambda_772c___fmatrix.p(),
            __base_1_bb6b::__variant_detail_index_const_ed213(__vs as *const __base_1_bb6b),
        ))(__visitor, __base_1_bb6b::__variant_detail___as_base_a5827(__vs as *mut __base_1_bb6b));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_c6f7(
        __visitor: *mut __dtor___destroy_Lambda<__traits_6db2>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_6db2, __base_1_022d>,
    ) {
        rt::known(*Self::__at::<__traits_6db2, __base_1_022d, 2>(
            __base___visit_alt_Lambda_c6f7___fmatrix.p(),
            __base_1_022d::__variant_detail_index_const_ed213(__vs as *const __base_1_022d),
        ))(__visitor, __base_1_022d::__variant_detail___as_base_a5827(__vs as *mut __base_1_022d));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_f936(
        __visitor: *mut __dtor___destroy_Lambda<__traits_96c0>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_96c0, __base_1_556e>,
    ) {
        rt::known(*Self::__at::<__traits_96c0, __base_1_556e, 2>(
            __base___visit_alt_Lambda_f936___fmatrix.p(),
            __base_1_556e::__variant_detail_index_const_ed213(__vs as *const __base_1_556e),
        ))(__visitor, __base_1_556e::__variant_detail___as_base_a5827(__vs as *mut __base_1_556e));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_add2(
        __visitor: *mut __dtor___destroy_Lambda<__traits_72b8>,
        __vs: *mut __variant_detail___dtor_ec50d<__traits_72b8, __base_1_5b56>,
    ) {
        rt::known(*Self::__at::<__traits_72b8, __base_1_5b56, 2>(
            __base___visit_alt_Lambda_add2___fmatrix.p(),
            __base_1_5b56::__variant_detail_index_const_ed213(__vs as *const __base_1_5b56),
        ))(__visitor, __base_1_5b56::__variant_detail___as_base_a5827(__vs as *mut __base_1_5b56));
    }
}

pub static __base___visit_alt_Lambda_4273___fmatrix: rt::Const<__Cr___farray_fn_2_ba7f4> =
    rt::Const::new(__Cr___farray_fn_2_ba7f4 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_1695
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_35c4>, *mut __base_1_6b92),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_35a8
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_35c4>, *mut __base_1_6b92),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_b73f___fmatrix: rt::Const<__Cr___farray_fn_2_a7292> =
    rt::Const::new(__Cr___farray_fn_2_a7292 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_4f64
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_83c0>, *mut __base_1_bf79),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_7778
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_83c0>, *mut __base_1_bf79),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_c6f7___fmatrix: rt::Const<__Cr___farray_fn_2_ff6e6> =
    rt::Const::new(__Cr___farray_fn_2_ff6e6 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_cc55
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_6db2>, *mut __base_1_022d),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_b504
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_6db2>, *mut __base_1_022d),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_add2___fmatrix: rt::Const<__Cr___farray_fn_2_4b293> =
    rt::Const::new(__Cr___farray_fn_2_4b293 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_fb90
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_72b8>, *mut __base_1_5b56),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_1d42
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_72b8>, *mut __base_1_5b56),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_ee18___fmatrix: rt::Const<__Cr___farray_fn_2_5a2ba> =
    rt::Const::new(__Cr___farray_fn_2_5a2ba {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_63e4
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_b1dd>, *mut __base_1_a0c7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_4fd3
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_b1dd>, *mut __base_1_a0c7),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_cfbc___fmatrix: rt::Const<__Cr___farray_fn_2_74d38> =
    rt::Const::new(__Cr___farray_fn_2_74d38 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_d4b9
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_d2d6>, *mut __base_1_d2eb),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_d894
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_d2d6>, *mut __base_1_d2eb),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_d43a___fmatrix: rt::Const<__Cr___farray_fn_2_326ac> =
    rt::Const::new(__Cr___farray_fn_2_326ac {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_4a11
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_5836>, *mut __base_1_09c9),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_3c1b
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_5836>, *mut __base_1_09c9),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_cc0b___fmatrix: rt::Const<__Cr___farray_fn_2_bfe84> =
    rt::Const::new(__Cr___farray_fn_2_bfe84 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_3189
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_271a>, *mut __base_1_3fdb),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_d417
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_271a>, *mut __base_1_3fdb),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_f936___fmatrix: rt::Const<__Cr___farray_fn_2_2b30f> =
    rt::Const::new(__Cr___farray_fn_2_2b30f {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_2059
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_96c0>, *mut __base_1_556e),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_3f9d
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_96c0>, *mut __base_1_556e),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_c24f___fmatrix: rt::Const<__Cr___farray_fn_2_499a3> =
    rt::Const::new(__Cr___farray_fn_2_499a3 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_da0e
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_a032>, *mut __base_1_ffd6),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_3869
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_a032>, *mut __base_1_ffd6),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_772c___fmatrix: rt::Const<__Cr___farray_fn_2_22a14> =
    rt::Const::new(__Cr___farray_fn_2_22a14 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_acd6
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_2af9>, *mut __base_1_bb6b),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_d993
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_2af9>, *mut __base_1_bb6b),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_64f1___fmatrix: rt::Const<__Cr___farray_fn_2_79d45> =
    rt::Const::new(__Cr___farray_fn_2_79d45 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_5ae9
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_75ce>, *mut __base_1_c10e),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_2a5f
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_75ce>, *mut __base_1_c10e),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_4822___fmatrix: rt::Const<__Cr___farray_fn_2_e7153> =
    rt::Const::new(__Cr___farray_fn_2_e7153 {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_9c8f
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_93c5>, *mut __base_1_35f7),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_203f
                    as unsafe fn(*mut __dtor___destroy_Lambda<__traits_93c5>, *mut __base_1_35f7),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_f239___fmatrix: rt::Const<__Cr___farray_fn_2_132ec> =
    rt::Const::new(__Cr___farray_fn_2_132ec {
        __buf_: [
            Some(
                __visitation___base___dispatcher_0b739::<0>::__dispatch_Lambda_ref_d956
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_Ok__string_Err__TemporalError>,
                        *mut __base_1_Ok__string_Err__TemporalError,
                    ),
            ),
            Some(
                __visitation___base___dispatcher_0b739::<1>::__dispatch_Lambda_ref_4e58
                    as unsafe fn(
                        *mut __dtor___destroy_Lambda<__traits_Ok__string_Err__TemporalError>,
                        *mut __base_1_Ok__string_Err__TemporalError,
                    ),
            ),
        ],
    });

impl __visitation___base {
    #[inline]
    pub unsafe fn __at<T: Copy, U: Copy, const _Np: usize>(
        __elems: *const __farray<Option<unsafe fn(*mut __dtor___destroy_Lambda<T>, *mut U)>, _Np>,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor___destroy_Lambda<T>, *mut U)> {
        __farray::<Option<unsafe fn(*mut __dtor___destroy_Lambda<T>, *mut U)>, _Np>::op_index(__elems, __index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __visitation___base___dispatcher_281e9<const _Is0: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __visitation___base___dispatcher_0b739<const _Is0: usize> {
    pub _empty: u8,
}

impl __visitation___base___dispatcher_281e9<0> {
    #[inline]
    pub unsafe fn __dispatch_6709(
        __f: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
        __vs: *const __base_0_monostate_f173,
        __vs_3: *const __base_0_monostate_f173,
    ) -> bool {
        __invoke_1f66(__f, *__access___base::__get_alt_0_fed7(__vs), *__access___base::__get_alt_0_fed7(__vs_3))
    }
}

impl __visitation___base___dispatcher_0b739<0> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d956(
        __f: *mut __dtor___destroy_Lambda<__traits_Ok__string_Err__TemporalError>,
        __vs: *mut __base_1_Ok__string_Err__TemporalError,
    ) {
        __invoke_Lambda___alt_0_Ok__string_ref(__f, __access___base::__access___get_alt_T_488_d1077::<string>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_9c8f(
        __f: *mut __dtor___destroy_Lambda<__traits_93c5>,
        __vs: *mut __base_1_35f7,
    ) {
        __invoke_Lambda_c04e(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_Duration>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_63e4(
        __f: *mut __dtor___destroy_Lambda<__traits_b1dd>,
        __vs: *mut __base_1_a0c7,
    ) {
        __invoke_Lambda_c9f1(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_Instant>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1695(
        __f: *mut __dtor___destroy_Lambda<__traits_35c4>,
        __vs: *mut __base_1_6b92,
    ) {
        __invoke_Lambda_b927(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_ParsedDate>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_da0e(
        __f: *mut __dtor___destroy_Lambda<__traits_a032>,
        __vs: *mut __base_1_ffd6,
    ) {
        __invoke_Lambda_9975(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_ParsedDateTime>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3189(
        __f: *mut __dtor___destroy_Lambda<__traits_271a>,
        __vs: *mut __base_1_3fdb,
    ) {
        __invoke_Lambda_c81c(
            __f,
            __access___base::__access___get_alt_T_488_d1077::<unique_ptr_ParsedZonedDateTime>(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4a11(
        __f: *mut __dtor___destroy_Lambda<__traits_5836>,
        __vs: *mut __base_1_09c9,
    ) {
        __invoke_Lambda_afae(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_PlainDate>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5ae9(
        __f: *mut __dtor___destroy_Lambda<__traits_75ce>,
        __vs: *mut __base_1_c10e,
    ) {
        __invoke_Lambda_dcd6(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_PlainDateTime>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d4b9(
        __f: *mut __dtor___destroy_Lambda<__traits_d2d6>,
        __vs: *mut __base_1_d2eb,
    ) {
        __invoke_Lambda_9c53(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_PlainMonthDay>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4f64(
        __f: *mut __dtor___destroy_Lambda<__traits_83c0>,
        __vs: *mut __base_1_bf79,
    ) {
        __invoke_Lambda_124f(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_PlainTime>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_acd6(
        __f: *mut __dtor___destroy_Lambda<__traits_2af9>,
        __vs: *mut __base_1_bb6b,
    ) {
        __invoke_Lambda_0642(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_PlainYearMonth>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_cc55(
        __f: *mut __dtor___destroy_Lambda<__traits_6db2>,
        __vs: *mut __base_1_022d,
    ) {
        __invoke_Lambda_85ed(
            __f,
            __access___base::__access___get_alt_T_488_4179b::<
                Ok_<unique_ptr_Provider>,
                Err_<monostate>,
                __union_1_1_Err__monostate,
            >(__vs),
        );
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2059(
        __f: *mut __dtor___destroy_Lambda<__traits_96c0>,
        __vs: *mut __base_1_556e,
    ) {
        __invoke_Lambda_764b(__f, __access___base::__access___get_alt_T_488_d1077::<unique_ptr_ZonedDateTime>(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fb90(
        __f: *mut __dtor___destroy_Lambda<__traits_72b8>,
        __vs: *mut __base_1_5b56,
    ) {
        __invoke_Lambda_cb09(__f, __access___base::__access___get_alt_T_488_d1077::<temporal_rs_OwnedRelativeTo>(__vs));
    }
}

impl __visitation___base___dispatcher_281e9<1> {
    #[inline]
    pub unsafe fn __dispatch_83b7(
        __f: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
        __vs: *const __base_0_monostate_f173,
        __vs_3: *const __base_0_monostate_f173,
    ) -> bool {
        __invoke___value_visitor___convert_to_bool_equal_to_ref::<1>(
            __f,
            *__access___base::__get_alt_1_2908(__vs),
            *__access___base::__get_alt_1_2908(__vs_3),
        )
    }
}

impl __visitation___base___dispatcher_0b739<1> {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4e58(
        __f: *mut __dtor___destroy_Lambda<__traits_Ok__string_Err__TemporalError>,
        __vs: *mut __base_1_Ok__string_Err__TemporalError,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_203f(
        __f: *mut __dtor___destroy_Lambda<__traits_93c5>,
        __vs: *mut __base_1_35f7,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4fd3(
        __f: *mut __dtor___destroy_Lambda<__traits_b1dd>,
        __vs: *mut __base_1_a0c7,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_35a8(
        __f: *mut __dtor___destroy_Lambda<__traits_35c4>,
        __vs: *mut __base_1_6b92,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3869(
        __f: *mut __dtor___destroy_Lambda<__traits_a032>,
        __vs: *mut __base_1_ffd6,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d417(
        __f: *mut __dtor___destroy_Lambda<__traits_271a>,
        __vs: *mut __base_1_3fdb,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3c1b(
        __f: *mut __dtor___destroy_Lambda<__traits_5836>,
        __vs: *mut __base_1_09c9,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2a5f(
        __f: *mut __dtor___destroy_Lambda<__traits_75ce>,
        __vs: *mut __base_1_c10e,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d894(
        __f: *mut __dtor___destroy_Lambda<__traits_d2d6>,
        __vs: *mut __base_1_d2eb,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_7778(
        __f: *mut __dtor___destroy_Lambda<__traits_83c0>,
        __vs: *mut __base_1_bf79,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d993(
        __f: *mut __dtor___destroy_Lambda<__traits_2af9>,
        __vs: *mut __base_1_bb6b,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_b504(
        __f: *mut __dtor___destroy_Lambda<__traits_6db2>,
        __vs: *mut __base_1_022d,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3f9d(
        __f: *mut __dtor___destroy_Lambda<__traits_96c0>,
        __vs: *mut __base_1_556e,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1d42(
        __f: *mut __dtor___destroy_Lambda<__traits_72b8>,
        __vs: *mut __base_1_5b56,
    ) {
    }
}

impl __visitation___base___dispatcher_281e9<2> {
    #[inline]
    pub unsafe fn __dispatch_d251(
        __f: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
        __vs: *const __base_0_monostate_f173,
        __vs_3: *const __base_0_monostate_f173,
    ) -> bool {
        __invoke___value_visitor___convert_to_bool_equal_to_ref::<2>(
            __f,
            *__access___base::__get_alt_2_2e74(__vs),
            *__access___base::__get_alt_2_2e74(__vs_3),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __visitation___variant {
    pub _empty: u8,
}

impl __visitation___variant {
    #[inline]
    pub unsafe fn __visit_alt_at_b2b4(
        __index: usize,
        __visitor: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
        __vs: *const variant_monostate_1e5d,
        __vs_4: *const variant_monostate_1e5d,
    ) -> bool {
        __visitation___base::__visit_alt_at_9e26(
            __index,
            __visitor,
            &raw const (*__vs).__impl_,
            &raw const (*__vs_4).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __visit_value_at_c3aa(
        __index: usize,
        __visitor: *mut __convert_to_bool<__Cr_equal_to_ba65a>,
        __vs: *const variant_monostate_1e5d,
        __vs_4: *const variant_monostate_1e5d,
    ) -> bool {
        Self::__visit_alt_at_b2b4(
            __index,
            &mut Self::__make_value_visitor::<__Cr_equal_to_ba65a>(__visitor),
            __vs,
            __vs_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant___value_visitor<_Visitor> {
    pub __visitor: *mut _Visitor,
}

impl __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>> {
    #[inline]
    pub unsafe fn call_b1eb(this: *const Self, __alts: __alt<0, monostate>, __alts_2: __alt<0, monostate>) -> bool {
        __invoke_d52c(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, __alts: __alt<N, u8>, __alts_2: __alt<N, u8>) -> bool {
        __invoke___convert_to_bool_equal_to_ref(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }
}

impl __visitation___variant {
    #[inline]
    pub unsafe fn __make_value_visitor<T: Copy>(
        __visitor: *mut __convert_to_bool<T>,
    ) -> __variant___value_visitor<__convert_to_bool<T>> {
        __variant___value_visitor::<__convert_to_bool<T>> { __visitor }
    }
}

// Adding semi-colons in macro expansions helps clang-format to do a better job.
// This macro is used to avoid compilation errors due to "stray" semi-colons.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt<const _Index: usize, _Tp> {
    pub __value: _Tp,
}

#[cfg(feature = "unittests")]
impl<const _Index: usize> __alt<_Index, CopyableAny> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_6f529(this: *mut Self) { CopyableAny::dtor(&raw mut (*this).__value); }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_CopyableAny_ref_684_a495f(
        p1: in_place_t,
        __args: *const CopyableAny,
    ) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_11b81(__args) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_CopyableAny_ref_684_fcd77(
        p1: in_place_t,
        __args: *mut CopyableAny,
    ) -> Self {
        Self { __value: CopyableAny::internal_new_CopyableAny_ref_1c830(__args) }
    }
}

pub type __alt_0_tuple_ElementOfImplCorpusType = __alt<0, __Cr_tuple_39ed7<usize>>;

#[cfg(feature = "unittests")]
impl<const _Index: usize> __alt<_Index, tuple_7018> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_195e1(this: *mut Self) {
        tuple_7018::__Cr_dtor_2229c(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_t_tuple_7018_ref_684_af98d(
        this: *mut Self,
        p1: in_place_t,
        __args: *const tuple_7018,
    ) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_376aa(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_t_tuple_7018_ref_684_9dc83(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut tuple_7018,
    ) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_8c52f(&raw mut (*this).__value, __args);
    }
}

#[cfg(feature = "unittests")]
pub type __alt_0_3cbf = __alt<0, __Cr_tuple_39ed7<variant_09ab>>;

pub type __alt_0_Ok__bool = __alt<0, Ok_<bool>>;

pub type __alt_0_Ok__f64 = __alt<0, Ok_<f64>>;

pub type __alt_0_Ok__isize = __alt<0, Ok_<isize>>;

pub type __alt_0_Ok__i8 = __alt<0, Ok_<i8>>;

pub type __alt_0_Ok__string = __alt<0, Ok_<string>>;

impl __alt_0_Ok__string {
    #[inline]
    pub unsafe fn __variant_detail_dtor_d6fc4(this: *mut Self) {
        Ok_::<string>::diplomat_dtor_c9d48(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn ctor_Ok__string(this: *mut Self, p1: in_place_t, __args: *mut Ok_<string>) {
        Ok_::<string>::ctor_Ok__string_ref(&raw mut (*this).__value, __args);
    }
}

pub type __alt_0_Ok__unique_ptr_Duration = __alt<0, Ok_<unique_ptr_Duration>>;

impl __alt_0_Ok__unique_ptr_Duration {
    #[inline]
    pub unsafe fn __variant_detail_dtor_4d17d(this: *mut Self) {
        Ok_::<unique_ptr_Duration>::diplomat_dtor_fa5d0(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_Instant = __alt<0, Ok_<unique_ptr_Instant>>;

impl __alt_0_Ok__unique_ptr_Instant {
    #[inline]
    pub unsafe fn __variant_detail_dtor_b6bd0(this: *mut Self) {
        Ok_::<unique_ptr_Instant>::diplomat_dtor_7c4e7(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_ParsedDate = __alt<0, Ok_<unique_ptr_ParsedDate>>;

impl __alt_0_Ok__unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn __variant_detail_dtor_cca25(this: *mut Self) {
        Ok_::<unique_ptr_ParsedDate>::diplomat_dtor_5a2b0(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_ParsedDateTime = __alt<0, Ok_<unique_ptr_ParsedDateTime>>;

impl __alt_0_Ok__unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn __variant_detail_dtor_a4be3(this: *mut Self) {
        Ok_::<unique_ptr_ParsedDateTime>::diplomat_dtor_9eefe(&raw mut (*this).__value);
    }
}

pub type __alt_0_cfa0 = __alt<0, Ok_<unique_ptr_ParsedZonedDateTime>>;

impl __alt_0_cfa0 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_99a93(this: *mut Self) {
        Ok_::<unique_ptr_ParsedZonedDateTime>::diplomat_dtor_6a88a(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_PlainDate = __alt<0, Ok_<unique_ptr_PlainDate>>;

impl __alt_0_Ok__unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn __variant_detail_dtor_728ec(this: *mut Self) {
        Ok_::<unique_ptr_PlainDate>::diplomat_dtor_fc63c(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_PlainDateTime = __alt<0, Ok_<unique_ptr_PlainDateTime>>;

impl __alt_0_Ok__unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn __variant_detail_dtor_f085b(this: *mut Self) {
        Ok_::<unique_ptr_PlainDateTime>::diplomat_dtor_9b34d(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_PlainMonthDay = __alt<0, Ok_<unique_ptr_PlainMonthDay>>;

impl __alt_0_Ok__unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn __variant_detail_dtor_38903(this: *mut Self) {
        Ok_::<unique_ptr_PlainMonthDay>::diplomat_dtor_ea2d2(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_PlainTime = __alt<0, Ok_<unique_ptr_PlainTime>>;

impl __alt_0_Ok__unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn __variant_detail_dtor_60236(this: *mut Self) {
        Ok_::<unique_ptr_PlainTime>::diplomat_dtor_2cccf(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_PlainYearMonth = __alt<0, Ok_<unique_ptr_PlainYearMonth>>;

impl __alt_0_Ok__unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn __variant_detail_dtor_73dc1(this: *mut Self) {
        Ok_::<unique_ptr_PlainYearMonth>::diplomat_dtor_a043a(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_Provider = __alt<0, Ok_<unique_ptr_Provider>>;

impl __alt_0_Ok__unique_ptr_Provider {
    #[inline]
    pub unsafe fn __variant_detail_dtor_da680(this: *mut Self) {
        Ok_::<unique_ptr_Provider>::diplomat_dtor_8de47(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__unique_ptr_ZonedDateTime = __alt<0, Ok_<unique_ptr_ZonedDateTime>>;

impl __alt_0_Ok__unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn __variant_detail_dtor_fb192(this: *mut Self) {
        Ok_::<unique_ptr_ZonedDateTime>::diplomat_dtor_0269d(&raw mut (*this).__value);
    }
}

pub type __alt_0_Ok__OwnedRelativeTo = __alt<0, Ok_<temporal_rs_OwnedRelativeTo>>;

impl __alt_0_Ok__OwnedRelativeTo {
    #[inline]
    pub unsafe fn __variant_detail_dtor_36d5b(this: *mut Self) {
        Ok_::<temporal_rs_OwnedRelativeTo>::diplomat_dtor_8db79(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo(p1: in_place_t, __args: *mut Ok_<temporal_rs_OwnedRelativeTo>) -> Self {
        Self { __value: Ok_::<temporal_rs_OwnedRelativeTo>::new_Ok__OwnedRelativeTo_ref(__args) }
    }
}

pub type __alt_0_Ok__TimeZone = __alt<0, Ok_<temporal_rs_TimeZone>>;

pub type __alt_0_Local_WasmModuleObject = __alt<0, Local<WasmModuleObject>>;

pub type __alt_0_PageIterator = __alt<0, PageIteratorImpl<NormalPage, *mut NormalPage>>;

pub type __variant_detail___alt_0_Wildcard_9161b = __alt<0, OptionMatch_Wildcard<u8>>;

pub type __variant_detail___alt_0_Wildcard_02869 = __alt<0, OptionMatch_Wildcard<RegisterRepresentation>>;

pub type __variant_detail___alt_0_Wildcard_58f83 = __alt<0, OptionMatch_Wildcard<WordRepresentation>>;

pub type __variant_detail___alt_0_Wildcard_d8dbc = __alt<0, ValueMatch_Wildcard<FloatWithBits<32>>>;

pub type __variant_detail___alt_0_Wildcard_64044 = __alt<0, ValueMatch_Wildcard<WordWithBits<32>>>;

pub type __variant_detail___alt_0_Wildcard_5cfc1 = __alt<0, ValueMatch_Wildcard<WordWithBits<64>>>;

impl<const _Index: usize, T: Copy> __alt<_Index, __Cr_list_f801f<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_6d793(this: *mut Self) {
        __Cr_list_f801f::<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>::__Cr_dtor_abdb5(
            &raw mut (*this).__value,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_t_T_684_22b61(
        this: *mut Self,
        p1: in_place_t,
        __args: *const __Cr_list_f801f<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>,
    ) where
        __allocation_guard<allocator<__list_node<__Cr_tuple_39ed7<T>>>, __list_node<__Cr_tuple_39ed7<T>>>: rt::Destroy,
    {
        __Cr_list_f801f::<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>::__Cr_ctor_T_f7d39(
            &raw mut (*this).__value,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_t_T_684_47f0b(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_list_f801f<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>,
    ) {
        __Cr_list_f801f::<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>::__Cr_ctor_T_4486f(
            &raw mut (*this).__value,
            __args,
        );
    }
}

pub type __alt_1_pair_Register_ValueKind = __alt<1, pair<Register, ValueKind>>;

impl<const _Index: usize> __alt<_Index, string> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_8b669(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).__value); }

    #[inline]
    pub unsafe fn ctor_in_place_t_string_ref_684(this: *mut Self, p1: in_place_t, __args: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__value, __args);
    }
}

#[cfg(feature = "unittests")]
pub type __alt_1_tuple_list_CopyableAny = __alt<1, __Cr_tuple_39ed7<list_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __alt_1_67f6 = __alt<1, __Cr_tuple_39ed7<list_c801>>;

pub type __alt_1_3b78 = __alt<1, __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

impl<const _Index: usize, T: Copy> __alt<_Index, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_8b599(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_t_T_684_ed2f1(
        this: *mut Self,
        p1: in_place_t,
        __args: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*this).__value, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_T_684_669e5(
        p1: in_place_t,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self { __value: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(__args) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_684_e346b(p1: in_place_t) -> Self {
        Self { __value: __Cr_vector_a38e9::<T, allocator<T>>::new() }
    }
}

pub type __alt_1_Err__monostate = __alt<1, Err_<monostate>>;

pub type __alt_1_Err__TemporalError = __alt<1, Err_<temporal_rs_TemporalError>>;

pub type __alt_1_Local_Value = __alt<1, Local<Value>>;

pub type __alt_1_LargePageIterator = __alt<1, PageIteratorImpl<LargePage, *mut LargePage>>;

#[cfg(feature = "unittests")]
pub type __alt_2_81b2 = __alt<2, __Cr_tuple_39ed7<list_tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __alt_2_56a9 = __alt<2, __Cr_tuple_39ed7<tuple_f893>>;

impl<const _Index: usize, _Tp: Copy> __alt<_Index, _Tp> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_T_684_07019(p1: in_place_t, __args: _Tp) -> Self {
        Self { __value: __args }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_T_684_64c2f(p1: in_place_t, __args: *mut _Tp) -> Self {
        Self { __value: *__args }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_T_684_abd05(p1: in_place_t, __args: *const _Tp) -> Self {
        Self { __value: *__args }
    }
}

impl<T: Copy> __alt<0, Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_T_684_b71a5(
        p1: in_place_t,
        __args: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self { __value: Ok_::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::diplomat_new_T_7eb89(__args) }
    }
}

impl<const _Index: usize, T: Copy> __alt<_Index, __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_t_T_684_c35fd(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __Cr_tuple_39ed7::<__Cr_list_f801f<T, allocator<T>>>::ctor(&raw mut (*this).__value, __args);
    }
}

impl __alt<2, *mut OpIndex> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_t_T_684_473b9<T: Copy>(p1: in_place_t, __args: *mut V<T>) -> Self {
        Self { __value: __args as *mut OpIndex }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_b9c77<const _DestructibleTrait: i32, const _Index: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_ee079<const _Index: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __tail: __variant_detail___union_185af<N, _Types1, M>,
    pub _of: std::marker::PhantomData<_Types0>,
}

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __variant_detail___union_ee079<_Index, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<_Index, _Types0> { &raw const *self as *mut __alt<_Index, _Types0> }
}

pub type __union_0_0_i8_ElementOfImplCorpusType = __variant_detail___union_ee079<0, i8, ElementOfImplCorpusType, 1, 2>;

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __variant_detail___union_ee079<_Index, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_724_6fb9b(
        p1: in_place_index_t<1>,
        __args: _Types1,
    ) -> Self {
        Self {
            __tail:
                __variant_detail___union_185af::<N, _Types1, M>::__variant_detail_new_in_place_index_t_0_T_724_575b1(
                    in_place_index_0,
                    __args,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let mut this =
            Self { __tail: rt::room::<__variant_detail___union_185af<N, _Types1, M>>(), _of: std::marker::PhantomData };
        *this.__head() = __alt::<_Index, _Types0>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_724_bd8ab(
        p1: in_place_index_t<1>,
        __args: *mut _Types1,
    ) -> Self {
        Self {
            __tail:
                __variant_detail___union_185af::<N, _Types1, M>::__variant_detail_new_in_place_index_t_0_T_724_11227(
                    in_place_index_0,
                    __args,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_7b3af<const _Index: usize, _Types0, _Types1, _Types2, T> {
    pub __tail: T,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    __variant_detail___union_7b3af<_Index, _Types0, _Types1, _Types2, T>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<_Index, _Types0> { &raw const *self as *mut __alt<_Index, _Types0> }
}

#[cfg(feature = "unittests")]
pub type __union_0_0_47b5 =
    __variant_detail___union_7b3af<0, ElementOfImplCorpusType, ElementOfImplCorpusType, tuple_cefd, __union_0_1_4488>;

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy>
    __variant_detail___union_7b3af<
        0,
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___union_ee079<1, _Types1, _Types2, 2, 3>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_724_50fdb(
        p1: in_place_index_t<1>,
        __args: _Types1,
    ) -> Self {
        Self {
            __tail: __variant_detail___union_ee079::<1, _Types1, _Types2, 2, 3>::new(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let mut this = Self {
            __tail: rt::room::<__variant_detail___union_ee079<1, _Types1, _Types2, 2, 3>>(),
            _of: std::marker::PhantomData,
        };
        *this.__head() = __alt::<0, _Types0>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_39f7b<const _Index: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __head: __alt<_Index, _Types0>,
    pub _of: std::marker::PhantomData<_Types1>,
}

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __variant_detail___union_39f7b<_Index, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __variant_detail___union_185af<N, _Types1, M> {
        &raw const *self as *mut __variant_detail___union_185af<N, _Types1, M>
    }
}

pub type __union_0_0_ElementOfImplCorpusType_i32 =
    __variant_detail___union_39f7b<0, ElementOfImplCorpusType, i32, 1, 2>;

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __variant_detail___union_39f7b<_Index, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        let mut this = Self { __head: rt::room::<__alt<_Index, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() =
            __variant_detail___union_185af::<N, _Types1, M>::__variant_detail_new_in_place_index_t_0_T_724_575b1(
                in_place_index_0,
                __args,
            );
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_724_04623(
        p1: in_place_index_t<0>,
        __args: *mut _Types0,
    ) -> Self {
        Self {
            __head: __alt::<_Index, _Types0>::__variant_detail_new_in_place_t_T_684_64c2f(in_place, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy> __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_724_b10a5(
        p1: in_place_index_t<0>,
        __args: _Types0,
    ) -> Self {
        Self {
            __head: __alt::<0, _Types0>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __union_0_0_ElementOfImplCorpusType_u32 =
    __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>;

pub type __union_0_0_ExitCodeT_SignalT = __variant_detail___union_39f7b<0, i32, i32, 1, 2>;

pub type __union_0_0_i32_pair_Register_ValueKind =
    __variant_detail___union_39f7b<0, i32, pair<Register, ValueKind>, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_monostate_f731 {
    pub __dummy: i8,
}

impl __union_0_0_monostate_f731 {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, monostate> { &raw const *self as *mut __alt<0, monostate> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_038a { &raw const *self as *mut __union_0_1_038a }
}

impl __union_0_0_monostate_f731 {
    #[inline]
    pub unsafe fn new_1_CompareOperationHint_ref(p1: in_place_index_t<1>, __args: CompareOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__tail() = __union_0_1_038a::new_CompareOperationHint_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_BinaryOperationHint_ref(p1: in_place_index_t<2>, __args: BinaryOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__tail() = __union_0_1_038a::new_1_BinaryOperationHint_ref(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_monostate(p1: in_place_index_t<0>, __args: monostate) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt::<0, monostate>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }
}

#[cfg(feature = "unittests")]
pub type __union_0_0_151a = __variant_detail___union_ee079<0, __Cr_tuple_39ed7<usize>, tuple_7caf, 1, 2>;

#[cfg(feature = "unittests")]
pub type __union_0_0_d626 =
    __variant_detail___union_39f7b<0, __Cr_tuple_39ed7<variant_09ab>, __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, 1, 2>;

pub type __union_0_0_Ok__bool_Err__TemporalError =
    __variant_detail___union_ee079<0, Ok_<bool>, Err_<temporal_rs_TemporalError>, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_c272f<_Types0> {
    pub bytes: [u64; 4],
    pub _of: std::marker::PhantomData<_Types0>,
}

impl<_Types0: Copy> __variant_detail___union_c272f<_Types0> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, _Types0> { &raw const *self as *mut __alt<0, _Types0> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_Err__TemporalError {
        &raw const *self as *mut __union_0_1_Err__TemporalError
    }
}

impl<T: Copy> __variant_detail___union_c272f<Ok_<T>> {
    #[inline]
    pub unsafe fn new_in_place_index_t_1(
        p1: in_place_index_t<1>,
        __args: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__tail() = __union_0_1_Err__TemporalError::__variant_detail_new_in_place_index_t_0_T_724_11227(
            in_place_index_0,
            __args,
        );
        this
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>, __args: Ok_<T>) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, Ok_<T>>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }
}

pub type __union_0_0_Ok__i8_Err__TemporalError =
    __variant_detail___union_ee079<0, Ok_<i8>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_0_0_Ok__TimeZone_d7b8 =
    __variant_detail___union_ee079<0, Ok_<temporal_rs_TimeZone>, Err_<temporal_rs_TemporalError>, 1, 2>;

impl __union_0_0_Ok__TimeZone_d7b8 {
    #[inline]
    pub unsafe fn new_Ok__TimeZone(p1: in_place_index_t<0>, __args: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_Err__TemporalError), _of: std::marker::PhantomData };
        *this.__head() = __alt_0_Ok__TimeZone::__variant_detail_new_in_place_t_T_684_64c2f(in_place, __args);
        this
    }
}

pub type __union_0_0_cb65 = __variant_detail___union_39f7b<0, Local<WasmModuleObject>, Local<Value>, 1, 2>;

pub type __union_0_0_078a = __variant_detail___union_7b3af<
    0,
    DelayedCounterUpdates_HistogramUpdate,
    DelayedCounterUpdates_TimedHistogramUpdate,
    DelayedCounterUpdates_StatsCounterUpdate,
    __union_0_1_b4ed,
>;

impl __union_0_0_078a {
    #[inline]
    pub unsafe fn new_1_TimedHistogramUpdate(
        p1: in_place_index_t<1>,
        __args: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self {
            __tail: __union_0_1_b4ed::__variant_detail_new_in_place_index_t_0_T_724_04623(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2_StatsCounterUpdate(
        p1: in_place_index_t<2>,
        __args: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self {
            __tail: __union_0_1_b4ed::new_1_StatsCounterUpdate(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_HistogramUpdate(
        p1: in_place_index_t<0>,
        __args: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_b4ed), _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, DelayedCounterUpdates_HistogramUpdate>::__variant_detail_new_in_place_t_T_684_64c2f(
            in_place, __args,
        );
        this
    }
}

pub type __union_0_0_PageIterator_22c9 = __variant_detail___union_39f7b<
    0,
    PageIteratorImpl<NormalPage, *mut NormalPage>,
    PageIteratorImpl<LargePage, *mut LargePage>,
    1,
    2,
>;

pub type __union_0_0_Zone_ptr_c1ff = __variant_detail___union_39f7b<0, *mut Zone, *mut AccountingAllocator, 1, 2>;

pub type __union_0_0_Wildcard_d78d =
    __variant_detail___union_7b3af<0, OptionMatch_Wildcard<u8>, u8, *mut u8, __union_0_1_Assumption_Assumption_ptr>;

pub type __union_0_0_Wildcard_04cc = __variant_detail___union_7b3af<
    0,
    OptionMatch_Wildcard<RegisterRepresentation>,
    RegisterRepresentation,
    *mut RegisterRepresentation,
    __union_0_1_17ff,
>;

impl<_Types1: Copy>
    __variant_detail___union_7b3af<
        0,
        OptionMatch_Wildcard<_Types1>,
        _Types1,
        *mut _Types1,
        __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, __args: *mut _Types1) -> Self {
        Self { __tail: __variant_detail___union_ee079::<1, _Types1, *mut _Types1, 2, 3>::__variant_detail_new_in_place_index_t_1_T_724_6fb9b(in_place_index_1, __args), _of: std::marker::PhantomData }
    }
}

pub type __union_0_0_Wildcard_5c96 = __variant_detail___union_7b3af<
    0,
    OptionMatch_Wildcard<WordRepresentation>,
    WordRepresentation,
    *mut WordRepresentation,
    __union_0_1_b154,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_a5a5b<_Types0, _Types3> {
    pub __tail: __variant_detail___union_7b3af<
        1,
        OpIndex,
        *mut OpIndex,
        _Types3,
        __variant_detail___union_39f7b<2, *mut OpIndex, _Types3, 3, 4>,
    >,
    pub _of: std::marker::PhantomData<(_Types0, _Types3)>,
}

impl<_Types0: Copy, _Types3: Copy> __variant_detail___union_a5a5b<_Types0, _Types3> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<0, _Types0> { &raw const *self as *mut __alt<0, _Types0> }
}

pub type __union_0_0_Wildcard_9561 = __variant_detail___union_a5a5b<ValueMatch_Wildcard<FloatWithBits<32>>, f32>;

impl<T: Copy, _Types3: Copy> __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3> {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<2>, __args: *mut V<T>) -> Self {
        Self {
            __tail: __variant_detail___union_7b3af::<
                1,
                OpIndex,
                *mut OpIndex,
                _Types3,
                __variant_detail___union_39f7b<2, *mut OpIndex, _Types3, 3, 4>,
            >::__variant_detail_new_in_place_index_t_1_T_724_fdcf3::<T>(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __union_0_0_Wildcard_OpIndex_OpIndex_ptr = __variant_detail___union_7b3af<
    0,
    ValueMatch_Word_0_Wildcard,
    OpIndex,
    *mut OpIndex,
    __union_0_1_OpIndex_OpIndex_ptr,
>;

impl __union_0_0_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_2_V_Word_ptr_ref(p1: in_place_index_t<2>, __args: *mut V<Word>) -> Self {
        Self {
            __tail: __union_0_1_OpIndex_OpIndex_ptr::new_1_V_Word_ptr_ref(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __union_0_0_Wildcard_ca23 = __variant_detail___union_a5a5b<ValueMatch_Wildcard<WordWithBits<32>>, u32>;

impl __union_0_0_Wildcard_ca23 {
    #[inline]
    pub unsafe fn new_3_u32_ref(p1: in_place_index_t<3>, __args: u32) -> Self {
        Self {
            __tail: __union_0_1_OpIndex_OpIndex_ptr_u32::new_2_u32_ref(in_place_index_2, __args),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __union_0_0_Wildcard_37b1 = __variant_detail___union_a5a5b<ValueMatch_Wildcard<WordWithBits<64>>, usize>;

pub type __union_0_0_GenericKind_u32 = __variant_detail___union_39f7b<0, GenericKind, u32, 1, 2>;

pub type __union_0_0_WasmValue_PrintSymbol = __variant_detail___union_39f7b<0, WasmValue, i32, 1, 2>;

#[cfg(feature = "unittests")]
pub type __union_0_0_NumType_RefType = __variant_detail___union_ee079<0, NumType, RefType, 1, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_185af<const _Index: usize, _Types0, const N: usize> {
    pub __head: __alt<_Index, _Types0>,
}

impl<const _Index: usize, _Types0: Copy, const N: usize> __variant_detail___union_185af<_Index, _Types0, N> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __variant_detail___union_b9c77<0, N> {
        &raw const *self as *mut __variant_detail___union_b9c77<0, N>
    }
}

pub type __union_0_1_PrintSymbol = __variant_detail___union_185af<1, i32, 2>;

impl<const _Index: usize, _Types0: Copy, const N: usize> __variant_detail___union_185af<_Index, _Types0, N> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_724_575b1(
        p1: in_place_index_t<0>,
        __args: _Types0,
    ) -> Self {
        Self { __head: __alt::<_Index, _Types0>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_724_11227(
        p1: in_place_index_t<0>,
        __args: *mut _Types0,
    ) -> Self {
        Self { __head: __alt::<_Index, _Types0>::__variant_detail_new_in_place_t_T_684_64c2f(in_place, __args) }
    }
}

#[cfg(feature = "unittests")]
pub type __union_0_1_4488 = __variant_detail___union_ee079<1, ElementOfImplCorpusType, tuple_cefd, 2, 3>;

pub type __union_0_1_ElementOfImplCorpusType = __variant_detail___union_185af<1, ElementOfImplCorpusType, 2>;

pub type __union_0_1_pair_Register_ValueKind = __variant_detail___union_185af<1, pair<Register, ValueKind>, 2>;

pub type __union_0_1_69e4 = __variant_detail___union_185af<1, __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, 2>;

#[cfg(feature = "unittests")]
pub type __union_0_1_2f91 = __variant_detail___union_185af<1, tuple_7caf, 2>;

pub type __union_0_1_Err__TemporalError = __variant_detail___union_185af<1, Err_<temporal_rs_TemporalError>, 2>;

pub type __union_0_1_u32 = __variant_detail___union_185af<1, u32, 2>;

pub type __union_0_1_Local_Value = __variant_detail___union_185af<1, Local<Value>, 2>;

pub type __union_0_1_AccountingAllocator_ptr = __variant_detail___union_185af<1, *mut AccountingAllocator, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_038a {
    pub __dummy: i8,
}

impl __union_0_1_038a {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<1, u8> { &raw const *self as *mut __alt<1, u8> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2_BinaryOperationHint {
        &raw const *self as *mut __union_0_2_BinaryOperationHint
    }
}

impl __union_0_1_038a {
    #[inline]
    pub unsafe fn new_1_BinaryOperationHint_ref(p1: in_place_index_t<1>, __args: BinaryOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__tail() = __union_0_2_BinaryOperationHint::new_BinaryOperationHint_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CompareOperationHint_ref(p1: in_place_index_t<0>, __args: CompareOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt::<1, u8>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }
}

pub type __union_0_1_b4ed = __variant_detail___union_39f7b<
    1,
    DelayedCounterUpdates_TimedHistogramUpdate,
    DelayedCounterUpdates_StatsCounterUpdate,
    2,
    3,
>;

impl __union_0_1_b4ed {
    #[inline]
    pub unsafe fn new_1_StatsCounterUpdate(
        p1: in_place_index_t<1>,
        __args: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        let mut this = Self {
            __head: rt::room!(__alt<1, DelayedCounterUpdates_TimedHistogramUpdate>),
            _of: std::marker::PhantomData,
        };
        *this.__tail() = __union_0_2_StatsCounterUpdate::__variant_detail_new_in_place_index_t_0_T_724_11227(
            in_place_index_0,
            __args,
        );
        this
    }
}

pub type __union_0_1_LargePageIterator =
    __variant_detail___union_185af<1, PageIteratorImpl<LargePage, *mut LargePage>, 2>;

pub type __union_0_1_Assumption_Assumption_ptr = __variant_detail___union_ee079<1, u8, *mut u8, 2, 3>;

pub type __union_0_1_OpIndex_OpIndex_ptr_f32 =
    __variant_detail___union_7b3af<1, OpIndex, *mut OpIndex, f32, __union_0_2_OpIndex_ptr_f32>;

impl<_Types2: Copy>
    __variant_detail___union_7b3af<
        1,
        OpIndex,
        *mut OpIndex,
        _Types2,
        __variant_detail___union_39f7b<2, *mut OpIndex, _Types2, 3, 4>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_724_fdcf3<T: Copy>(
        p1: in_place_index_t<1>,
        __args: *mut V<T>,
    ) -> Self {
        Self { __tail: __variant_detail___union_39f7b::<2, *mut OpIndex, _Types2, 3, 4>::__variant_detail_new_in_place_index_t_0_T_724_a1b37::<T>(in_place_index_0, __args), _of: std::marker::PhantomData }
    }
}

pub type __union_0_1_OpIndex_OpIndex_ptr_u32 =
    __variant_detail___union_7b3af<1, OpIndex, *mut OpIndex, u32, __union_0_2_OpIndex_ptr_u32>;

impl __union_0_1_OpIndex_OpIndex_ptr_u32 {
    #[inline]
    pub unsafe fn new_2_u32_ref(p1: in_place_index_t<2>, __args: u32) -> Self {
        Self {
            __tail: __union_0_2_OpIndex_ptr_u32::new_in_place_index_t_1(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __union_0_1_OpIndex_OpIndex_ptr_usize =
    __variant_detail___union_7b3af<1, OpIndex, *mut OpIndex, usize, __union_0_2_OpIndex_ptr_usize>;

pub type __union_0_1_OpIndex_OpIndex_ptr = __variant_detail___union_ee079<1, OpIndex, *mut OpIndex, 2, 3>;

impl __union_0_1_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_1_V_Word_ptr_ref(p1: in_place_index_t<1>, __args: *mut V<Word>) -> Self {
        Self {
            __tail: __union_0_2_OpIndex_ptr::new_V_Word_ptr_ref(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __union_0_1_17ff =
    __variant_detail___union_ee079<1, RegisterRepresentation, *mut RegisterRepresentation, 2, 3>;

pub type __union_0_1_b154 = __variant_detail___union_ee079<1, WordRepresentation, *mut WordRepresentation, 2, 3>;

#[cfg(feature = "unittests")]
pub type __union_0_1_RefType = __variant_detail___union_185af<1, RefType, 2>;

#[cfg(feature = "unittests")]
pub type __union_0_2_ff82 = __variant_detail___union_185af<2, tuple_cefd, 3>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_BinaryOperationHint {
    pub __dummy: i8,
}

impl __union_0_2_BinaryOperationHint {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<2, BinaryOperationHint> {
        &raw const *self as *mut __alt<2, BinaryOperationHint>
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __variant_detail___union_b9c77<0, 3> {
        &raw const *self as *mut __variant_detail___union_b9c77<0, 3>
    }
}

impl __union_0_2_BinaryOperationHint {
    #[inline]
    pub unsafe fn new_BinaryOperationHint_ref(p1: in_place_index_t<0>, __args: BinaryOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt::<2, BinaryOperationHint>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }
}

pub type __union_0_2_StatsCounterUpdate =
    __variant_detail___union_185af<2, DelayedCounterUpdates_StatsCounterUpdate, 3>;

pub type __union_0_2_Assumption_ptr = __variant_detail___union_185af<2, *mut u8, 3>;

pub type __union_0_2_OpIndex_ptr_f32 = __variant_detail___union_39f7b<2, *mut OpIndex, f32, 3, 4>;

impl<_Types1: Copy> __variant_detail___union_39f7b<2, *mut OpIndex, _Types1, 3, 4> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_724_a1b37<T: Copy>(
        p1: in_place_index_t<0>,
        __args: *mut V<T>,
    ) -> Self {
        Self {
            __head: __alt::<2, *mut OpIndex>::__variant_detail_new_in_place_t_T_684_473b9::<T>(in_place, __args),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __union_0_2_OpIndex_ptr_u32 = __variant_detail___union_39f7b<2, *mut OpIndex, u32, 3, 4>;

pub type __union_0_2_OpIndex_ptr_usize = __variant_detail___union_39f7b<2, *mut OpIndex, usize, 3, 4>;

pub type __union_0_2_OpIndex_ptr = __variant_detail___union_185af<2, *mut OpIndex, 3>;

impl __union_0_2_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_V_Word_ptr_ref(p1: in_place_index_t<0>, __args: *mut V<Word>) -> Self {
        Self { __head: __alt::<2, *mut OpIndex>::__variant_detail_new_in_place_t_T_684_473b9::<Word>(in_place, __args) }
    }
}

pub type __union_0_2_RegisterRepresentation_ptr = __variant_detail___union_185af<2, *mut RegisterRepresentation, 3>;

pub type __union_0_2_WordRepresentation_ptr = __variant_detail___union_185af<2, *mut WordRepresentation, 3>;

pub type __union_0_3_f32 = __variant_detail___union_185af<3, f32, 4>;

pub type __union_0_3_u32 = __variant_detail___union_185af<3, u32, 4>;

pub type __union_0_3_usize = __variant_detail___union_185af<3, usize, 4>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_5e2bd<
    const _Index: usize,
    _Types0,
    _Types1,
    _Types2,
    const N: usize,
    const M: usize,
    const K: usize,
> {
    pub __tail: __variant_detail___union_8360d<N, _Types1, _Types2, __variant_detail___union_79a2d<M, _Types2, K>>,
    pub _of: std::marker::PhantomData<(_Types0, _Types2)>,
}

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, const N: usize, const M: usize, const K: usize>
    __variant_detail___union_5e2bd<_Index, _Types0, _Types1, _Types2, N, M, K>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<_Index, _Types0> { &raw const *self as *mut __alt<_Index, _Types0> }
}

#[cfg(feature = "unittests")]
pub type __union_1_0_CopyableAny_6f70 = __variant_detail___union_5e2bd<
    0,
    CopyableAny,
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    1,
    2,
    3,
>;

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy>
    __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>
{
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self {
            __tail: rt::room::<
                __variant_detail___union_8360d<1, _Types1, _Types2, __variant_detail___union_79a2d<2, _Types2, 3>>,
            >(),
            _of: std::marker::PhantomData,
        };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_d70fb<const _Index: usize, _Types1, _Types2, _Types3, T> {
    pub __tail: T,
    pub _of: std::marker::PhantomData<(_Types1, _Types2, _Types3)>,
}

impl<const _Index: usize, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    __variant_detail___union_d70fb<_Index, _Types1, _Types2, _Types3, T>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<_Index, usize> { &raw const *self as *mut __alt<_Index, usize> }
}

#[cfg(feature = "unittests")]
pub type __union_1_0_a1c4 =
    __variant_detail___union_d70fb<0, list_ff33, list_tuple_i8, vector_JsType, __union_1_1_a5a8>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new(p1: __valueless_t) -> Self {
        let mut this = Self {
            __tail: rt::room::<
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >(),
            _of: std::marker::PhantomData,
        };
        *this.__dummy() = 0;
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_1_list_ff33_ref_726_dee77(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *const list_ff33,
    ) {
        __variant_detail___union_c1de9::<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >::__variant_detail_ctor_in_place_index_t_0_list_ff33_ref_726_2fe2d(
            &raw mut (*this).__tail,
            in_place_index_0,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_1_list_ff33_ref_726_bea51(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut list_ff33,
    ) {
        __variant_detail___union_c1de9::<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >::__variant_detail_ctor_in_place_index_t_0_list_ff33_ref_726_f4e85(
            &raw mut (*this).__tail,
            in_place_index_0,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_2_list_tuple_i8_ref_726_383b9(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *const list_tuple_i8,
    ) {
        __variant_detail___union_c1de9::<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >::__variant_detail_ctor_in_place_index_t_1_list_tuple_i8_ref_726_216b5(
            &raw mut (*this).__tail,
            in_place_index_1,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_2_list_tuple_i8_ref_726_60d2b(
        this: *mut Self,
        p1: in_place_index_t<2>,
        __args: *mut list_tuple_i8,
    ) {
        __variant_detail___union_c1de9::<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >::__variant_detail_ctor_in_place_index_t_1_list_tuple_i8_ref_726_74b09(
            &raw mut (*this).__tail,
            in_place_index_1,
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t<3>, __args: *const __Cr_vector_a38e9<T, allocator<T>>)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __variant_detail___union_c1de9::<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >::ctor(&raw mut (*this).__tail, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3(
        p1: in_place_index_t<3>,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            __tail: __variant_detail___union_c1de9::<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >::new_in_place_index_t_2(in_place_index_2, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl<const _Index: usize, _Types1: Copy, _Types2: Copy, T: Copy, U: Copy>
    __variant_detail___union_d70fb<_Index, _Types1, _Types2, __Cr_vector_a38e9<T, allocator<T>>, U>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_0_T_726(p1: in_place_index_t<0>, __args: usize) -> Self {
        let mut this = Self { __tail: rt::room::<U>(), _of: std::marker::PhantomData };
        *this.__head() = __alt::<_Index, usize>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }
}

#[cfg(feature = "unittests")]
pub type __union_1_0_19a5 = __variant_detail___union_d70fb<0, list_ff33, list_tuple_i8, vector_u16, __union_1_1_deed>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_12629<const _Index: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub __tail: __variant_detail___union_79a2d<N, _Types1, M>,
    pub _of: std::marker::PhantomData<_Types0>,
}

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __variant_detail___union_12629<_Index, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<_Index, _Types0> { &raw const *self as *mut __alt<_Index, _Types0> }
}

pub type __union_1_0_i32_string = __variant_detail___union_12629<0, i32, string, 1, 2>;

#[cfg(feature = "unittests")]
pub type __union_1_0_monostate_959e =
    __variant_detail___union_5e2bd<0, monostate, __Cr_vector_Edge_d92ad, vector_ASTNode, 1, 2, 3>;

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, T: Copy, const N: usize, const M: usize, const K: usize>
    __variant_detail___union_5e2bd<_Index, _Types0, _Types1, __Cr_vector_a38e9<T, allocator<T>>, N, M, K>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_2_T_726(
        p1: in_place_index_t<2>,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            __tail: __variant_detail___union_8360d::<
                N,
                _Types1,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<M, __Cr_vector_a38e9<T, allocator<T>>, K>,
            >::new_in_place_index_t_1_T_726(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_726(p1: in_place_index_t<2>) -> Self {
        Self {
            __tail: __variant_detail___union_8360d::<
                N,
                _Types1,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<M, __Cr_vector_a38e9<T, allocator<T>>, K>,
            >::new_in_place_index_t_1_726(in_place_index_1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_T_726(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        let mut this = Self {
            __tail: rt::room::<
                __variant_detail___union_8360d<
                    N,
                    _Types1,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<M, __Cr_vector_a38e9<T, allocator<T>>, K>,
                >,
            >(),
            _of: std::marker::PhantomData,
        };
        *this.__head() = __alt::<_Index, _Types0>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }
}

#[cfg(feature = "unittests")]
impl __union_1_0_monostate_3ca4 {
    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: usize) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_in_place_index_t_0_T_726(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, __args: f64) -> Self {
        Self { __tail: __union_1_1_usize_f64_07af::new_in_place_index_t_1(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_monostate_ref_726(p1: in_place_index_t<0>, __args: monostate) -> Self {
        let mut this = Self { __tail: rt::room!(__union_1_1_usize_f64_07af) };
        *this.__head() = __alt::<0, monostate>::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_8360d<const _Index: usize, _Types0, _Types1, T> {
    pub __head: __alt<_Index, _Types0>,
    pub _of: std::marker::PhantomData<(_Types1, T)>,
}

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, T: Copy>
    __variant_detail___union_8360d<_Index, _Types0, _Types1, T>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut T { &raw const *self as *mut T }
}

#[cfg(feature = "unittests")]
pub type __union_1_0_48b1 = __variant_detail___union_8360d<0, tuple_7018, tuple_7018, __union_1_1_1539>;

impl<_Types0: Copy, _Types1: Copy, T: Copy> __variant_detail___union_8360d<0, _Types0, _Types1, T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_b582d<const _Index: usize, _Types0, _Types1, const N: usize, const M: usize> {
    pub bytes: [u64; 4],
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __variant_detail___union_b582d<_Index, _Types0, _Types1, N, M>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt<_Index, _Types0> { &raw const *self as *mut __alt<_Index, _Types0> }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __variant_detail___union_79a2d<N, _Types1, M> {
        &raw const *self as *mut __variant_detail___union_79a2d<N, _Types1, M>
    }
}

pub type __union_1_0_Ok__string_ed4d =
    __variant_detail___union_b582d<0, Ok_<string>, Err_<temporal_rs_TemporalError>, 1, 2>;

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, const N: usize, const M: usize>
    __variant_detail___union_b582d<_Index, _Types0, _Types1, N, M>
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: *mut _Types1) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__tail() =
            __variant_detail___union_79a2d::<N, _Types1, M>::__variant_detail_new_in_place_index_t_0_T_726_7965b(
                in_place_index_0,
                __args,
            );
        this
    }
}

impl __union_1_0_Ok__string_ed4d {
    #[inline]
    pub unsafe fn ctor_Ok__string(this: *mut Self, p1: in_place_index_t<0>, __args: *mut Ok_<string>) {
        __alt_0_Ok__string::ctor_Ok__string((*this).__head(), in_place, __args);
    }
}

impl<T: Copy> __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type __union_1_0_6e19 =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_Duration>, Err_<temporal_rs_TemporalError>, 1, 2>;

impl<T: Copy>
    __variant_detail___union_b582d<
        0,
        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        Err_<temporal_rs_TemporalError>,
        1,
        2,
    >
{
    #[inline]
    pub unsafe fn new(
        p1: in_place_index_t<0>,
        __args: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__head() = __alt::<0, Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__variant_detail_new_in_place_t_T_684_b71a5(in_place, __args);
        this
    }
}

pub type __union_1_0_9039 =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_Instant>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_8c1f =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_ParsedDate>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_abd6 =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_ParsedDateTime>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_fa01 =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_ParsedZonedDateTime>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_0bd9 =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_PlainDate>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_c846 =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_PlainDateTime>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_71a5 =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_PlainMonthDay>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_f38e =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_PlainTime>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_4829 =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_PlainYearMonth>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_0054 =
    __variant_detail___union_8360d<0, Ok_<unique_ptr_Provider>, Err_<monostate>, __union_1_1_Err__monostate>;

impl __union_1_0_0054 {
    #[inline]
    pub unsafe fn new_1_Err__monostate(p1: in_place_index_t<1>, __args: Err_<monostate>) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_Ok__unique_ptr_Provider), _of: std::marker::PhantomData };
        *this.__tail() = __union_1_1_Err__monostate::new_Err__monostate(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider(p1: in_place_index_t<0>, __args: *mut Ok_<unique_ptr_Provider>) -> Self {
        Self {
            __head: __alt_0_Ok__unique_ptr_Provider::__variant_detail_new_in_place_t_T_684_b71a5(in_place, __args),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __union_1_0_f45c =
    __variant_detail___union_b582d<0, Ok_<unique_ptr_ZonedDateTime>, Err_<temporal_rs_TemporalError>, 1, 2>;

pub type __union_1_0_ca76 =
    __variant_detail___union_b582d<0, Ok_<temporal_rs_OwnedRelativeTo>, Err_<temporal_rs_TemporalError>, 1, 2>;

impl __union_1_0_ca76 {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo(
        p1: in_place_index_t<0>,
        __args: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        let mut this = Self { bytes: [0; 4], _of: std::marker::PhantomData };
        *this.__head() = __alt_0_Ok__OwnedRelativeTo::new_Ok__OwnedRelativeTo(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_c1de9<const _Index: usize, _Types0, _Types1, _Types2, T> {
    pub __head: __alt<_Index, _Types0>,
    pub _of: std::marker::PhantomData<(_Types1, _Types2, T)>,
}

impl<const _Index: usize, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    __variant_detail___union_c1de9<_Index, _Types0, _Types1, _Types2, T>
{
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut T { &raw const *self as *mut T }
}

#[cfg(feature = "unittests")]
pub type __union_1_0_FunctionType_3b3d =
    __variant_detail___union_c1de9<0, FunctionType, StructType, ArrayType, __union_1_1_StructType_ArrayType>;

#[cfg(feature = "unittests")]
pub type __union_1_1_CopyableAny_8b23 =
    __variant_detail___union_c1de9<1, CopyableAny, CopyableAny, CopyableAny, __union_1_2_CopyableAny_CopyableAny>;

#[cfg(feature = "unittests")]
pub type __union_1_1_a5a8 =
    __variant_detail___union_c1de9<1, list_ff33, list_tuple_i8, vector_JsType, __union_1_2_list_tuple_i8_vector_u8>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_1_list_tuple_i8_ref_726_216b5(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *const list_tuple_i8,
    ) {
        __variant_detail___union_8360d::<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >::__variant_detail_ctor_in_place_index_t_0_list_tuple_i8_ref_726_dd523(
            (*this).__tail(),
            in_place_index_0,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_1_list_tuple_i8_ref_726_74b09(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *mut list_tuple_i8,
    ) {
        __variant_detail___union_8360d::<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >::__variant_detail_ctor_in_place_index_t_0_list_tuple_i8_ref_726_f5b6f(
            (*this).__tail(),
            in_place_index_0,
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t<2>, __args: *const __Cr_vector_a38e9<T, allocator<T>>)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __variant_detail___union_8360d::<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >::ctor_in_place_index_t_1((*this).__tail(), in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(
        p1: in_place_index_t<2>,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        let mut this = Self { __head: rt::room!(__alt<1, list_ff33>), _of: std::marker::PhantomData };
        *this.__tail() = __variant_detail___union_8360d::<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >::new_in_place_index_t_1_T_726(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_0_list_ff33_ref_726_2fe2d(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *const list_ff33,
    ) {
        __alt::<1, list_ff33>::__variant_detail_ctor_in_place_t_T_684_22b61(&raw mut (*this).__head, in_place, __args);
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_0_list_ff33_ref_726_f4e85(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut list_ff33,
    ) {
        __alt::<1, list_ff33>::__variant_detail_ctor_in_place_t_T_684_47f0b(&raw mut (*this).__head, in_place, __args);
    }
}

#[cfg(feature = "unittests")]
pub type __union_1_1_deed =
    __variant_detail___union_c1de9<1, list_ff33, list_tuple_i8, vector_u16, __union_1_2_list_tuple_i8_vector_u16>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_79a2d<const _Index: usize, _Types0, const N: usize> {
    pub __head: __alt<_Index, _Types0>,
}

impl<const _Index: usize, _Types0: Copy, const N: usize> __variant_detail___union_79a2d<_Index, _Types0, N> {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __variant_detail___union_b9c77<1, N> {
        &raw const *self as *mut __variant_detail___union_b9c77<1, N>
    }
}

pub type __union_1_1_string = __variant_detail___union_79a2d<1, string, 2>;

#[cfg(feature = "unittests")]
pub type __union_1_1_a35c = __variant_detail___union_8360d<
    1,
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __union_1_2_0fdc,
>;

#[cfg(feature = "unittests")]
pub type __union_1_1_1539 = __variant_detail___union_79a2d<1, tuple_7018, 2>;

#[cfg(feature = "unittests")]
pub type __union_1_1_176d =
    __variant_detail___union_12629<1, __Cr_tuple_39ed7<list_c801>, __Cr_tuple_39ed7<tuple_f893>, 2, 3>;

#[cfg(feature = "unittests")]
pub type __union_1_1_vector_Edge_vector_ASTNode =
    __variant_detail___union_8360d<1, __Cr_vector_Edge_d92ad, vector_ASTNode, __union_1_2_vector_ASTNode>;

impl<const _Index: usize, _Types0: Copy, T: Copy, const N: usize, const M: usize>
    __variant_detail___union_8360d<
        _Index,
        _Types0,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_79a2d<N, __Cr_vector_a38e9<T, allocator<T>>, M>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1_T_726(
        p1: in_place_index_t<1>,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        let mut this = Self { __head: rt::room::<__alt<_Index, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() = __variant_detail___union_79a2d::<N, __Cr_vector_a38e9<T, allocator<T>>, M>::__variant_detail_new_in_place_index_t_0_T_726_d5495(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_726(p1: in_place_index_t<1>) -> Self {
        let mut this = Self { __head: rt::room::<__alt<_Index, _Types0>>(), _of: std::marker::PhantomData };
        *this.__tail() =
            __variant_detail___union_79a2d::<N, __Cr_vector_a38e9<T, allocator<T>>, M>::new(in_place_index_0);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_Err__monostate {
    pub __dummy: i8,
}

impl __union_1_1_Err__monostate {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_Err__monostate { &raw const *self as *mut __alt_1_Err__monostate }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __variant_detail___union_b9c77<1, 2> {
        &raw const *self as *mut __variant_detail___union_b9c77<1, 2>
    }
}

impl __union_1_1_Err__monostate {
    #[inline]
    pub unsafe fn new_Err__monostate(p1: in_place_index_t<0>, __args: Err_<monostate>) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt_1_Err__monostate::__variant_detail_new_in_place_t_T_684_07019(in_place, __args);
        this
    }
}

pub type __union_1_1_Err__TemporalError = __variant_detail___union_79a2d<1, Err_<temporal_rs_TemporalError>, 2>;

impl<const _Index: usize, _Types0: Copy, const N: usize> __variant_detail___union_79a2d<_Index, _Types0, N> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_726_7965b(
        p1: in_place_index_t<0>,
        __args: *mut _Types0,
    ) -> Self {
        Self { __head: __alt::<_Index, _Types0>::__variant_detail_new_in_place_t_T_684_64c2f(in_place, __args) }
    }
}

#[cfg(feature = "unittests")]
pub type __union_1_1_usize_f64_07af =
    __variant_detail___union_d70fb<1, f64, string, vector_IRObject, __union_1_2_f64_string_vector_IRObject>;

#[cfg(feature = "unittests")]
impl __union_1_1_usize_f64_07af {
    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: f64) -> Self {
        Self {
            __tail: __union_1_2_f64_string_vector_IRObject::new_in_place_index_t_0_T_726(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __union_1_1_StructType_ArrayType = __variant_detail___union_b582d<1, StructType, ArrayType, 2, 3>;

#[cfg(feature = "unittests")]
pub type __union_1_2_f64_string_vector_IRObject =
    __variant_detail___union_5e2bd<2, f64, string, vector_IRObject, 3, 4, 5>;

#[cfg(feature = "unittests")]
pub type __union_1_2_CopyableAny_CopyableAny =
    __variant_detail___union_8360d<2, CopyableAny, CopyableAny, __union_1_3_CopyableAny>;

pub type __union_1_2_list_tuple_i8_vector_u8 =
    __variant_detail___union_8360d<2, list_tuple_i8, vector_JsType, __union_1_3_vector_u8>;

impl<T: Copy>
    __variant_detail___union_8360d<
        2,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
    >
{
    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(
        this: *mut Self,
        p1: in_place_index_t<1>,
        __args: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __variant_detail___union_79a2d::<3, __Cr_vector_a38e9<T, allocator<T>>, 4>::ctor(
            (*this).__tail(),
            in_place_index_0,
            __args,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_0_list_tuple_i8_ref_726_dd523(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *const list_tuple_i8,
    ) {
        __alt::<2, list_tuple_i8>::__variant_detail_ctor_in_place_t_T_684_22b61(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_ctor_in_place_index_t_0_list_tuple_i8_ref_726_f5b6f(
        this: *mut Self,
        p1: in_place_index_t<0>,
        __args: *mut list_tuple_i8,
    ) {
        __alt::<2, list_tuple_i8>::__variant_detail_ctor_in_place_t_T_684_47f0b(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }
}

pub type __union_1_2_list_tuple_i8_vector_u16 =
    __variant_detail___union_8360d<2, list_tuple_i8, vector_u16, __union_1_3_vector_u16>;

#[cfg(feature = "unittests")]
pub type __union_1_2_0fdc = __variant_detail___union_79a2d<2, __Cr_tuple_39ed7<list_tuple_string_CopyableAny>, 3>;

#[cfg(feature = "unittests")]
pub type __union_1_2_fcb4 = __variant_detail___union_79a2d<2, __Cr_tuple_39ed7<tuple_f893>, 3>;

impl<_Types0: Copy> __variant_detail___union_79a2d<2, _Types0, 3> {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_726_7a98d(
        p1: in_place_index_t<0>,
        __args: *const _Types0,
    ) -> Self {
        Self { __head: __alt::<2, _Types0>::__variant_detail_new_in_place_t_T_684_abd05(in_place, __args) }
    }
}

#[cfg(feature = "unittests")]
pub type __union_1_2_vector_ASTNode = __variant_detail___union_79a2d<2, vector_ASTNode, 3>;

impl<const _Index: usize, T: Copy, const N: usize>
    __variant_detail___union_79a2d<_Index, __Cr_vector_a38e9<T, allocator<T>>, N>
{
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<0>) -> Self {
        Self {
            __head: __alt::<_Index, __Cr_vector_a38e9<T, allocator<T>>>::__variant_detail_new_in_place_t_684_e346b(
                in_place,
            ),
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_726_d5495(
        p1: in_place_index_t<0>,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            __head: __alt::<_Index, __Cr_vector_a38e9<T, allocator<T>>>::__variant_detail_new_in_place_t_T_684_669e5(
                in_place, __args,
            ),
        }
    }
}

#[cfg(feature = "unittests")]
pub type __union_1_2_ArrayType = __variant_detail___union_79a2d<2, ArrayType, 3>;

#[cfg(feature = "unittests")]
pub type __union_1_3_CopyableAny = __variant_detail___union_79a2d<3, CopyableAny, 4>;

#[cfg(feature = "unittests")]
pub type __union_1_3_string_vector_IRObject =
    __variant_detail___union_8360d<3, string, vector_IRObject, __union_1_4_vector_IRObject>;

pub type __union_1_3_vector_u8 = __variant_detail___union_79a2d<3, vector_JsType, 4>;

impl<T: Copy> __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t<0>, __args: *const __Cr_vector_a38e9<T, allocator<T>>)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __alt::<3, __Cr_vector_a38e9<T, allocator<T>>>::__variant_detail_ctor_in_place_t_T_684_ed2f1(
            &raw mut (*this).__head,
            in_place,
            __args,
        );
    }
}

pub type __union_1_3_vector_u16 = __variant_detail___union_79a2d<3, vector_u16, 4>;

#[cfg(feature = "unittests")]
pub type __union_1_4_vector_IRObject = __variant_detail___union_79a2d<4, vector_IRObject, 5>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___base_0c6d9<const _DestructibleTrait: i32, _Types0, _Types1, _Types2, _Types3, T> {
    pub __data: T,
    pub __index: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[cfg(feature = "unittests")]
pub type __base_1_CopyableAny_c312 =
    __variant_detail___base_0c6d9<1, CopyableAny, CopyableAny, CopyableAny, CopyableAny, __union_1_0_CopyableAny_8e33>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___base_30e35<const _DestructibleTrait: i32, _Types0, _Types1, _Types2, T> {
    pub __data: T,
    pub __index: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type __base_1_CopyableAny_5146 = __variant_detail___base_30e35<
    1,
    CopyableAny,
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __union_1_0_CopyableAny_6f70,
>;

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy>
    __variant_detail___base_30e35<
        1,
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_dtor_a8b0d(this: *mut Self) {
        __variant_detail___union_5e2bd::<0, _Types0, _Types1, _Types2, 1, 2, 3>::dtor(&raw mut (*this).__data);
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_e4d2f(__tag: __valueless_t) -> Self {
        Self {
            __data: __variant_detail___union_5e2bd::<0, _Types0, _Types1, _Types2, 1, 2, 3>::new(__tag),
            __index: 255,
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __base_1_49a7 = __variant_detail___base_0c6d9<
    1,
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    vector_JsType,
    __union_1_0_a1c4,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __variant_detail___base_0c6d9<
        1,
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_dtor_245fd(this: *mut Self) {
        __variant_detail___union_d70fb::<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >::dtor(&raw mut (*this).__data);
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_50489(__tag: __valueless_t) -> Self {
        Self {
            __data: __variant_detail___union_d70fb::<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >::new(__tag),
            __index: 255,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t<0>, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __data: __variant_detail___union_d70fb::<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >::new_in_place_index_t_0_T_726(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t<1>, __args: *mut list_ff33) {
        __variant_detail___union_d70fb::<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >::__variant_detail_ctor_in_place_index_t_1_list_ff33_ref_726_bea51(
            &raw mut (*this).__data,
            in_place_index_1,
            __args,
        );
        (*this).__index = 1;
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t<2>, __args: *mut list_tuple_i8) {
        __variant_detail___union_d70fb::<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >::__variant_detail_ctor_in_place_index_t_2_list_tuple_i8_ref_726_60d2b(
            &raw mut (*this).__data,
            in_place_index_2,
            __args,
        );
        (*this).__index = 2;
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3(
        p1: in_place_index_t<3>,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            __data: __variant_detail___union_d70fb::<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >::new_in_place_index_t_3(in_place_index_3, __args),
            __index: 3,
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __base_1_9e50 =
    __variant_detail___base_0c6d9<1, ElementOfImplCorpusType, list_ff33, list_tuple_i8, vector_u16, __union_1_0_19a5>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___base_42433<const _DestructibleTrait: i32, _Types0, _Types1, T> {
    pub __data: T,
    pub __index: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

pub type __base_1_i32_string = __variant_detail___base_42433<1, i32, string, __union_1_0_i32_string>;

#[cfg(feature = "unittests")]
pub type __base_1_monostate_dce1 =
    __variant_detail___base_30e35<1, monostate, __Cr_vector_Edge_d92ad, vector_ASTNode, __union_1_0_monostate_959e>;

#[cfg(feature = "unittests")]
pub type __base_1_2ded = __variant_detail___base_30e35<
    1,
    tuple_4b37,
    __Cr_tuple_39ed7<list_c801>,
    __Cr_tuple_39ed7<tuple_f893>,
    __union_1_0_88a5,
>;

#[cfg(feature = "unittests")]
pub type __base_1_9fc3 = __variant_detail___base_42433<1, tuple_7018, tuple_7018, __union_1_0_48b1>;

impl<_Types0: Copy, _Types1: Copy, T: Copy>
    __variant_detail___base_42433<1, _Types0, _Types1, __variant_detail___union_8360d<0, _Types0, _Types1, T>>
{
    #[inline]
    pub unsafe fn __variant_detail_dtor_2b7c9(this: *mut Self) {
        __variant_detail___union_8360d::<0, _Types0, _Types1, T>::dtor(&raw mut (*this).__data);
    }
}

pub type __base_1_Ok__string_Err__TemporalError =
    __variant_detail___base_42433<1, Ok_<string>, Err_<temporal_rs_TemporalError>, __union_1_0_Ok__string_ed4d>;

impl<T: Copy>
    __variant_detail___base_42433<
        1,
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_dtor_94689(this: *mut Self) {
        __variant_detail___union_b582d::<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>::dtor(
            &raw mut (*this).__data,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_741_23ca3(
        p1: in_place_index_t<1>,
        __args: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self { __data: __variant_detail___union_b582d::<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>::new_in_place_index_t_1(in_place_index_1, __args), __index: 1, _of: std::marker::PhantomData }
    }
}

pub type __base_1_35f7 =
    __variant_detail___base_42433<1, Ok_<unique_ptr_Duration>, Err_<temporal_rs_TemporalError>, __union_1_0_6e19>;

pub type __base_1_a0c7 =
    __variant_detail___base_42433<1, Ok_<unique_ptr_Instant>, Err_<temporal_rs_TemporalError>, __union_1_0_9039>;

pub type __base_1_6b92 =
    __variant_detail___base_42433<1, Ok_<unique_ptr_ParsedDate>, Err_<temporal_rs_TemporalError>, __union_1_0_8c1f>;

pub type __base_1_ffd6 =
    __variant_detail___base_42433<1, Ok_<unique_ptr_ParsedDateTime>, Err_<temporal_rs_TemporalError>, __union_1_0_abd6>;

pub type __base_1_3fdb = __variant_detail___base_42433<
    1,
    Ok_<unique_ptr_ParsedZonedDateTime>,
    Err_<temporal_rs_TemporalError>,
    __union_1_0_fa01,
>;

pub type __base_1_09c9 =
    __variant_detail___base_42433<1, Ok_<unique_ptr_PlainDate>, Err_<temporal_rs_TemporalError>, __union_1_0_0bd9>;

pub type __base_1_c10e =
    __variant_detail___base_42433<1, Ok_<unique_ptr_PlainDateTime>, Err_<temporal_rs_TemporalError>, __union_1_0_c846>;

pub type __base_1_d2eb =
    __variant_detail___base_42433<1, Ok_<unique_ptr_PlainMonthDay>, Err_<temporal_rs_TemporalError>, __union_1_0_71a5>;

pub type __base_1_bf79 =
    __variant_detail___base_42433<1, Ok_<unique_ptr_PlainTime>, Err_<temporal_rs_TemporalError>, __union_1_0_f38e>;

pub type __base_1_bb6b =
    __variant_detail___base_42433<1, Ok_<unique_ptr_PlainYearMonth>, Err_<temporal_rs_TemporalError>, __union_1_0_4829>;

pub type __base_1_022d = __variant_detail___base_42433<1, Ok_<unique_ptr_Provider>, Err_<monostate>, __union_1_0_0054>;

pub type __base_1_556e =
    __variant_detail___base_42433<1, Ok_<unique_ptr_ZonedDateTime>, Err_<temporal_rs_TemporalError>, __union_1_0_f45c>;

pub type __base_1_5b56 = __variant_detail___base_42433<
    1,
    Ok_<temporal_rs_OwnedRelativeTo>,
    Err_<temporal_rs_TemporalError>,
    __union_1_0_ca76,
>;

#[cfg(feature = "unittests")]
pub type __base_1_FunctionType_a40a =
    __variant_detail___base_30e35<1, FunctionType, StructType, ArrayType, __union_1_0_FunctionType_3b3d>;

pub type __base_0_i8_ElementOfImplCorpusType =
    __variant_detail___base_42433<0, i8, ElementOfImplCorpusType, __union_0_0_i8_ElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type __base_0_af66 =
    __variant_detail___base_30e35<0, ElementOfImplCorpusType, ElementOfImplCorpusType, tuple_cefd, __union_0_0_47b5>;

pub type __base_0_ElementOfImplCorpusType_i32 =
    __variant_detail___base_42433<0, ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>;

pub type __base_0_ElementOfImplCorpusType_u32 =
    __variant_detail___base_42433<0, ElementOfImplCorpusType, u32, __union_0_0_ElementOfImplCorpusType_u32>;

pub type __base_0_ExitCodeT_SignalT = __variant_detail___base_42433<0, i32, i32, __union_0_0_ExitCodeT_SignalT>;

pub type __base_0_i32_pair_Register_ValueKind =
    __variant_detail___base_42433<0, i32, pair<Register, ValueKind>, __union_0_0_i32_pair_Register_ValueKind>;

pub type __base_0_monostate_f173 =
    __variant_detail___base_30e35<0, monostate, CompareOperationHint, BinaryOperationHint, __union_0_0_monostate_f731>;

#[cfg(feature = "unittests")]
pub type __base_0_f023 = __variant_detail___base_42433<0, __Cr_tuple_39ed7<usize>, tuple_7caf, __union_0_0_151a>;

#[cfg(feature = "unittests")]
pub type __base_0_668b = __variant_detail___base_42433<
    0,
    __Cr_tuple_39ed7<variant_09ab>,
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    __union_0_0_d626,
>;

pub type __base_0_Ok__bool_Err__TemporalError = __variant_detail___base_42433<
    0,
    Ok_<bool>,
    Err_<temporal_rs_TemporalError>,
    __union_0_0_Ok__bool_Err__TemporalError,
>;

pub type __base_0_Ok__f64_Err__TemporalError = __variant_detail___base_42433<
    0,
    Ok_<f64>,
    Err_<temporal_rs_TemporalError>,
    __variant_detail___union_c272f<Ok_<f64>>,
>;

pub type __base_0_Ok__isize_Err__TemporalError = __variant_detail___base_42433<
    0,
    Ok_<isize>,
    Err_<temporal_rs_TemporalError>,
    __variant_detail___union_c272f<Ok_<isize>>,
>;

pub type __base_0_Ok__i8_Err__TemporalError =
    __variant_detail___base_42433<0, Ok_<i8>, Err_<temporal_rs_TemporalError>, __union_0_0_Ok__i8_Err__TemporalError>;

pub type __base_0_Ok__TimeZone_2da2 = __variant_detail___base_42433<
    0,
    Ok_<temporal_rs_TimeZone>,
    Err_<temporal_rs_TemporalError>,
    __union_0_0_Ok__TimeZone_d7b8,
>;

pub type __base_0_f6e5 = __variant_detail___base_42433<0, Local<WasmModuleObject>, Local<Value>, __union_0_0_cb65>;

pub type __base_0_0e5e = __variant_detail___base_30e35<
    0,
    DelayedCounterUpdates_HistogramUpdate,
    DelayedCounterUpdates_TimedHistogramUpdate,
    DelayedCounterUpdates_StatsCounterUpdate,
    __union_0_0_078a,
>;

pub type __base_0_PageIterator_LargePageIterator = __variant_detail___base_42433<
    0,
    PageIteratorImpl<NormalPage, *mut NormalPage>,
    PageIteratorImpl<LargePage, *mut LargePage>,
    __union_0_0_PageIterator_22c9,
>;

pub type __base_0_Zone_ptr_6c10 =
    __variant_detail___base_42433<0, *mut Zone, *mut AccountingAllocator, __union_0_0_Zone_ptr_c1ff>;

pub type __base_0_Wildcard_c059 =
    __variant_detail___base_30e35<0, OptionMatch_Wildcard<u8>, u8, *mut u8, __union_0_0_Wildcard_d78d>;

pub type __base_0_Wildcard_bde9 = __variant_detail___base_30e35<
    0,
    OptionMatch_Wildcard<RegisterRepresentation>,
    RegisterRepresentation,
    *mut RegisterRepresentation,
    __union_0_0_Wildcard_04cc,
>;

pub type __base_0_Wildcard_2a3e = __variant_detail___base_30e35<
    0,
    OptionMatch_Wildcard<WordRepresentation>,
    WordRepresentation,
    *mut WordRepresentation,
    __union_0_0_Wildcard_5c96,
>;

pub type __base_0_Wildcard_aae4 = __variant_detail___base_0c6d9<
    0,
    ValueMatch_Wildcard<FloatWithBits<32>>,
    OpIndex,
    *mut OpIndex,
    f32,
    __union_0_0_Wildcard_9561,
>;

pub type __base_0_Wildcard_OpIndex_OpIndex_ptr = __variant_detail___base_30e35<
    0,
    ValueMatch_Word_0_Wildcard,
    OpIndex,
    *mut OpIndex,
    __union_0_0_Wildcard_OpIndex_OpIndex_ptr,
>;

pub type __base_0_Wildcard_ec52 = __variant_detail___base_0c6d9<
    0,
    ValueMatch_Wildcard<WordWithBits<32>>,
    OpIndex,
    *mut OpIndex,
    u32,
    __union_0_0_Wildcard_ca23,
>;

pub type __base_0_Wildcard_3f23 = __variant_detail___base_0c6d9<
    0,
    ValueMatch_Wildcard<WordWithBits<64>>,
    OpIndex,
    *mut OpIndex,
    usize,
    __union_0_0_Wildcard_37b1,
>;

pub type __base_0_GenericKind_u32 = __variant_detail___base_42433<0, GenericKind, u32, __union_0_0_GenericKind_u32>;

pub type __base_0_WasmValue_PrintSymbol =
    __variant_detail___base_42433<0, WasmValue, i32, __union_0_0_WasmValue_PrintSymbol>;

#[cfg(feature = "unittests")]
pub type __base_0_NumType_RefType = __variant_detail___base_42433<0, NumType, RefType, __union_0_0_NumType_RefType>;

impl __base_1_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn ctor_0_Ok__string(this: *mut Self, p1: in_place_index_t<0>, __args: *mut Ok_<string>) {
        __union_1_0_Ok__string_ed4d::ctor_Ok__string(&raw mut (*this).__data, in_place_index_0, __args);
        (*this).__index = 0;
    }
}

impl<T: Copy>
    __variant_detail___base_42433<
        1,
        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_b582d<
            0,
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
            1,
            2,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_741_0558b(
        p1: in_place_index_t<0>,
        __args: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self {
            __data: __variant_detail___union_b582d::<
                0,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                1,
                2,
            >::new(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_1_022d {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_Provider(
        p1: in_place_index_t<0>,
        __args: *mut Ok_<unique_ptr_Provider>,
    ) -> Self {
        Self {
            __data: __union_1_0_0054::new_Ok__unique_ptr_Provider(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_Err__monostate(p1: in_place_index_t<1>, __args: Err_<monostate>) -> Self {
        Self {
            __data: __union_1_0_0054::new_1_Err__monostate(in_place_index_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_1_5b56 {
    #[inline]
    pub unsafe fn new_0_Ok__OwnedRelativeTo(
        p1: in_place_index_t<0>,
        __args: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        Self {
            __data: __union_1_0_ca76::new_Ok__OwnedRelativeTo(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy>
    __variant_detail___base_42433<0, _Types0, _Types1, __variant_detail___union_ee079<0, _Types0, _Types1, 1, 2>>
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_741_139bd(
        p1: in_place_index_t<0>,
        __args: _Types0,
    ) -> Self {
        Self {
            __data: __variant_detail___union_ee079::<0, _Types0, _Types1, 1, 2>::new(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_741_a4b83(
        p1: in_place_index_t<1>,
        __args: *mut _Types1,
    ) -> Self {
        Self { __data: __variant_detail___union_ee079::<0, _Types0, _Types1, 1, 2>::__variant_detail_new_in_place_index_t_1_T_724_bd8ab(in_place_index_1, __args), __index: 1, _of: std::marker::PhantomData }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy>
    __variant_detail___base_30e35<
        0,
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___union_7b3af<
            0,
            _Types0,
            _Types1,
            _Types2,
            __variant_detail___union_ee079<1, _Types1, _Types2, 2, 3>,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        Self {
            __data: __variant_detail___union_7b3af::<
                0,
                _Types0,
                _Types1,
                _Types2,
                __variant_detail___union_ee079<1, _Types1, _Types2, 2, 3>,
            >::new(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        Self {
            __data: __variant_detail___union_7b3af::<
                0,
                _Types0,
                _Types1,
                _Types2,
                __variant_detail___union_ee079<1, _Types1, _Types2, 2, 3>,
            >::__variant_detail_new_in_place_index_t_1_T_724_50fdb(in_place_index_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy>
    __variant_detail___base_42433<0, _Types0, _Types1, __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>>
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_741_be39d(
        p1: in_place_index_t<0>,
        __args: _Types0,
    ) -> Self {
        Self { __data: __variant_detail___union_39f7b::<0, _Types0, _Types1, 1, 2>::__variant_detail_new_in_place_index_t_0_T_724_b10a5(in_place_index_0, __args), __index: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_741_93429(
        p1: in_place_index_t<1>,
        __args: _Types1,
    ) -> Self {
        Self {
            __data: __variant_detail___union_39f7b::<0, _Types0, _Types1, 1, 2>::new_in_place_index_t_1(
                in_place_index_1,
                __args,
            ),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_741_c9949(
        p1: in_place_index_t<0>,
        __args: *mut _Types0,
    ) -> Self {
        Self { __data: __variant_detail___union_39f7b::<0, _Types0, _Types1, 1, 2>::__variant_detail_new_in_place_index_t_0_T_724_04623(in_place_index_0, __args), __index: 0, _of: std::marker::PhantomData }
    }
}

impl __base_0_monostate_f173 {
    #[inline]
    pub unsafe fn __variant_detail_new_0_monostate_in_place_index_t_0_monostate_ref_741_c34fa(
        p1: in_place_index_t<0>,
        __args: monostate,
    ) -> Self {
        Self {
            __data: __union_0_0_monostate_f731::new_monostate(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_CompareOperationHint_ref(p1: in_place_index_t<1>, __args: CompareOperationHint) -> Self {
        Self {
            __data: __union_0_0_monostate_f731::new_1_CompareOperationHint_ref(in_place_index_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2_BinaryOperationHint_ref(p1: in_place_index_t<2>, __args: BinaryOperationHint) -> Self {
        Self {
            __data: __union_0_0_monostate_f731::new_2_BinaryOperationHint_ref(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __variant_detail___base_42433<0, Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_741_10037(p1: in_place_index_t<0>, __args: Ok_<T>) -> Self {
        Self {
            __data: __variant_detail___union_c272f::<Ok_<T>>::new(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_741_b8cc5(
        p1: in_place_index_t<1>,
        __args: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            __data: __variant_detail___union_c272f::<Ok_<T>>::new_in_place_index_t_1(in_place_index_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_0_Ok__TimeZone_2da2 {
    #[inline]
    pub unsafe fn new_0_Ok__TimeZone(p1: in_place_index_t<0>, __args: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self {
            __data: __union_0_0_Ok__TimeZone_d7b8::new_Ok__TimeZone(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_0_0e5e {
    #[inline]
    pub unsafe fn new_0_HistogramUpdate(
        p1: in_place_index_t<0>,
        __args: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self {
            __data: __union_0_0_078a::new_HistogramUpdate(in_place_index_0, __args),
            __index: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_1_TimedHistogramUpdate(
        p1: in_place_index_t<1>,
        __args: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self {
            __data: __union_0_0_078a::new_1_TimedHistogramUpdate(in_place_index_1, __args),
            __index: 1,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2_StatsCounterUpdate(
        p1: in_place_index_t<2>,
        __args: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self {
            __data: __union_0_0_078a::new_2_StatsCounterUpdate(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types1: Copy>
    __variant_detail___base_30e35<
        0,
        OptionMatch_Wildcard<_Types1>,
        _Types1,
        *mut _Types1,
        __variant_detail___union_7b3af<
            0,
            OptionMatch_Wildcard<_Types1>,
            _Types1,
            *mut _Types1,
            __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, __args: *mut _Types1) -> Self {
        Self {
            __data: __variant_detail___union_7b3af::<
                0,
                OptionMatch_Wildcard<_Types1>,
                _Types1,
                *mut _Types1,
                __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
            >::new_in_place_index_t_2(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, _Types3: Copy>
    __variant_detail___base_0c6d9<
        0,
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        _Types3,
        __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t<2>, __args: *mut V<T>) -> Self {
        Self {
            __data: __variant_detail___union_a5a5b::<ValueMatch_Wildcard<T>, _Types3>::new(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_valueless_by_exception_const_313f1(self) -> bool {
        self.__variant_detail_index_const_af167() == variant_npos
    }

    #[inline]
    pub unsafe fn __variant_detail_index_const_af167(self) -> usize {
        if self.__index == 255 { variant_npos } else { self.__index as usize }
    }
}

impl __base_0_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_2_V_Word_ptr_ref(p1: in_place_index_t<2>, __args: *mut V<Word>) -> Self {
        Self {
            __data: __union_0_0_Wildcard_OpIndex_OpIndex_ptr::new_2_V_Word_ptr_ref(in_place_index_2, __args),
            __index: 2,
            _of: std::marker::PhantomData,
        }
    }
}

impl __base_0_Wildcard_ec52 {
    #[inline]
    pub unsafe fn new_3_u32_ref(p1: in_place_index_t<3>, __args: u32) -> Self {
        Self {
            __data: __union_0_0_Wildcard_ca23::new_3_u32_ref(in_place_index_3, __args),
            __index: 3,
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    __variant_detail___base_0c6d9<1, _Types0, _Types1, _Types2, _Types3, T>
{
    #[inline]
    pub unsafe fn __variant_detail_valueless_by_exception_const_83167(this: *const Self) -> bool {
        Self::__variant_detail_index_const_f4dab(this) == variant_npos
    }

    #[inline]
    pub unsafe fn __variant_detail_index_const_f4dab(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }

    #[inline]
    pub unsafe fn __variant_detail___as_base_25b45(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __variant_detail___as_base_7059d(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl<const _DestructibleTrait: i32, _Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    __variant_detail___base_30e35<_DestructibleTrait, _Types0, _Types1, _Types2, T>
{
    #[inline]
    pub unsafe fn __variant_detail_valueless_by_exception_const_c258d(this: *const Self) -> bool {
        Self::__variant_detail_index_const_c46d1(this) == variant_npos
    }

    #[inline]
    pub unsafe fn __variant_detail_index_const_c46d1(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }

    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

impl<const _DestructibleTrait: i32, _Types0: Copy, _Types1: Copy, T: Copy>
    __variant_detail___base_42433<_DestructibleTrait, _Types0, _Types1, T>
{
    #[inline]
    pub unsafe fn __variant_detail_valueless_by_exception_const_45167(this: *const Self) -> bool {
        Self::__variant_detail_index_const_ed213(this) == variant_npos
    }

    #[inline]
    pub unsafe fn __variant_detail_index_const_ed213(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> __variant_detail___base_42433<0, _Types0, _Types1, T> {
    #[inline]
    pub unsafe fn __variant_detail_valueless_by_exception_const_04313(self) -> bool {
        self.__variant_detail_index_const_0da27() == variant_npos
    }

    #[inline]
    pub unsafe fn __variant_detail_index_const_0da27(self) -> usize {
        if self.__index == 255 { variant_npos } else { self.__index as usize }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    __variant_detail___base_30e35<0, _Types0, _Types1, _Types2, T>
{
    #[inline]
    pub unsafe fn __variant_detail_valueless_by_exception_const_e6c9f(self) -> bool {
        self.__variant_detail_index_const_30bc7() == variant_npos
    }

    #[inline]
    pub unsafe fn __variant_detail_index_const_30bc7(self) -> usize {
        if self.__index == 255 { variant_npos } else { self.__index as usize }
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    __variant_detail___base_30e35<1, _Types0, _Types1, _Types2, T>
{
    #[inline]
    pub unsafe fn __variant_detail___as_base_bfaed(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __variant_detail___as_base_e335f(this: *mut Self) -> *mut Self { this }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> __variant_detail___base_42433<1, _Types0, _Types1, T> {
    #[inline]
    pub unsafe fn __variant_detail___as_base_a5827(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __as_base_const(this: *const Self) -> *const Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___dtor_c42bd<_Traits, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type __dtor_fdc2 = __variant_detail___dtor_c42bd<
    __variant_detail___traits_1b87b<i8, ElementOfImplCorpusType>,
    __base_0_i8_ElementOfImplCorpusType,
>;

impl<T: Copy, U: Copy>
    __variant_detail___dtor_c42bd<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_6a8b9(p1: in_place_index_t<0>, p2: T) -> Self {
        Self { base: __variant_detail___base_42433::<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>::__variant_detail_new_in_place_index_t_0_T_741_139bd(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_16f83(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self { base: __variant_detail___base_42433::<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>::__variant_detail_new_in_place_index_t_1_T_741_a4b83(p1, p2), _of: std::marker::PhantomData }
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __variant_detail___dtor_c42bd<__variant_detail___traits_1b87b<T, U>, __variant_detail___base_42433<0, T, U, V>>
{
    #[inline]
    pub unsafe fn __variant_detail___destroy_455b3(this: *mut Self) { (*this).base.__index = 255; }
}

impl<T: Copy, U: Copy, V: Copy>
    __variant_detail___dtor_c42bd<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___base_30e35<
            0,
            T,
            U,
            V,
            __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_8255b(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___base_30e35::<
                0,
                T,
                U,
                V,
                __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
            >::new_in_place_index_t_0(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_b2ba5(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __variant_detail___base_30e35::<
                0,
                T,
                U,
                V,
                __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
            >::new_in_place_index_t_1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __dtor_3643 = __variant_detail___dtor_c42bd<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, i32>,
    __base_0_ElementOfImplCorpusType_i32,
>;

impl<T: Copy, U: Copy>
    __variant_detail___dtor_c42bd<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_ad6a7(p1: in_place_index_t<0>, p2: T) -> Self {
        Self { base: __variant_detail___base_42433::<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>::__variant_detail_new_in_place_index_t_0_T_741_be39d(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_36a09(p1: in_place_index_t<1>, p2: U) -> Self {
        Self { base: __variant_detail___base_42433::<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>::__variant_detail_new_in_place_index_t_1_T_741_93429(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_d7851(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self { base: __variant_detail___base_42433::<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>::__variant_detail_new_in_place_index_t_0_T_741_c9949(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __dtor_3411 = __variant_detail___dtor_c42bd<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, u32>,
    __base_0_ElementOfImplCorpusType_u32,
>;

pub type __dtor___traits_ExitCodeT_SignalT_0 =
    __variant_detail___dtor_c42bd<__variant_detail___traits_1b87b<i32, i32>, __base_0_ExitCodeT_SignalT>;

impl __variant_detail___dtor_c42bd<__traits_monostate_4db2, __base_0_monostate_f173> {
    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self {
            base: __base_0_monostate_f173::__variant_detail_new_0_monostate_in_place_index_t_0_monostate_ref_741_c34fa(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_BinaryOperationHint_ref(
        p1: in_place_index_t<2>,
        p2: BinaryOperationHint,
    ) -> Self {
        Self { base: __base_0_monostate_f173::new_2_BinaryOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CompareOperationHint_ref(
        p1: in_place_index_t<1>,
        p2: CompareOperationHint,
    ) -> Self {
        Self { base: __base_0_monostate_f173::new_1_CompareOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl<T: Copy>
    __variant_detail___dtor_c42bd<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___base_42433<
            0,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_c272f<Ok_<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_59ead(p1: in_place_index_t<0>, p2: Ok_<T>) -> Self {
        Self {
            base: __variant_detail___base_42433::<
                0,
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_c272f<Ok_<T>>,
            >::__variant_detail_new_in_place_index_t_0_T_741_10037(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___base_42433::<
                0,
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_c272f<Ok_<T>>,
            >::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_741_b8cc5(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___dtor_c42bd<__traits_Ok__TimeZone_Err__TemporalError, __base_0_Ok__TimeZone_2da2> {
    #[inline]
    pub unsafe fn new_Ok__TimeZone_ref(p1: in_place_index_t<0>, p2: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self { base: __base_0_Ok__TimeZone_2da2::new_0_Ok__TimeZone(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __variant_detail___dtor_c42bd<__traits_HistogramUpdate_84f8, __base_0_0e5e> {
    #[inline]
    pub unsafe fn new_HistogramUpdate_ref(
        p1: in_place_index_t<0>,
        p2: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self { base: __base_0_0e5e::new_0_HistogramUpdate(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_StatsCounterUpdate_ref(
        p1: in_place_index_t<2>,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __base_0_0e5e::new_2_StatsCounterUpdate(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_TimedHistogramUpdate_ref(
        p1: in_place_index_t<1>,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __base_0_0e5e::new_1_TimedHistogramUpdate(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __dtor_a3f6 = __variant_detail___dtor_c42bd<
    __variant_detail___traits_1b87b<*mut Zone, *mut AccountingAllocator>,
    __base_0_Zone_ptr_6c10,
>;

impl<T: Copy>
    __variant_detail___dtor_c42bd<
        __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
        __variant_detail___base_30e35<
            0,
            OptionMatch_Wildcard<T>,
            T,
            *mut T,
            __variant_detail___union_7b3af<
                0,
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_0dac9(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __variant_detail___base_30e35::<
                0,
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___union_7b3af<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                >,
            >::new_in_place_index_t_2(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy>
    __variant_detail___dtor_c42bd<
        __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
        __variant_detail___base_0c6d9<
            0,
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_70775(p1: in_place_index_t<2>, p2: *mut V<T>) -> Self {
        Self {
            base: __variant_detail___base_0c6d9::<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                U,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
            >::new_in_place_index_t_2(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___dtor_c42bd<__traits_Wildcard_OpIndex_OpIndex_ptr, __base_0_Wildcard_OpIndex_OpIndex_ptr> {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_V_Word_ptr_ref(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self {
            base: __base_0_Wildcard_OpIndex_OpIndex_ptr::new_2_V_Word_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___dtor_c42bd<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52> {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t<3>, p2: u32) -> Self {
        Self { base: __base_0_Wildcard_ec52::new_3_u32_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __dtor___traits_GenericKind_u32_0 =
    __variant_detail___dtor_c42bd<__variant_detail___traits_1b87b<GenericKind, u32>, __base_0_GenericKind_u32>;

pub type __dtor___traits_WasmValue_PrintSymbol_0 =
    __variant_detail___dtor_c42bd<__variant_detail___traits_1b87b<WasmValue, i32>, __base_0_WasmValue_PrintSymbol>;

#[cfg(feature = "unittests")]
pub type __dtor___traits_NumType_RefType_0 =
    __variant_detail___dtor_c42bd<__variant_detail___traits_1b87b<NumType, RefType>, __base_0_NumType_RefType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor___destroy_Lambda<_Traits> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type __dtor___traits_i32_string_1___destroy_Lambda =
    __dtor___destroy_Lambda<__variant_detail___traits_1b87b<i32, string>>;

#[cfg(feature = "unittests")]
pub type __dtor_7f1e___destroy_Lambda =
    __dtor___destroy_Lambda<__variant_detail___traits_1b87b<tuple_7018, tuple_7018>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___dtor_ec50d<_Traits, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_Traits: Copy> __dtor___destroy_Lambda<_Traits> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __variant_detail_call_T_const_797_cd2d3<const N: usize>(
        this: *const Self,
        __alt: *mut __alt<N, CopyableAny>,
    ) {
        __alt::<N, CopyableAny>::__variant_detail_dtor_6f529(__alt);
    }

    #[inline]
    pub unsafe fn __variant_detail_call_T_const_797_b0fe5<const N: usize, T: Copy>(
        this: *const Self,
        __alt: *mut __alt<N, __Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        __alt::<N, __Cr_vector_a38e9<T, allocator<T>>>::__variant_detail_dtor_8b599(__alt);
    }

    #[inline]
    pub unsafe fn __variant_detail_call_T_const_797_b96f9<const N: usize>(
        this: *const Self,
        __alt: *mut __alt<N, string>,
    ) {
        __alt::<N, string>::__variant_detail_dtor_8b669(__alt);
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __variant_detail___dtor_ec50d<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_8049d(p1: __valueless_t) -> Self {
        Self { base: __variant_detail___base_30e35::<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>::__variant_detail_new___valueless_t_e4d2f(p1), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __variant_detail___dtor_ec50d<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_3_T(
        p1: in_place_index_t<3>,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            base: __variant_detail___base_0c6d9::<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<0>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __variant_detail___base_0c6d9::<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >::new_in_place_index_t_0(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_622a9(p1: __valueless_t) -> Self {
        Self {
            base: __variant_detail___base_0c6d9::<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >::__variant_detail_new___valueless_t_50489(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_list_tuple_i8_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut list_tuple_i8,
    ) {
        __variant_detail___base_0c6d9::<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_2(
            this as *mut __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_list_ff33_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut list_ff33) {
        __variant_detail___base_0c6d9::<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >::ctor(
            this as *mut __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __dtor___destroy_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_call_T_const_797_5ba95<const N: usize, U: Copy>(
        this: *const Self,
        __alt: *mut __alt<N, __Cr_list_f801f<__Cr_tuple_39ed7<U>, allocator<__Cr_tuple_39ed7<U>>>>,
    ) {
        __alt::<N, __Cr_list_f801f<__Cr_tuple_39ed7<U>, allocator<__Cr_tuple_39ed7<U>>>>::__variant_detail_dtor_6d793(
            __alt,
        );
    }
}

pub type __dtor___traits_i32_string_1 =
    __variant_detail___dtor_ec50d<__variant_detail___traits_1b87b<i32, string>, __base_1_i32_string>;

#[cfg(feature = "unittests")]
pub type __dtor_7f1e =
    __variant_detail___dtor_ec50d<__variant_detail___traits_1b87b<tuple_7018, tuple_7018>, __base_1_9fc3>;

#[cfg(feature = "unittests")]
impl __dtor_7f1e___destroy_Lambda {
    #[inline]
    pub unsafe fn __variant_detail_call_T_const_797_6b2cb<const N: usize>(
        this: *const Self,
        __alt: *mut __alt<N, tuple_7018>,
    ) {
        __alt::<N, tuple_7018>::__variant_detail_dtor_195e1(__alt);
    }
}

impl<T: Copy>
    __variant_detail___dtor_ec50d<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___base_42433<
            1,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___base_42433::<
                1,
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_741_23ca3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___dtor_ec50d<__traits_Ok__string_Err__TemporalError, __base_1_Ok__string_Err__TemporalError> {
    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_Ok__string_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut Ok_<string>,
    ) {
        __base_1_Ok__string_Err__TemporalError::ctor_0_Ok__string(
            this as *mut __base_1_Ok__string_Err__TemporalError,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_59a4e(this: *mut Self) {
        if !__base_1_Ok__string_Err__TemporalError::__variant_detail_valueless_by_exception_const_45167(
            this as *const __base_1_Ok__string_Err__TemporalError,
        ) {
            __visitation___base::__visit_alt_Lambda_f239(
                &mut __dtor___destroy_Lambda::<__traits_Ok__string_Err__TemporalError> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_97a89(this: *mut Self) {
        Self::__variant_detail___destroy_59a4e(this);
        __base_1_Ok__string_Err__TemporalError::__variant_detail_dtor_94689(
            this as *mut __base_1_Ok__string_Err__TemporalError,
        );
    }
}

impl __dtor___destroy_Lambda<__traits_Ok__string_Err__TemporalError> {
    #[inline]
    pub unsafe fn call___alt_0_Ok__string(this: *const Self, __alt: *mut __alt_0_Ok__string) {
        __alt_0_Ok__string::__variant_detail_dtor_d6fc4(__alt);
    }
}

impl<T: Copy>
    __variant_detail___dtor_ec50d<
        __variant_detail___traits_1b87b<
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
        >,
        __variant_detail___base_42433<
            1,
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_b582d<
                0,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                1,
                2,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_0_T(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self {
            base: __variant_detail___base_42433::<
                1,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_b582d<
                    0,
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                    1,
                    2,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_741_0558b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___dtor_ec50d<__traits_93c5, __base_1_35f7> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_5ee64(this: *mut Self) {
        if !__base_1_35f7::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_35f7) {
            __visitation___base::__visit_alt_Lambda_4822(
                &mut __dtor___destroy_Lambda::<__traits_93c5> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_8ce59(this: *mut Self) {
        Self::__variant_detail___destroy_5ee64(this);
        __base_1_35f7::__variant_detail_dtor_94689(this as *mut __base_1_35f7);
    }
}

impl __dtor___destroy_Lambda<__traits_93c5> {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_Duration(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_Duration) {
        __alt_0_Ok__unique_ptr_Duration::__variant_detail_dtor_4d17d(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_b1dd, __base_1_a0c7> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_e1332(this: *mut Self) {
        if !__base_1_a0c7::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_a0c7) {
            __visitation___base::__visit_alt_Lambda_ee18(
                &mut __dtor___destroy_Lambda::<__traits_b1dd> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_bffac(this: *mut Self) {
        Self::__variant_detail___destroy_e1332(this);
        __base_1_a0c7::__variant_detail_dtor_94689(this as *mut __base_1_a0c7);
    }
}

impl __dtor___destroy_Lambda<__traits_b1dd> {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_Instant(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_Instant) {
        __alt_0_Ok__unique_ptr_Instant::__variant_detail_dtor_b6bd0(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_35c4, __base_1_6b92> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_43901(this: *mut Self) {
        if !__base_1_6b92::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_6b92) {
            __visitation___base::__visit_alt_Lambda_4273(
                &mut __dtor___destroy_Lambda::<__traits_35c4> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_188e5(this: *mut Self) {
        Self::__variant_detail___destroy_43901(this);
        __base_1_6b92::__variant_detail_dtor_94689(this as *mut __base_1_6b92);
    }
}

impl __dtor___destroy_Lambda<__traits_35c4> {
    #[inline]
    pub unsafe fn call_20eb(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_ParsedDate) {
        __alt_0_Ok__unique_ptr_ParsedDate::__variant_detail_dtor_cca25(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_a032, __base_1_ffd6> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_9714d(this: *mut Self) {
        if !__base_1_ffd6::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_ffd6) {
            __visitation___base::__visit_alt_Lambda_c24f(
                &mut __dtor___destroy_Lambda::<__traits_a032> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_93ce6(this: *mut Self) {
        Self::__variant_detail___destroy_9714d(this);
        __base_1_ffd6::__variant_detail_dtor_94689(this as *mut __base_1_ffd6);
    }
}

impl __dtor___destroy_Lambda<__traits_a032> {
    #[inline]
    pub unsafe fn call_a1ef(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_ParsedDateTime) {
        __alt_0_Ok__unique_ptr_ParsedDateTime::__variant_detail_dtor_a4be3(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_271a, __base_1_3fdb> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_4f441(this: *mut Self) {
        if !__base_1_3fdb::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_3fdb) {
            __visitation___base::__visit_alt_Lambda_cc0b(
                &mut __dtor___destroy_Lambda::<__traits_271a> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_1e3f9(this: *mut Self) {
        Self::__variant_detail___destroy_4f441(this);
        __base_1_3fdb::__variant_detail_dtor_94689(this as *mut __base_1_3fdb);
    }
}

impl __dtor___destroy_Lambda<__traits_271a> {
    #[inline]
    pub unsafe fn call_fbe5(this: *const Self, __alt: *mut __alt_0_cfa0) {
        __alt_0_cfa0::__variant_detail_dtor_99a93(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_5836, __base_1_09c9> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_3b728(this: *mut Self) {
        if !__base_1_09c9::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_09c9) {
            __visitation___base::__visit_alt_Lambda_d43a(
                &mut __dtor___destroy_Lambda::<__traits_5836> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_30b79(this: *mut Self) {
        Self::__variant_detail___destroy_3b728(this);
        __base_1_09c9::__variant_detail_dtor_94689(this as *mut __base_1_09c9);
    }
}

impl __dtor___destroy_Lambda<__traits_5836> {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_PlainDate(
        this: *const Self,
        __alt: *mut __alt_0_Ok__unique_ptr_PlainDate,
    ) {
        __alt_0_Ok__unique_ptr_PlainDate::__variant_detail_dtor_728ec(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_75ce, __base_1_c10e> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_07529(this: *mut Self) {
        if !__base_1_c10e::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_c10e) {
            __visitation___base::__visit_alt_Lambda_64f1(
                &mut __dtor___destroy_Lambda::<__traits_75ce> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_35a4f(this: *mut Self) {
        Self::__variant_detail___destroy_07529(this);
        __base_1_c10e::__variant_detail_dtor_94689(this as *mut __base_1_c10e);
    }
}

impl __dtor___destroy_Lambda<__traits_75ce> {
    #[inline]
    pub unsafe fn call_0f49(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_PlainDateTime) {
        __alt_0_Ok__unique_ptr_PlainDateTime::__variant_detail_dtor_f085b(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_d2d6, __base_1_d2eb> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_1a790(this: *mut Self) {
        if !__base_1_d2eb::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_d2eb) {
            __visitation___base::__visit_alt_Lambda_cfbc(
                &mut __dtor___destroy_Lambda::<__traits_d2d6> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_b5dc4(this: *mut Self) {
        Self::__variant_detail___destroy_1a790(this);
        __base_1_d2eb::__variant_detail_dtor_94689(this as *mut __base_1_d2eb);
    }
}

impl __dtor___destroy_Lambda<__traits_d2d6> {
    #[inline]
    pub unsafe fn call_3a14(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_PlainMonthDay) {
        __alt_0_Ok__unique_ptr_PlainMonthDay::__variant_detail_dtor_38903(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_83c0, __base_1_bf79> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_24e99(this: *mut Self) {
        if !__base_1_bf79::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_bf79) {
            __visitation___base::__visit_alt_Lambda_b73f(
                &mut __dtor___destroy_Lambda::<__traits_83c0> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_ea72e(this: *mut Self) {
        Self::__variant_detail___destroy_24e99(this);
        __base_1_bf79::__variant_detail_dtor_94689(this as *mut __base_1_bf79);
    }
}

impl __dtor___destroy_Lambda<__traits_83c0> {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_PlainTime(
        this: *const Self,
        __alt: *mut __alt_0_Ok__unique_ptr_PlainTime,
    ) {
        __alt_0_Ok__unique_ptr_PlainTime::__variant_detail_dtor_60236(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_2af9, __base_1_bb6b> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_a95db(this: *mut Self) {
        if !__base_1_bb6b::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_bb6b) {
            __visitation___base::__visit_alt_Lambda_772c(
                &mut __dtor___destroy_Lambda::<__traits_2af9> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_6610c(this: *mut Self) {
        Self::__variant_detail___destroy_a95db(this);
        __base_1_bb6b::__variant_detail_dtor_94689(this as *mut __base_1_bb6b);
    }
}

impl __dtor___destroy_Lambda<__traits_2af9> {
    #[inline]
    pub unsafe fn call_cd54(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_PlainYearMonth) {
        __alt_0_Ok__unique_ptr_PlainYearMonth::__variant_detail_dtor_73dc1(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_6db2, __base_1_022d> {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_Ok__unique_ptr_Provider_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<unique_ptr_Provider>,
    ) -> Self {
        Self { base: __base_1_022d::new_0_Ok__unique_ptr_Provider(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__monostate_ref(p1: in_place_index_t<1>, p2: Err_<monostate>) -> Self {
        Self { base: __base_1_022d::new_1_Err__monostate(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_043d5(this: *mut Self) {
        if !__base_1_022d::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_022d) {
            __visitation___base::__visit_alt_Lambda_c6f7(
                &mut __dtor___destroy_Lambda::<__traits_6db2> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_a5d6c(this: *mut Self) {
        Self::__variant_detail___destroy_043d5(this);
        __base_1_022d::__variant_detail_dtor_2b7c9(this as *mut __base_1_022d);
    }
}

impl __dtor___destroy_Lambda<__traits_6db2> {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_Provider(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_Provider) {
        __alt_0_Ok__unique_ptr_Provider::__variant_detail_dtor_da680(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_96c0, __base_1_556e> {
    #[inline]
    pub unsafe fn __variant_detail___destroy_cf378(this: *mut Self) {
        if !__base_1_556e::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_556e) {
            __visitation___base::__visit_alt_Lambda_f936(
                &mut __dtor___destroy_Lambda::<__traits_96c0> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_ee245(this: *mut Self) {
        Self::__variant_detail___destroy_cf378(this);
        __base_1_556e::__variant_detail_dtor_94689(this as *mut __base_1_556e);
    }
}

impl __dtor___destroy_Lambda<__traits_96c0> {
    #[inline]
    pub unsafe fn call_9faa(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_ZonedDateTime) {
        __alt_0_Ok__unique_ptr_ZonedDateTime::__variant_detail_dtor_fb192(__alt);
    }
}

impl __variant_detail___dtor_ec50d<__traits_72b8, __base_1_5b56> {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_Ok__OwnedRelativeTo_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        Self { base: __base_1_5b56::new_0_Ok__OwnedRelativeTo(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail___destroy_6bb64(this: *mut Self) {
        if !__base_1_5b56::__variant_detail_valueless_by_exception_const_45167(this as *const __base_1_5b56) {
            __visitation___base::__visit_alt_Lambda_add2(
                &mut __dtor___destroy_Lambda::<__traits_72b8> { _empty: 0, _of: std::marker::PhantomData },
                this,
            );
        }
        (*this).base.__index = 255;
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_61a52(this: *mut Self) {
        Self::__variant_detail___destroy_6bb64(this);
        __base_1_5b56::__variant_detail_dtor_94689(this as *mut __base_1_5b56);
    }
}

impl __dtor___destroy_Lambda<__traits_72b8> {
    #[inline]
    pub unsafe fn call___alt_0_Ok__OwnedRelativeTo(this: *const Self, __alt: *mut __alt_0_Ok__OwnedRelativeTo) {
        __alt_0_Ok__OwnedRelativeTo::__variant_detail_dtor_36d5b(__alt);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor<_Traits, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type __ctor_3463 = __ctor<__variant_detail___traits_1b87b<i8, ElementOfImplCorpusType>, __dtor_fdc2>;

impl<T: Copy, U: Copy>
    __ctor<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___dtor_c42bd<
            __variant_detail___traits_1b87b<T, U>,
            __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_0f5f5(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_6a8b9(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_fbc27(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_1_T_16f83(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __ctor_7157 = __ctor<
    __traits_CopyableAny_2370,
    __variant_detail___dtor_ec50d<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
>;

#[cfg(feature = "unittests")]
pub type __ctor_5be1 = __ctor<
    __traits_CopyableAny_afc7,
    __variant_detail___dtor_ec50d<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
>;

impl<T: Copy, U: Copy, V: Copy>
    __ctor<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___dtor_ec50d<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_cad95(p1: __valueless_t) -> Self {
        Self {
            base: __variant_detail___dtor_ec50d::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
            >::__variant_detail_new___valueless_t_8049d(p1),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __ctor_97bb = __ctor<__traits_296e, __variant_detail___dtor_c42bd<__traits_296e, __base_0_af66>>;

impl<T: Copy, U: Copy, V: Copy>
    __ctor<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___dtor_c42bd<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___base_30e35<
                0,
                T,
                U,
                V,
                __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_c42df(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    V,
                    __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_8255b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_59b7f(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    V,
                    __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_b2ba5(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __ctor_e681 = __ctor<__variant_detail___traits_1b87b<ElementOfImplCorpusType, i32>, __dtor_3643>;

impl<T: Copy, U: Copy>
    __ctor<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___dtor_c42bd<
            __variant_detail___traits_1b87b<T, U>,
            __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_b08a5(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_ad6a7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_7f5d7(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_1_T_36a09(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_bc813(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_d7851(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __ctor_d71c = __ctor<__traits_4550, __variant_detail___dtor_ec50d<__traits_4550, __base_1_49a7>>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __ctor<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___dtor_ec50d<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_3_T(
        p1: in_place_index_t<3>,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            base: __variant_detail___dtor_ec50d::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<0>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __variant_detail___dtor_ec50d::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_0_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_a5741(p1: __valueless_t) -> Self {
        Self {
            base: __variant_detail___dtor_ec50d::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >::__variant_detail_new___valueless_t_622a9(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_list_tuple_i8_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut list_tuple_i8,
    ) {
        __variant_detail___dtor_ec50d::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_2_list_tuple_i8_ref(
            this as *mut __variant_detail___dtor_ec50d<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_list_ff33_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut list_ff33) {
        __variant_detail___dtor_ec50d::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >::ctor_list_ff33_ref(
            this as *mut __variant_detail___dtor_ec50d<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __ctor_9966 = __ctor<__traits_7b04, __variant_detail___dtor_ec50d<__traits_7b04, __base_1_9e50>>;

pub type __ctor_b05d = __ctor<__variant_detail___traits_1b87b<ElementOfImplCorpusType, u32>, __dtor_3411>;

pub type __ctor___traits_ExitCodeT_SignalT =
    __ctor<__variant_detail___traits_1b87b<i32, i32>, __dtor___traits_ExitCodeT_SignalT_0>;

pub type __ctor_e84a = __ctor<
    __traits_i32_pair_Register_ValueKind,
    __variant_detail___dtor_c42bd<__traits_i32_pair_Register_ValueKind, __base_0_i32_pair_Register_ValueKind>,
>;

pub type __ctor___traits_i32_string =
    __ctor<__variant_detail___traits_1b87b<i32, string>, __dtor___traits_i32_string_1>;

#[cfg(feature = "unittests")]
pub type __ctor_aca6 =
    __ctor<__traits_monostate_25bd, __variant_detail___dtor_ec50d<__traits_monostate_25bd, __base_1_monostate_dce1>>;

#[cfg(feature = "unittests")]
pub type __ctor_fefc = __ctor<
    __traits_monostate_usize_26d2,
    __variant_detail___dtor_ec50d<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
>;

pub type __ctor_0a8e =
    __ctor<__traits_monostate_4db2, __variant_detail___dtor_c42bd<__traits_monostate_4db2, __base_0_monostate_f173>>;

impl __ctor_0a8e {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_monostate_ref_b6bc6(
        p1: in_place_index_t<0>,
        p2: monostate,
    ) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<__traits_monostate_4db2, __base_0_monostate_f173>::new_monostate_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_BinaryOperationHint_ref(
        p1: in_place_index_t<2>,
        p2: BinaryOperationHint,
    ) -> Self {
        Self { base: __variant_detail___dtor_c42bd::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_2_BinaryOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CompareOperationHint_ref(
        p1: in_place_index_t<1>,
        p2: CompareOperationHint,
    ) -> Self {
        Self { base: __variant_detail___dtor_c42bd::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_1_CompareOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type __ctor_b1e3 = __ctor<__traits_668c, __variant_detail___dtor_c42bd<__traits_668c, __base_0_f023>>;

#[cfg(feature = "unittests")]
pub type __ctor_659e = __ctor<__traits_e027, __variant_detail___dtor_ec50d<__traits_e027, __base_1_2ded>>;

#[cfg(feature = "unittests")]
pub type __ctor_9bd8 = __ctor<__variant_detail___traits_1b87b<tuple_7018, tuple_7018>, __dtor_7f1e>;

#[cfg(feature = "unittests")]
pub type __ctor_c2d8 = __ctor<__traits_4b88, __variant_detail___dtor_c42bd<__traits_4b88, __base_0_668b>>;

pub type __ctor_e8c9 = __ctor<
    __traits_Ok__bool_Err__TemporalError,
    __variant_detail___dtor_c42bd<__traits_Ok__bool_Err__TemporalError, __base_0_Ok__bool_Err__TemporalError>,
>;

pub type __ctor_5fef = __ctor<
    __traits_Ok__f64_Err__TemporalError,
    __variant_detail___dtor_c42bd<__traits_Ok__f64_Err__TemporalError, __base_0_Ok__f64_Err__TemporalError>,
>;

impl<T: Copy>
    __ctor<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___dtor_c42bd<
            __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
            __variant_detail___base_42433<
                0,
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_c272f<Ok_<T>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_b5fa1(p1: in_place_index_t<0>, p2: Ok_<T>) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_59ead(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_6f617(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __ctor_7bf1 = __ctor<
    __traits_Ok__isize_Err__TemporalError,
    __variant_detail___dtor_c42bd<__traits_Ok__isize_Err__TemporalError, __base_0_Ok__isize_Err__TemporalError>,
>;

pub type __ctor_5f97 = __ctor<
    __traits_Ok__i8_Err__TemporalError,
    __variant_detail___dtor_c42bd<__traits_Ok__i8_Err__TemporalError, __base_0_Ok__i8_Err__TemporalError>,
>;

pub type __ctor_813a = __ctor<
    __traits_Ok__string_Err__TemporalError,
    __variant_detail___dtor_ec50d<__traits_Ok__string_Err__TemporalError, __base_1_Ok__string_Err__TemporalError>,
>;

impl<T: Copy>
    __ctor<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___dtor_ec50d<
            __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
            __variant_detail___base_42433<
                1,
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_8f99d(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___dtor_ec50d::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    1,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                >,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __ctor_813a {
    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_Ok__string_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut Ok_<string>,
    ) {
        __variant_detail___dtor_ec50d::<__traits_Ok__string_Err__TemporalError, __base_1_Ok__string_Err__TemporalError>::ctor_in_place_index_t_0_Ok__string_ref(this as *mut __variant_detail___dtor_ec50d<__traits_Ok__string_Err__TemporalError, __base_1_Ok__string_Err__TemporalError>, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_2564a(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_Ok__string_Err__TemporalError, __base_1_Ok__string_Err__TemporalError>::__variant_detail_dtor_97a89(this as *mut __variant_detail___dtor_ec50d<__traits_Ok__string_Err__TemporalError, __base_1_Ok__string_Err__TemporalError>);
    }
}

pub type __ctor_4f4a = __ctor<__traits_93c5, __variant_detail___dtor_ec50d<__traits_93c5, __base_1_35f7>>;

impl<T: Copy>
    __ctor<
        __variant_detail___traits_1b87b<
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
        >,
        __variant_detail___dtor_ec50d<
            __variant_detail___traits_1b87b<
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
            >,
            __variant_detail___base_42433<
                1,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_b582d<
                    0,
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                    1,
                    2,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_3d35f(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self {
            base: __variant_detail___dtor_ec50d::<
                __variant_detail___traits_1b87b<
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                >,
                __variant_detail___base_42433<
                    1,
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_b582d<
                        0,
                        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        Err_<temporal_rs_TemporalError>,
                        1,
                        2,
                    >,
                >,
            >::new_in_place_index_t_0_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __ctor_4f4a {
    #[inline]
    pub unsafe fn __variant_detail_dtor_9e8a6(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_93c5, __base_1_35f7>::__variant_detail_dtor_8ce59(
            this as *mut __variant_detail___dtor_ec50d<__traits_93c5, __base_1_35f7>,
        );
    }
}

pub type __ctor_4642 = __ctor<__traits_b1dd, __variant_detail___dtor_ec50d<__traits_b1dd, __base_1_a0c7>>;

impl __ctor_4642 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_441d2(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_b1dd, __base_1_a0c7>::__variant_detail_dtor_bffac(
            this as *mut __variant_detail___dtor_ec50d<__traits_b1dd, __base_1_a0c7>,
        );
    }
}

pub type __ctor_36f9 = __ctor<__traits_35c4, __variant_detail___dtor_ec50d<__traits_35c4, __base_1_6b92>>;

impl __ctor_36f9 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_34d02(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_35c4, __base_1_6b92>::__variant_detail_dtor_188e5(
            this as *mut __variant_detail___dtor_ec50d<__traits_35c4, __base_1_6b92>,
        );
    }
}

pub type __ctor_1e52 = __ctor<__traits_a032, __variant_detail___dtor_ec50d<__traits_a032, __base_1_ffd6>>;

impl __ctor_1e52 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_5936c(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_a032, __base_1_ffd6>::__variant_detail_dtor_93ce6(
            this as *mut __variant_detail___dtor_ec50d<__traits_a032, __base_1_ffd6>,
        );
    }
}

pub type __ctor_0600 = __ctor<__traits_271a, __variant_detail___dtor_ec50d<__traits_271a, __base_1_3fdb>>;

impl __ctor_0600 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_98c78(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_271a, __base_1_3fdb>::__variant_detail_dtor_1e3f9(
            this as *mut __variant_detail___dtor_ec50d<__traits_271a, __base_1_3fdb>,
        );
    }
}

pub type __ctor_3766 = __ctor<__traits_5836, __variant_detail___dtor_ec50d<__traits_5836, __base_1_09c9>>;

impl __ctor_3766 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_f3909(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_5836, __base_1_09c9>::__variant_detail_dtor_30b79(
            this as *mut __variant_detail___dtor_ec50d<__traits_5836, __base_1_09c9>,
        );
    }
}

pub type __ctor_1237 = __ctor<__traits_75ce, __variant_detail___dtor_ec50d<__traits_75ce, __base_1_c10e>>;

impl __ctor_1237 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_b3496(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_75ce, __base_1_c10e>::__variant_detail_dtor_35a4f(
            this as *mut __variant_detail___dtor_ec50d<__traits_75ce, __base_1_c10e>,
        );
    }
}

pub type __ctor_c68e = __ctor<__traits_d2d6, __variant_detail___dtor_ec50d<__traits_d2d6, __base_1_d2eb>>;

impl __ctor_c68e {
    #[inline]
    pub unsafe fn __variant_detail_dtor_6d07e(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_d2d6, __base_1_d2eb>::__variant_detail_dtor_b5dc4(
            this as *mut __variant_detail___dtor_ec50d<__traits_d2d6, __base_1_d2eb>,
        );
    }
}

pub type __ctor_c7d5 = __ctor<__traits_83c0, __variant_detail___dtor_ec50d<__traits_83c0, __base_1_bf79>>;

impl __ctor_c7d5 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_82ebf(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_83c0, __base_1_bf79>::__variant_detail_dtor_ea72e(
            this as *mut __variant_detail___dtor_ec50d<__traits_83c0, __base_1_bf79>,
        );
    }
}

pub type __ctor_d792 = __ctor<__traits_2af9, __variant_detail___dtor_ec50d<__traits_2af9, __base_1_bb6b>>;

impl __ctor_d792 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_fefb8(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_2af9, __base_1_bb6b>::__variant_detail_dtor_6610c(
            this as *mut __variant_detail___dtor_ec50d<__traits_2af9, __base_1_bb6b>,
        );
    }
}

pub type __ctor_b216 = __ctor<__traits_6db2, __variant_detail___dtor_ec50d<__traits_6db2, __base_1_022d>>;

impl __ctor_b216 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_Ok__unique_ptr_Provider_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<unique_ptr_Provider>,
    ) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_6db2, __base_1_022d>::new_in_place_index_t_0_Ok__unique_ptr_Provider_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__monostate_ref(p1: in_place_index_t<1>, p2: Err_<monostate>) -> Self {
        Self {
            base:
                __variant_detail___dtor_ec50d::<__traits_6db2, __base_1_022d>::new_in_place_index_t_1_Err__monostate_ref(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_c4caf(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_6db2, __base_1_022d>::__variant_detail_dtor_a5d6c(
            this as *mut __variant_detail___dtor_ec50d<__traits_6db2, __base_1_022d>,
        );
    }
}

pub type __ctor_e722 = __ctor<__traits_96c0, __variant_detail___dtor_ec50d<__traits_96c0, __base_1_556e>>;

impl __ctor_e722 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_220a3(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_96c0, __base_1_556e>::__variant_detail_dtor_ee245(
            this as *mut __variant_detail___dtor_ec50d<__traits_96c0, __base_1_556e>,
        );
    }
}

pub type __ctor_3396 = __ctor<__traits_72b8, __variant_detail___dtor_ec50d<__traits_72b8, __base_1_5b56>>;

impl __ctor_3396 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_Ok__OwnedRelativeTo_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        Self { base: __variant_detail___dtor_ec50d::<__traits_72b8, __base_1_5b56>::new_in_place_index_t_0_Ok__OwnedRelativeTo_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_e9ce1(this: *mut Self) {
        __variant_detail___dtor_ec50d::<__traits_72b8, __base_1_5b56>::__variant_detail_dtor_61a52(
            this as *mut __variant_detail___dtor_ec50d<__traits_72b8, __base_1_5b56>,
        );
    }
}

pub type __ctor_bda7 = __ctor<
    __traits_Ok__TimeZone_Err__TemporalError,
    __variant_detail___dtor_c42bd<__traits_Ok__TimeZone_Err__TemporalError, __base_0_Ok__TimeZone_2da2>,
>;

impl __ctor_bda7 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_Ok__TimeZone_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<temporal_rs_TimeZone>,
    ) -> Self {
        Self { base: __variant_detail___dtor_c42bd::<__traits_Ok__TimeZone_Err__TemporalError, __base_0_Ok__TimeZone_2da2>::new_Ok__TimeZone_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __ctor_687d = __ctor<__traits_2144, __variant_detail___dtor_c42bd<__traits_2144, __base_0_f6e5>>;

pub type __ctor_acfb =
    __ctor<__traits_HistogramUpdate_84f8, __variant_detail___dtor_c42bd<__traits_HistogramUpdate_84f8, __base_0_0e5e>>;

impl __ctor_acfb {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_HistogramUpdate_ref(
        p1: in_place_index_t<0>,
        p2: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self {
            base:
                __variant_detail___dtor_c42bd::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_HistogramUpdate_ref(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_StatsCounterUpdate_ref(
        p1: in_place_index_t<2>,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __variant_detail___dtor_c42bd::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_2_StatsCounterUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_TimedHistogramUpdate_ref(
        p1: in_place_index_t<1>,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __variant_detail___dtor_c42bd::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_1_TimedHistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __ctor_caa6 = __ctor<
    __traits_PageIterator_LargePageIterator,
    __variant_detail___dtor_c42bd<__traits_PageIterator_LargePageIterator, __base_0_PageIterator_LargePageIterator>,
>;

pub type __ctor_77fc = __ctor<__variant_detail___traits_1b87b<*mut Zone, *mut AccountingAllocator>, __dtor_a3f6>;

pub type __ctor_841b =
    __ctor<__traits_Wildcard_8b43, __variant_detail___dtor_c42bd<__traits_Wildcard_8b43, __base_0_Wildcard_c059>>;

pub type __ctor_6cf9 =
    __ctor<__traits_Wildcard_47cc, __variant_detail___dtor_c42bd<__traits_Wildcard_47cc, __base_0_Wildcard_bde9>>;

impl<T: Copy>
    __ctor<
        __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
        __variant_detail___dtor_c42bd<
            __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
            __variant_detail___base_30e35<
                0,
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___union_7b3af<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_ce29b(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___base_30e35<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_7b3af<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_0dac9(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __ctor_379e =
    __ctor<__traits_Wildcard_4a44, __variant_detail___dtor_c42bd<__traits_Wildcard_4a44, __base_0_Wildcard_2a3e>>;

pub type __ctor_ab48 = __ctor<
    __traits_Wildcard_OpIndex_OpIndex_ptr_f32,
    __variant_detail___dtor_c42bd<__traits_Wildcard_OpIndex_OpIndex_ptr_f32, __base_0_Wildcard_aae4>,
>;

impl<T: Copy, U: Copy>
    __ctor<
        __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
        __variant_detail___dtor_c42bd<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                U,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_a0027(p1: in_place_index_t<2>, p2: *mut V<T>) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_70775(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __ctor_774b = __ctor<
    __traits_Wildcard_OpIndex_OpIndex_ptr,
    __variant_detail___dtor_c42bd<__traits_Wildcard_OpIndex_OpIndex_ptr, __base_0_Wildcard_OpIndex_OpIndex_ptr>,
>;

impl __ctor_774b {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_V_Word_ptr_ref(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self {
            base: __variant_detail___dtor_c42bd::<
                __traits_Wildcard_OpIndex_OpIndex_ptr,
                __base_0_Wildcard_OpIndex_OpIndex_ptr,
            >::new_in_place_index_t_2_V_Word_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __ctor_35ce = __ctor<
    __traits_Wildcard_OpIndex_OpIndex_ptr_u32,
    __variant_detail___dtor_c42bd<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52>,
>;

impl __ctor_35ce {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_u32_ref(p1: in_place_index_t<3>, p2: u32) -> Self {
        Self { base: __variant_detail___dtor_c42bd::<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52>::new_in_place_index_t_3(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __ctor_b541 = __ctor<
    __traits_Wildcard_OpIndex_391a,
    __variant_detail___dtor_c42bd<__traits_Wildcard_OpIndex_391a, __base_0_Wildcard_3f23>,
>;

pub type __ctor___traits_GenericKind_u32 =
    __ctor<__variant_detail___traits_1b87b<GenericKind, u32>, __dtor___traits_GenericKind_u32_0>;

pub type __ctor___traits_WasmValue_PrintSymbol =
    __ctor<__variant_detail___traits_1b87b<WasmValue, i32>, __dtor___traits_WasmValue_PrintSymbol_0>;

#[cfg(feature = "unittests")]
pub type __ctor_c3ab = __ctor<
    __traits_FunctionType_17e1,
    __variant_detail___dtor_ec50d<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
>;

#[cfg(feature = "unittests")]
pub type __ctor___traits_NumType_RefType =
    __ctor<__variant_detail___traits_1b87b<NumType, RefType>, __dtor___traits_NumType_RefType_0>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor___generic_construct_Lambda<_Traits, _Rhs, T> {
    pub __lhs: *mut __ctor<_Traits, __variant_detail___dtor_ec50d<_Traits, T>>,
    pub _of: std::marker::PhantomData<(_Traits, _Rhs)>,
}

#[cfg(feature = "unittests")]
pub type __ctor_fefc___generic_construct_9641_Lambda = __ctor___generic_construct_Lambda<
    __traits_monostate_usize_26d2,
    *const __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
    __base_1_monostate_a896,
>;

#[cfg(feature = "unittests")]
pub type __ctor_fefc___generic_construct_30a9_Lambda = __ctor___generic_construct_Lambda<
    __traits_monostate_usize_26d2,
    __variant_detail___move_constructor_0d429<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
    __base_1_monostate_a896,
>;

#[cfg(feature = "unittests")]
pub type __ctor_659e___generic_construct_e9f4_Lambda = __ctor___generic_construct_Lambda<
    __traits_e027,
    __variant_detail___move_constructor_0d429<__traits_e027, __base_1_2ded>,
    __base_1_2ded,
>;

#[cfg(feature = "unittests")]
pub type __ctor_659e___generic_construct_db0e_Lambda = __ctor___generic_construct_Lambda<
    __traits_e027,
    *const __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>,
    __base_1_2ded,
>;

#[cfg(feature = "unittests")]
pub type __ctor_d71c___generic_construct_c408_Lambda = __ctor___generic_construct_Lambda<
    __traits_4550,
    *const __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>,
    __base_1_49a7,
>;

#[cfg(feature = "unittests")]
pub type __ctor_d71c___generic_construct_ea7e_Lambda = __ctor___generic_construct_Lambda<
    __traits_4550,
    __variant_detail___move_constructor_0d429<__traits_4550, __base_1_49a7>,
    __base_1_49a7,
>;

#[cfg(feature = "unittests")]
pub type __ctor_aca6___generic_construct_1a17_Lambda = __ctor___generic_construct_Lambda<
    __traits_monostate_25bd,
    __variant_detail___move_constructor_0d429<__traits_monostate_25bd, __base_1_monostate_dce1>,
    __base_1_monostate_dce1,
>;

#[cfg(feature = "unittests")]
pub type __ctor_aca6___generic_construct_9479_Lambda = __ctor___generic_construct_Lambda<
    __traits_monostate_25bd,
    *const __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>,
    __base_1_monostate_dce1,
>;

#[cfg(feature = "unittests")]
pub type __ctor_9966___generic_construct_15e9_Lambda = __ctor___generic_construct_Lambda<
    __traits_7b04,
    *const __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>,
    __base_1_9e50,
>;

#[cfg(feature = "unittests")]
pub type __ctor_9966___generic_construct_f2bf_Lambda = __ctor___generic_construct_Lambda<
    __traits_7b04,
    __variant_detail___move_constructor_0d429<__traits_7b04, __base_1_9e50>,
    __base_1_9e50,
>;

#[cfg(feature = "unittests")]
pub type __ctor_7157___generic_construct_05c6_Lambda = __ctor___generic_construct_Lambda<
    __traits_CopyableAny_2370,
    *const __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
    __base_1_CopyableAny_c312,
>;

#[cfg(feature = "unittests")]
pub type __ctor_7157___generic_construct_bcd9_Lambda = __ctor___generic_construct_Lambda<
    __traits_CopyableAny_2370,
    __variant_detail___move_constructor_0d429<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
    __base_1_CopyableAny_c312,
>;

#[cfg(feature = "unittests")]
pub type __ctor_5be1___generic_construct_7c08_Lambda = __ctor___generic_construct_Lambda<
    __traits_CopyableAny_afc7,
    *const __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
    __base_1_CopyableAny_5146,
>;

#[cfg(feature = "unittests")]
pub type __ctor_5be1___generic_construct_2e81_Lambda = __ctor___generic_construct_Lambda<
    __traits_CopyableAny_afc7,
    __variant_detail___move_constructor_0d429<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
    __base_1_CopyableAny_5146,
>;

#[cfg(feature = "unittests")]
pub type __ctor_c3ab___generic_construct_7013_Lambda = __ctor___generic_construct_Lambda<
    __traits_FunctionType_17e1,
    __variant_detail___move_constructor_0d429<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
    __base_1_FunctionType_a40a,
>;

#[cfg(feature = "unittests")]
pub type __ctor_c3ab___generic_construct_f304_Lambda = __ctor___generic_construct_Lambda<
    __traits_FunctionType_17e1,
    *const __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
    __base_1_FunctionType_a40a,
>;

#[cfg(feature = "unittests")]
impl<T: Copy, _Rhs: Copy>
    __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        _Rhs,
        __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call___alt_0_ElementOfImplCorpusType_ref(
        this: *const Self,
        __rhs_alt: __alt<0, ElementOfImplCorpusType>,
    ) {
        __Cr___construct_at_T_in_place_index_t_0_ref_ElementOfImplCorpusTyp_92a97::<T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            __rhs_alt.__value,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        *const __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
        __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_call___alt_1_82e1_ref_const_834_11817(
        this: *const Self,
        __rhs_alt: *const __alt<1, list_ff33>,
    ) {
        __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_52215::<T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_call___alt_2_list_tuple_i8_ref_const_834_3089f(
        this: *const Self,
        __rhs_alt: *const __alt<2, list_tuple_i8>,
    ) {
        __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_27011::<T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw const (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_call_T_const_834_88033(
        this: *const Self,
        __rhs_alt: *const __alt<3, __Cr_vector_a38e9<T, allocator<T>>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___construct_at_T_in_place_index_t_3_ref_T_43_28e39::<T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw const (*__rhs_alt).__value,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___move_constructor_0d429<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
        __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_call___alt_1_82e1_ref_const_834_d3b5f(
        this: *const Self,
        __rhs_alt: *mut __alt<1, list_ff33>,
    ) {
        __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_ed6f3::<T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_call___alt_2_list_tuple_i8_ref_const_834_c9b4d(
        this: *const Self,
        __rhs_alt: *mut __alt<2, list_tuple_i8>,
    ) {
        __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_80c23::<T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            &raw mut (*__rhs_alt).__value,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_call_T_const_834_7633b(
        this: *const Self,
        __rhs_alt: *mut __alt<3, __Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        __Cr___construct_at_T_in_place_index_t_3_ref_T_43_97085::<T>(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_3,
            &raw mut (*__rhs_alt).__value,
        );
    }
}

#[cfg(feature = "unittests")]
impl<_Rhs: Copy> __ctor___generic_construct_Lambda<__traits_monostate_25bd, _Rhs, __base_1_monostate_dce1> {
    #[inline]
    pub unsafe fn __variant_detail_call___alt_0_monostate_ref_const_834_c0c5f(
        this: *const Self,
        __rhs_alt: __alt<0, monostate>,
    ) {
        __construct_at___union_1_0_monostate_959e_ptr(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            __rhs_alt.__value,
        );
    }
}

#[cfg(feature = "unittests")]
impl<_Rhs: Copy> __ctor___generic_construct_Lambda<__traits_monostate_usize_26d2, _Rhs, __base_1_monostate_a896> {
    #[inline]
    pub unsafe fn __variant_detail_call___alt_0_monostate_ref_const_834_c8161(
        this: *const Self,
        __rhs_alt: __alt<0, monostate>,
    ) {
        __Cr___construct_at___union_1_0_monostate_3ca4_ptr_in_place_index_t_bce7f(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_0,
            __rhs_alt.__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_1_usize_ref(this: *const Self, __rhs_alt: __alt<1, usize>) {
        __Cr___construct_at___union_1_0_monostate_3ca4_ptr_in_place_index_t_d31b3(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_1,
            __rhs_alt.__value,
        );
    }

    #[inline]
    pub unsafe fn call___alt_2_f64_ref(this: *const Self, __rhs_alt: __alt<2, f64>) {
        __Cr___construct_at___union_1_0_monostate_3ca4_ptr_in_place_index_t_4950d(
            &raw mut (*(*this).__lhs).base.base.__data,
            in_place_index_2,
            __rhs_alt.__value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___move_constructor_6a859<_Traits, T> {
    pub base: __ctor<_Traits, __variant_detail___dtor_c42bd<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type __move_constructor_1163 = __variant_detail___move_constructor_6a859<
    __variant_detail___traits_1b87b<i8, ElementOfImplCorpusType>,
    __base_0_i8_ElementOfImplCorpusType,
>;

impl<T: Copy, U: Copy>
    __variant_detail___move_constructor_6a859<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_fd841(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_0f5f5(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_2693f(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_fbc27(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __variant_detail___move_constructor_6a859<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___base_30e35<
            0,
            T,
            U,
            V,
            __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_23a01(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<
                        0,
                        T,
                        U,
                        V,
                        __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_c42df(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_9f7f3(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<
                        0,
                        T,
                        U,
                        V,
                        __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_59b7f(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __move_constructor_cfb5 = __variant_detail___move_constructor_6a859<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, i32>,
    __base_0_ElementOfImplCorpusType_i32,
>;

impl<T: Copy, U: Copy>
    __variant_detail___move_constructor_6a859<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_4f30d(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_b08a5(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_69123(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_7f5d7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_ffd61(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_bc813(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __move_constructor_cd7a = __variant_detail___move_constructor_6a859<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, u32>,
    __base_0_ElementOfImplCorpusType_u32,
>;

pub type __move_constructor___traits_ExitCodeT_SignalT_0 =
    __variant_detail___move_constructor_6a859<__variant_detail___traits_1b87b<i32, i32>, __base_0_ExitCodeT_SignalT>;

impl __variant_detail___move_constructor_6a859<__traits_monostate_4db2, __base_0_monostate_f173> {
    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self {
            base: __ctor_0a8e::__variant_detail_new_in_place_index_t_0_monostate_ref_b6bc6(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_BinaryOperationHint_ref(
        p1: in_place_index_t<2>,
        p2: BinaryOperationHint,
    ) -> Self {
        Self {
            base: __ctor_0a8e::new_in_place_index_t_2_BinaryOperationHint_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CompareOperationHint_ref(
        p1: in_place_index_t<1>,
        p2: CompareOperationHint,
    ) -> Self {
        Self {
            base: __ctor_0a8e::new_in_place_index_t_1_CompareOperationHint_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __variant_detail___move_constructor_6a859<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___base_42433<
            0,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_c272f<Ok_<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_50573(p1: in_place_index_t<0>, p2: Ok_<T>) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                    __variant_detail___base_42433<
                        0,
                        Ok_<T>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_c272f<Ok_<T>>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_b5fa1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                    __variant_detail___base_42433<
                        0,
                        Ok_<T>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_c272f<Ok_<T>>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_6f617(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___move_constructor_6a859<__traits_Ok__TimeZone_Err__TemporalError, __base_0_Ok__TimeZone_2da2> {
    #[inline]
    pub unsafe fn new_Ok__TimeZone_ref(p1: in_place_index_t<0>, p2: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self { base: __ctor_bda7::new_in_place_index_t_0_Ok__TimeZone_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __variant_detail___move_constructor_6a859<__traits_HistogramUpdate_84f8, __base_0_0e5e> {
    #[inline]
    pub unsafe fn new_HistogramUpdate_ref(
        p1: in_place_index_t<0>,
        p2: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self { base: __ctor_acfb::new_in_place_index_t_0_HistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_StatsCounterUpdate_ref(
        p1: in_place_index_t<2>,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __ctor_acfb::new_in_place_index_t_2_StatsCounterUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_TimedHistogramUpdate_ref(
        p1: in_place_index_t<1>,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self {
            base: __ctor_acfb::new_in_place_index_t_1_TimedHistogramUpdate_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __move_constructor_db77 = __variant_detail___move_constructor_6a859<
    __variant_detail___traits_1b87b<*mut Zone, *mut AccountingAllocator>,
    __base_0_Zone_ptr_6c10,
>;

impl<T: Copy>
    __variant_detail___move_constructor_6a859<
        __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
        __variant_detail___base_30e35<
            0,
            OptionMatch_Wildcard<T>,
            T,
            *mut T,
            __variant_detail___union_7b3af<
                0,
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_4617d(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<T>,
                            T,
                            *mut T,
                            __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_ce29b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy>
    __variant_detail___move_constructor_6a859<
        __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
        __variant_detail___base_0c6d9<
            0,
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_7442f(p1: in_place_index_t<2>, p2: *mut V<T>) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___dtor_c42bd<
                    __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                    __variant_detail___base_0c6d9<
                        0,
                        ValueMatch_Wildcard<T>,
                        OpIndex,
                        *mut OpIndex,
                        U,
                        __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_a0027(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl
    __variant_detail___move_constructor_6a859<
        __traits_Wildcard_OpIndex_OpIndex_ptr,
        __base_0_Wildcard_OpIndex_OpIndex_ptr,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_2_V_Word_ptr_ref(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self { base: __ctor_774b::new_in_place_index_t_2_V_Word_ptr_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __variant_detail___move_constructor_6a859<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52> {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t<3>, p2: u32) -> Self {
        Self { base: __ctor_35ce::new_in_place_index_t_3_u32_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __move_constructor___traits_GenericKind_u32_0 = __variant_detail___move_constructor_6a859<
    __variant_detail___traits_1b87b<GenericKind, u32>,
    __base_0_GenericKind_u32,
>;

pub type __move_constructor___traits_WasmValue_PrintSymbol_0 = __variant_detail___move_constructor_6a859<
    __variant_detail___traits_1b87b<WasmValue, i32>,
    __base_0_WasmValue_PrintSymbol,
>;

#[cfg(feature = "unittests")]
pub type __move_constructor___traits_NumType_RefType_0 = __variant_detail___move_constructor_6a859<
    __variant_detail___traits_1b87b<NumType, RefType>,
    __base_0_NumType_RefType,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___move_constructor_0d429<_Traits, T> {
    pub base: __ctor<_Traits, __variant_detail___dtor_ec50d<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<T: Copy, U: Copy, V: Copy>
    __variant_detail___move_constructor_0d429<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_e3249(p1: __valueless_t) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___dtor_ec50d<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >::__variant_detail_new___valueless_t_cad95(p1),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __variant_detail___move_constructor_0d429<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_3_T(
        p1: in_place_index_t<3>,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___dtor_ec50d<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<0>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___dtor_ec50d<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_0_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_2606d(p1: __valueless_t) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___dtor_ec50d<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::__variant_detail_new___valueless_t_a5741(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_list_tuple_i8_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut list_tuple_i8,
    ) {
        __ctor::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___dtor_ec50d<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_2_list_tuple_i8_ref(
            this as *mut __ctor<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___dtor_ec50d<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_list_ff33_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut list_ff33) {
        __ctor::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___dtor_ec50d<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_list_ff33_ref(
            this as *mut __ctor<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___dtor_ec50d<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }
}

pub type __move_constructor___traits_i32_string_1 =
    __variant_detail___move_constructor_0d429<__variant_detail___traits_1b87b<i32, string>, __base_1_i32_string>;

#[cfg(feature = "unittests")]
pub type __move_constructor_b07c =
    __variant_detail___move_constructor_0d429<__variant_detail___traits_1b87b<tuple_7018, tuple_7018>, __base_1_9fc3>;

impl<T: Copy>
    __variant_detail___move_constructor_0d429<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___base_42433<
            1,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___dtor_ec50d<
                    __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                    __variant_detail___base_42433<
                        1,
                        Ok_<T>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_8f99d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl
    __variant_detail___move_constructor_0d429<
        __traits_Ok__string_Err__TemporalError,
        __base_1_Ok__string_Err__TemporalError,
    >
{
    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_Ok__string_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut Ok_<string>,
    ) {
        __ctor_813a::ctor_in_place_index_t_0_Ok__string_ref(this as *mut __ctor_813a, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_8ee3a(this: *mut Self) {
        __ctor_813a::__variant_detail_dtor_2564a(this as *mut __ctor_813a);
    }
}

impl<T: Copy>
    __variant_detail___move_constructor_0d429<
        __variant_detail___traits_1b87b<
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
        >,
        __variant_detail___base_42433<
            1,
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_b582d<
                0,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                1,
                2,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_0_T(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self {
            base: __ctor::<
                __variant_detail___traits_1b87b<
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                >,
                __variant_detail___dtor_ec50d<
                    __variant_detail___traits_1b87b<
                        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        Err_<temporal_rs_TemporalError>,
                    >,
                    __variant_detail___base_42433<
                        1,
                        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_b582d<
                            0,
                            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                            Err_<temporal_rs_TemporalError>,
                            1,
                            2,
                        >,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_3d35f(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___move_constructor_0d429<__traits_93c5, __base_1_35f7> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_1f27e(this: *mut Self) {
        __ctor_4f4a::__variant_detail_dtor_9e8a6(this as *mut __ctor_4f4a);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_b1dd, __base_1_a0c7> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_64008(this: *mut Self) {
        __ctor_4642::__variant_detail_dtor_441d2(this as *mut __ctor_4642);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_35c4, __base_1_6b92> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_90e6e(this: *mut Self) {
        __ctor_36f9::__variant_detail_dtor_34d02(this as *mut __ctor_36f9);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_a032, __base_1_ffd6> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_297df(this: *mut Self) {
        __ctor_1e52::__variant_detail_dtor_5936c(this as *mut __ctor_1e52);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_271a, __base_1_3fdb> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_04560(this: *mut Self) {
        __ctor_0600::__variant_detail_dtor_98c78(this as *mut __ctor_0600);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_5836, __base_1_09c9> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_8f96a(this: *mut Self) {
        __ctor_3766::__variant_detail_dtor_f3909(this as *mut __ctor_3766);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_75ce, __base_1_c10e> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_62856(this: *mut Self) {
        __ctor_1237::__variant_detail_dtor_b3496(this as *mut __ctor_1237);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_d2d6, __base_1_d2eb> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_53861(this: *mut Self) {
        __ctor_c68e::__variant_detail_dtor_6d07e(this as *mut __ctor_c68e);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_83c0, __base_1_bf79> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_75657(this: *mut Self) {
        __ctor_c7d5::__variant_detail_dtor_82ebf(this as *mut __ctor_c7d5);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_2af9, __base_1_bb6b> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_f631d(this: *mut Self) {
        __ctor_d792::__variant_detail_dtor_fefb8(this as *mut __ctor_d792);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_6db2, __base_1_022d> {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_Ok__unique_ptr_Provider_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<unique_ptr_Provider>,
    ) -> Self {
        Self {
            base: __ctor_b216::new_in_place_index_t_0_Ok__unique_ptr_Provider_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__monostate_ref(p1: in_place_index_t<1>, p2: Err_<monostate>) -> Self {
        Self { base: __ctor_b216::new_in_place_index_t_1_Err__monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_2fef0(this: *mut Self) {
        __ctor_b216::__variant_detail_dtor_c4caf(this as *mut __ctor_b216);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_96c0, __base_1_556e> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_e776e(this: *mut Self) {
        __ctor_e722::__variant_detail_dtor_220a3(this as *mut __ctor_e722);
    }
}

impl __variant_detail___move_constructor_0d429<__traits_72b8, __base_1_5b56> {
    #[inline]
    pub unsafe fn new_in_place_index_t_0_Ok__OwnedRelativeTo_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        Self {
            base: __ctor_3396::new_in_place_index_t_0_Ok__OwnedRelativeTo_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_3bc57(this: *mut Self) {
        __ctor_3396::__variant_detail_dtor_e9ce1(this as *mut __ctor_3396);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___copy_constructor_de01d<_Traits, T> {
    pub base: __variant_detail___move_constructor_6a859<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type __copy_constructor_2dd0 = __variant_detail___copy_constructor_de01d<
    __variant_detail___traits_1b87b<i8, ElementOfImplCorpusType>,
    __base_0_i8_ElementOfImplCorpusType,
>;

impl<T: Copy, U: Copy>
    __variant_detail___copy_constructor_de01d<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_7e1e7(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_fd841(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_fe821(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_1_T_2693f(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __variant_detail___copy_constructor_de01d<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___base_30e35<
            0,
            T,
            U,
            V,
            __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_ef6cf(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    V,
                    __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_23a01(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_da085(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    V,
                    __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_9f7f3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __copy_constructor_ebd4 = __variant_detail___copy_constructor_de01d<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, i32>,
    __base_0_ElementOfImplCorpusType_i32,
>;

impl<T: Copy, U: Copy>
    __variant_detail___copy_constructor_de01d<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_1aead(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_4f30d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_ab747(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_1_T_69123(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_9c119(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_ffd61(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __copy_constructor_0042 = __variant_detail___copy_constructor_de01d<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, u32>,
    __base_0_ElementOfImplCorpusType_u32,
>;

pub type __copy_constructor___traits_ExitCodeT_SignalT_0 =
    __variant_detail___copy_constructor_de01d<__variant_detail___traits_1b87b<i32, i32>, __base_0_ExitCodeT_SignalT>;

impl __variant_detail___copy_constructor_de01d<__traits_monostate_4db2, __base_0_monostate_f173> {
    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self { base: __variant_detail___move_constructor_6a859::<__traits_monostate_4db2, __base_0_monostate_f173>::new_monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_BinaryOperationHint_ref(
        p1: in_place_index_t<2>,
        p2: BinaryOperationHint,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_6a859::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_2_BinaryOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CompareOperationHint_ref(
        p1: in_place_index_t<1>,
        p2: CompareOperationHint,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_6a859::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_1_CompareOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl<T: Copy>
    __variant_detail___copy_constructor_de01d<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___base_42433<
            0,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_c272f<Ok_<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_c6485(p1: in_place_index_t<0>, p2: Ok_<T>) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_50573(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___copy_constructor_de01d<__traits_Ok__TimeZone_Err__TemporalError, __base_0_Ok__TimeZone_2da2> {
    #[inline]
    pub unsafe fn new_Ok__TimeZone_ref(p1: in_place_index_t<0>, p2: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __traits_Ok__TimeZone_Err__TemporalError,
                __base_0_Ok__TimeZone_2da2,
            >::new_Ok__TimeZone_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___copy_constructor_de01d<__traits_HistogramUpdate_84f8, __base_0_0e5e> {
    #[inline]
    pub unsafe fn new_HistogramUpdate_ref(
        p1: in_place_index_t<0>,
        p2: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_6a859::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_HistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_StatsCounterUpdate_ref(
        p1: in_place_index_t<2>,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_6a859::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_2_StatsCounterUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_TimedHistogramUpdate_ref(
        p1: in_place_index_t<1>,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_6a859::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_1_TimedHistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __copy_constructor_e795 = __variant_detail___copy_constructor_de01d<
    __variant_detail___traits_1b87b<*mut Zone, *mut AccountingAllocator>,
    __base_0_Zone_ptr_6c10,
>;

impl<T: Copy>
    __variant_detail___copy_constructor_de01d<
        __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
        __variant_detail___base_30e35<
            0,
            OptionMatch_Wildcard<T>,
            T,
            *mut T,
            __variant_detail___union_7b3af<
                0,
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_05469(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___base_30e35<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_7b3af<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_4617d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy>
    __variant_detail___copy_constructor_de01d<
        __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
        __variant_detail___base_0c6d9<
            0,
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_a2d7d(p1: in_place_index_t<2>, p2: *mut V<T>) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_7442f(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl
    __variant_detail___copy_constructor_de01d<
        __traits_Wildcard_OpIndex_OpIndex_ptr,
        __base_0_Wildcard_OpIndex_OpIndex_ptr,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_2_V_Word_ptr_ref(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __traits_Wildcard_OpIndex_OpIndex_ptr,
                __base_0_Wildcard_OpIndex_OpIndex_ptr,
            >::new_in_place_index_t_2_V_Word_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___copy_constructor_de01d<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52> {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t<3>, p2: u32) -> Self {
        Self {
            base: __variant_detail___move_constructor_6a859::<
                __traits_Wildcard_OpIndex_OpIndex_ptr_u32,
                __base_0_Wildcard_ec52,
            >::new_in_place_index_t_3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __copy_constructor___traits_GenericKind_u32_0 = __variant_detail___copy_constructor_de01d<
    __variant_detail___traits_1b87b<GenericKind, u32>,
    __base_0_GenericKind_u32,
>;

pub type __copy_constructor___traits_WasmValue_PrintSymbol_0 = __variant_detail___copy_constructor_de01d<
    __variant_detail___traits_1b87b<WasmValue, i32>,
    __base_0_WasmValue_PrintSymbol,
>;

#[cfg(feature = "unittests")]
pub type __copy_constructor___traits_NumType_RefType_0 = __variant_detail___copy_constructor_de01d<
    __variant_detail___traits_1b87b<NumType, RefType>,
    __base_0_NumType_RefType,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___copy_constructor_f4995<_Traits, T> {
    pub base: __variant_detail___move_constructor_0d429<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<T: Copy, U: Copy, V: Copy>
    __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_a55f7(p1: __valueless_t) -> Self {
        Self {
            base: __variant_detail___move_constructor_0d429::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
            >::__variant_detail_new___valueless_t_e3249(p1),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___base_0c6d9<
            1,
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_d70fb<
                0,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_c1de9<
                    1,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_8360d<
                        2,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_3_T(
        p1: in_place_index_t<3>,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            base: __variant_detail___move_constructor_0d429::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<0>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __variant_detail___move_constructor_0d429::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_0_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new___valueless_t_34ecd(p1: __valueless_t) -> Self {
        Self {
            base: __variant_detail___move_constructor_0d429::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >::__variant_detail_new___valueless_t_2606d(p1),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_list_tuple_i8_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut list_tuple_i8,
    ) {
        __variant_detail___move_constructor_0d429::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_2_list_tuple_i8_ref(
            this as *mut __variant_detail___move_constructor_0d429<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_list_ff33_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut list_ff33) {
        __variant_detail___move_constructor_0d429::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_1_list_ff33_ref(
            this as *mut __variant_detail___move_constructor_0d429<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }
}

pub type __copy_constructor___traits_i32_string_1 =
    __variant_detail___copy_constructor_f4995<__variant_detail___traits_1b87b<i32, string>, __base_1_i32_string>;

#[cfg(feature = "unittests")]
pub type __copy_constructor_822d =
    __variant_detail___copy_constructor_f4995<__variant_detail___traits_1b87b<tuple_7018, tuple_7018>, __base_1_9fc3>;

impl
    __variant_detail___copy_constructor_f4995<
        __traits_Ok__string_Err__TemporalError,
        __base_1_Ok__string_Err__TemporalError,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___move_constructor_0d429::<
                __traits_Ok__string_Err__TemporalError,
                __base_1_Ok__string_Err__TemporalError,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_Ok__string_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut Ok_<string>,
    ) {
        __variant_detail___move_constructor_0d429::<
            __traits_Ok__string_Err__TemporalError,
            __base_1_Ok__string_Err__TemporalError,
        >::ctor_in_place_index_t_0_Ok__string_ref(
            this as *mut __variant_detail___move_constructor_0d429<
                __traits_Ok__string_Err__TemporalError,
                __base_1_Ok__string_Err__TemporalError,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_3c67a(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<
            __traits_Ok__string_Err__TemporalError,
            __base_1_Ok__string_Err__TemporalError,
        >::__variant_detail_dtor_8ee3a(
            this as *mut __variant_detail___move_constructor_0d429<
                __traits_Ok__string_Err__TemporalError,
                __base_1_Ok__string_Err__TemporalError,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___copy_constructor_4aab7<T, U, V> {
    pub base: __variant_detail___move_constructor_0d429<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<U>>,
        __variant_detail___base_42433<1, Ok_<T>, Err_<U>, V>,
    >,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type __copy_constructor_14cc =
    __variant_detail___copy_constructor_4aab7<unique_ptr_Duration, temporal_rs_TemporalError, __union_1_0_6e19>;

impl<T: Copy>
    __variant_detail___copy_constructor_4aab7<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<
            0,
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
            1,
            2,
        >,
    >
{
    #[inline]
    pub unsafe fn new(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self {
            base: __variant_detail___move_constructor_0d429::<
                __variant_detail___traits_1b87b<
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                >,
                __variant_detail___base_42433<
                    1,
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_b582d<
                        0,
                        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        Err_<temporal_rs_TemporalError>,
                        1,
                        2,
                    >,
                >,
            >::new_in_place_index_t_0_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __variant_detail___copy_constructor_4aab7<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___move_constructor_0d429::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    1,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                >,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __copy_constructor_14cc {
    #[inline]
    pub unsafe fn __variant_detail_dtor_b9b11(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_93c5, __base_1_35f7>::__variant_detail_dtor_1f27e(
            this as *mut __variant_detail___move_constructor_0d429<__traits_93c5, __base_1_35f7>,
        );
    }
}

pub type __copy_constructor_d304 =
    __variant_detail___copy_constructor_4aab7<unique_ptr_Instant, temporal_rs_TemporalError, __union_1_0_9039>;

impl __copy_constructor_d304 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_cf3c9(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_b1dd, __base_1_a0c7>::__variant_detail_dtor_64008(
            this as *mut __variant_detail___move_constructor_0d429<__traits_b1dd, __base_1_a0c7>,
        );
    }
}

pub type __copy_constructor_769e =
    __variant_detail___copy_constructor_4aab7<unique_ptr_ParsedDate, temporal_rs_TemporalError, __union_1_0_8c1f>;

impl __copy_constructor_769e {
    #[inline]
    pub unsafe fn __variant_detail_dtor_76825(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_35c4, __base_1_6b92>::__variant_detail_dtor_90e6e(
            this as *mut __variant_detail___move_constructor_0d429<__traits_35c4, __base_1_6b92>,
        );
    }
}

pub type __copy_constructor_bab8 =
    __variant_detail___copy_constructor_4aab7<unique_ptr_ParsedDateTime, temporal_rs_TemporalError, __union_1_0_abd6>;

impl __copy_constructor_bab8 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_8fb5e(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_a032, __base_1_ffd6>::__variant_detail_dtor_297df(
            this as *mut __variant_detail___move_constructor_0d429<__traits_a032, __base_1_ffd6>,
        );
    }
}

pub type __copy_constructor_f2b8 = __variant_detail___copy_constructor_4aab7<
    unique_ptr_ParsedZonedDateTime,
    temporal_rs_TemporalError,
    __union_1_0_fa01,
>;

impl __copy_constructor_f2b8 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_35eac(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_271a, __base_1_3fdb>::__variant_detail_dtor_04560(
            this as *mut __variant_detail___move_constructor_0d429<__traits_271a, __base_1_3fdb>,
        );
    }
}

pub type __copy_constructor_9a33 =
    __variant_detail___copy_constructor_4aab7<unique_ptr_PlainDate, temporal_rs_TemporalError, __union_1_0_0bd9>;

impl __copy_constructor_9a33 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_38bb8(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_5836, __base_1_09c9>::__variant_detail_dtor_8f96a(
            this as *mut __variant_detail___move_constructor_0d429<__traits_5836, __base_1_09c9>,
        );
    }
}

pub type __copy_constructor_ebad =
    __variant_detail___copy_constructor_4aab7<unique_ptr_PlainDateTime, temporal_rs_TemporalError, __union_1_0_c846>;

impl __copy_constructor_ebad {
    #[inline]
    pub unsafe fn __variant_detail_dtor_76efc(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_75ce, __base_1_c10e>::__variant_detail_dtor_62856(
            this as *mut __variant_detail___move_constructor_0d429<__traits_75ce, __base_1_c10e>,
        );
    }
}

pub type __copy_constructor_64d0 =
    __variant_detail___copy_constructor_4aab7<unique_ptr_PlainMonthDay, temporal_rs_TemporalError, __union_1_0_71a5>;

impl __copy_constructor_64d0 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_fbbdf(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_d2d6, __base_1_d2eb>::__variant_detail_dtor_53861(
            this as *mut __variant_detail___move_constructor_0d429<__traits_d2d6, __base_1_d2eb>,
        );
    }
}

pub type __copy_constructor_314f =
    __variant_detail___copy_constructor_4aab7<unique_ptr_PlainTime, temporal_rs_TemporalError, __union_1_0_f38e>;

impl __copy_constructor_314f {
    #[inline]
    pub unsafe fn __variant_detail_dtor_6a35b(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_83c0, __base_1_bf79>::__variant_detail_dtor_75657(
            this as *mut __variant_detail___move_constructor_0d429<__traits_83c0, __base_1_bf79>,
        );
    }
}

pub type __copy_constructor_eb8a =
    __variant_detail___copy_constructor_4aab7<unique_ptr_PlainYearMonth, temporal_rs_TemporalError, __union_1_0_4829>;

impl __copy_constructor_eb8a {
    #[inline]
    pub unsafe fn __variant_detail_dtor_db46c(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_2af9, __base_1_bb6b>::__variant_detail_dtor_f631d(
            this as *mut __variant_detail___move_constructor_0d429<__traits_2af9, __base_1_bb6b>,
        );
    }
}

pub type __copy_constructor_8ab7 =
    __variant_detail___copy_constructor_4aab7<unique_ptr_Provider, monostate, __union_1_0_0054>;

impl __copy_constructor_8ab7 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider_ref(p1: in_place_index_t<0>, p2: *mut Ok_<unique_ptr_Provider>) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_6db2, __base_1_022d>::new_in_place_index_t_0_Ok__unique_ptr_Provider_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__monostate_ref(p1: in_place_index_t<1>, p2: Err_<monostate>) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_6db2, __base_1_022d>::new_in_place_index_t_1_Err__monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_5b517(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_6db2, __base_1_022d>::__variant_detail_dtor_2fef0(
            this as *mut __variant_detail___move_constructor_0d429<__traits_6db2, __base_1_022d>,
        );
    }
}

pub type __copy_constructor_b12f =
    __variant_detail___copy_constructor_4aab7<unique_ptr_ZonedDateTime, temporal_rs_TemporalError, __union_1_0_f45c>;

impl __copy_constructor_b12f {
    #[inline]
    pub unsafe fn __variant_detail_dtor_b5e2b(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_96c0, __base_1_556e>::__variant_detail_dtor_e776e(
            this as *mut __variant_detail___move_constructor_0d429<__traits_96c0, __base_1_556e>,
        );
    }
}

pub type __copy_constructor_2b9b =
    __variant_detail___copy_constructor_4aab7<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError, __union_1_0_ca76>;

impl __copy_constructor_2b9b {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        Self { base: __variant_detail___move_constructor_0d429::<__traits_72b8, __base_1_5b56>::new_in_place_index_t_0_Ok__OwnedRelativeTo_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_c6443(this: *mut Self) {
        __variant_detail___move_constructor_0d429::<__traits_72b8, __base_1_5b56>::__variant_detail_dtor_3bc57(
            this as *mut __variant_detail___move_constructor_0d429<__traits_72b8, __base_1_5b56>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment<_Traits, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type __assignment_7f76 =
    __assignment<__variant_detail___traits_1b87b<i8, ElementOfImplCorpusType>, __copy_constructor_2dd0>;

impl<T: Copy, U: Copy>
    __assignment<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_1b87b<T, U>,
            __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_bd667(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_7e1e7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_3a1bf(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_1_T_fe821(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __assignment_4429 = __assignment<
    __traits_CopyableAny_2370,
    __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
>;

#[cfg(feature = "unittests")]
pub type __assignment_0557 = __assignment<
    __traits_CopyableAny_afc7,
    __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
>;

#[cfg(feature = "unittests")]
pub type __assignment_7871 =
    __assignment<__traits_296e, __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>>;

impl<T: Copy, U: Copy, V: Copy>
    __assignment<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___base_30e35<
                0,
                T,
                U,
                V,
                __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_8e707(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    V,
                    __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_ef6cf(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_bd399(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<
                    0,
                    T,
                    U,
                    V,
                    __variant_detail___union_7b3af<0, T, U, V, __variant_detail___union_ee079<1, U, V, 2, 3>>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_da085(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __assignment_4de0 =
    __assignment<__variant_detail___traits_1b87b<ElementOfImplCorpusType, i32>, __copy_constructor_ebd4>;

impl<T: Copy, U: Copy>
    __assignment<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_1b87b<T, U>,
            __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_47ffb(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_1aead(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_296c3(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_1_T_ab747(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_af955(p1: in_place_index_t<0>, p2: *mut T) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_9c119(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail___emplace_T_926_cff4f(this: *mut Self, __args: *mut T) -> *mut T {
        __variant_detail___dtor_c42bd::<
            __variant_detail___traits_1b87b<T, U>,
            __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
        >::__variant_detail___destroy_455b3(&raw mut (*this).base.base.base.base);
        __Cr___construct_at_T_in_place_index_t_0_ref_T_43_cb09f::<T, U>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_0,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__access___get_alt_T_488_226b9::<T, U>(this)).__value
    }
}

#[cfg(feature = "unittests")]
pub type __assignment_fcfa =
    __assignment<__traits_4550, __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __assignment<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_3_T(
        p1: in_place_index_t<3>,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            base: __variant_detail___copy_constructor_f4995::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_ElementOfImplCorpusType_ref(p1: in_place_index_t<0>, p2: ElementOfImplCorpusType) -> Self {
        Self {
            base: __variant_detail___copy_constructor_f4995::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_0_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_list_tuple_i8_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut list_tuple_i8,
    ) {
        __variant_detail___copy_constructor_f4995::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_2_list_tuple_i8_ref(
            this as *mut __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_list_ff33_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut list_ff33) {
        __variant_detail___copy_constructor_f4995::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_1_list_ff33_ref(
            this as *mut __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __assignment_9978 =
    __assignment<__traits_7b04, __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>>;

pub type __assignment_bfbe =
    __assignment<__variant_detail___traits_1b87b<ElementOfImplCorpusType, u32>, __copy_constructor_0042>;

pub type __assignment___traits_ExitCodeT_SignalT =
    __assignment<__variant_detail___traits_1b87b<i32, i32>, __copy_constructor___traits_ExitCodeT_SignalT_0>;

pub type __assignment_0413 = __assignment<
    __traits_i32_pair_Register_ValueKind,
    __variant_detail___copy_constructor_de01d<
        __traits_i32_pair_Register_ValueKind,
        __base_0_i32_pair_Register_ValueKind,
    >,
>;

pub type __assignment___traits_i32_string =
    __assignment<__variant_detail___traits_1b87b<i32, string>, __copy_constructor___traits_i32_string_1>;

#[cfg(feature = "unittests")]
pub type __assignment_a117 = __assignment<
    __traits_monostate_25bd,
    __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>,
>;

#[cfg(feature = "unittests")]
pub type __assignment_09bf = __assignment<
    __traits_monostate_usize_26d2,
    __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
>;

pub type __assignment_ff10 = __assignment<
    __traits_monostate_4db2,
    __variant_detail___copy_constructor_de01d<__traits_monostate_4db2, __base_0_monostate_f173>,
>;

impl __assignment_ff10 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_monostate_ref_79815(
        p1: in_place_index_t<0>,
        p2: monostate,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_de01d::<__traits_monostate_4db2, __base_0_monostate_f173>::new_monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_BinaryOperationHint_ref(
        p1: in_place_index_t<2>,
        p2: BinaryOperationHint,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_de01d::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_2_BinaryOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CompareOperationHint_ref(
        p1: in_place_index_t<1>,
        p2: CompareOperationHint,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_de01d::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_1_CompareOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type __assignment_8063 =
    __assignment<__traits_668c, __variant_detail___copy_constructor_de01d<__traits_668c, __base_0_f023>>;

#[cfg(feature = "unittests")]
pub type __assignment_4ba6 =
    __assignment<__traits_e027, __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>>;

#[cfg(feature = "unittests")]
pub type __assignment_60f8 =
    __assignment<__variant_detail___traits_1b87b<tuple_7018, tuple_7018>, __copy_constructor_822d>;

#[cfg(feature = "unittests")]
pub type __assignment_93cb =
    __assignment<__traits_4b88, __variant_detail___copy_constructor_de01d<__traits_4b88, __base_0_668b>>;

pub type __assignment_309b = __assignment<
    __traits_Ok__bool_Err__TemporalError,
    __variant_detail___copy_constructor_de01d<
        __traits_Ok__bool_Err__TemporalError,
        __base_0_Ok__bool_Err__TemporalError,
    >,
>;

pub type __assignment_a099 = __assignment<
    __traits_Ok__f64_Err__TemporalError,
    __variant_detail___copy_constructor_de01d<__traits_Ok__f64_Err__TemporalError, __base_0_Ok__f64_Err__TemporalError>,
>;

impl<T: Copy>
    __assignment<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
            __variant_detail___base_42433<
                0,
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_c272f<Ok_<T>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_8cdc9(p1: in_place_index_t<0>, p2: Ok_<T>) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_c6485(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_c73af(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __assignment_2538 = __assignment<
    __traits_Ok__isize_Err__TemporalError,
    __variant_detail___copy_constructor_de01d<
        __traits_Ok__isize_Err__TemporalError,
        __base_0_Ok__isize_Err__TemporalError,
    >,
>;

pub type __assignment_b013 = __assignment<
    __traits_Ok__i8_Err__TemporalError,
    __variant_detail___copy_constructor_de01d<__traits_Ok__i8_Err__TemporalError, __base_0_Ok__i8_Err__TemporalError>,
>;

pub type __assignment_2475 = __assignment<
    __traits_Ok__string_Err__TemporalError,
    __variant_detail___copy_constructor_f4995<
        __traits_Ok__string_Err__TemporalError,
        __base_1_Ok__string_Err__TemporalError,
    >,
>;

impl __assignment_2475 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_41c05(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___copy_constructor_f4995::<
                __traits_Ok__string_Err__TemporalError,
                __base_1_Ok__string_Err__TemporalError,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_Ok__string_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut Ok_<string>,
    ) {
        __variant_detail___copy_constructor_f4995::<
            __traits_Ok__string_Err__TemporalError,
            __base_1_Ok__string_Err__TemporalError,
        >::ctor_in_place_index_t_0_Ok__string_ref(
            this as *mut __variant_detail___copy_constructor_f4995<
                __traits_Ok__string_Err__TemporalError,
                __base_1_Ok__string_Err__TemporalError,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_25195(this: *mut Self) {
        __variant_detail___copy_constructor_f4995::<
            __traits_Ok__string_Err__TemporalError,
            __base_1_Ok__string_Err__TemporalError,
        >::__variant_detail_dtor_3c67a(
            this as *mut __variant_detail___copy_constructor_f4995<
                __traits_Ok__string_Err__TemporalError,
                __base_1_Ok__string_Err__TemporalError,
            >,
        );
    }
}

impl<T: Copy>
    __assignment<
        __variant_detail___traits_1b87b<
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
        >,
        __variant_detail___copy_constructor_4aab7<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<
                0,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                1,
                2,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_97c09(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self {
            base: __variant_detail___copy_constructor_4aab7::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<
                    0,
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                    1,
                    2,
                >,
            >::new(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __assignment<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___copy_constructor_4aab7<
            T,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_3c8df(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___copy_constructor_4aab7::<
                T,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __assignment<__traits_93c5, __copy_constructor_14cc> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_50167(this: *mut Self) {
        __copy_constructor_14cc::__variant_detail_dtor_b9b11(this as *mut __copy_constructor_14cc);
    }
}

impl __assignment<__traits_b1dd, __copy_constructor_d304> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_dcb69(this: *mut Self) {
        __copy_constructor_d304::__variant_detail_dtor_cf3c9(this as *mut __copy_constructor_d304);
    }
}

impl __assignment<__traits_35c4, __copy_constructor_769e> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_40fcf(this: *mut Self) {
        __copy_constructor_769e::__variant_detail_dtor_76825(this as *mut __copy_constructor_769e);
    }
}

impl __assignment<__traits_a032, __copy_constructor_bab8> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_3a73b(this: *mut Self) {
        __copy_constructor_bab8::__variant_detail_dtor_8fb5e(this as *mut __copy_constructor_bab8);
    }
}

impl __assignment<__traits_271a, __copy_constructor_f2b8> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_b9f69(this: *mut Self) {
        __copy_constructor_f2b8::__variant_detail_dtor_35eac(this as *mut __copy_constructor_f2b8);
    }
}

impl __assignment<__traits_5836, __copy_constructor_9a33> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_72ebf(this: *mut Self) {
        __copy_constructor_9a33::__variant_detail_dtor_38bb8(this as *mut __copy_constructor_9a33);
    }
}

impl __assignment<__traits_75ce, __copy_constructor_ebad> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_c78db(this: *mut Self) {
        __copy_constructor_ebad::__variant_detail_dtor_76efc(this as *mut __copy_constructor_ebad);
    }
}

impl __assignment<__traits_d2d6, __copy_constructor_64d0> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_7fa6b(this: *mut Self) {
        __copy_constructor_64d0::__variant_detail_dtor_fbbdf(this as *mut __copy_constructor_64d0);
    }
}

impl __assignment<__traits_83c0, __copy_constructor_314f> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_c7a68(this: *mut Self) {
        __copy_constructor_314f::__variant_detail_dtor_6a35b(this as *mut __copy_constructor_314f);
    }
}

impl __assignment<__traits_2af9, __copy_constructor_eb8a> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_7653f(this: *mut Self) {
        __copy_constructor_eb8a::__variant_detail_dtor_db46c(this as *mut __copy_constructor_eb8a);
    }
}

impl __assignment<__traits_6db2, __copy_constructor_8ab7> {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider_ref(p1: in_place_index_t<0>, p2: *mut Ok_<unique_ptr_Provider>) -> Self {
        Self { base: __copy_constructor_8ab7::new_Ok__unique_ptr_Provider_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__monostate_ref(p1: in_place_index_t<1>, p2: Err_<monostate>) -> Self {
        Self {
            base: __copy_constructor_8ab7::new_in_place_index_t_1_Err__monostate_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_13266(this: *mut Self) {
        __copy_constructor_8ab7::__variant_detail_dtor_5b517(this as *mut __copy_constructor_8ab7);
    }
}

impl __assignment<__traits_96c0, __copy_constructor_b12f> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_e6abf(this: *mut Self) {
        __copy_constructor_b12f::__variant_detail_dtor_b5e2b(this as *mut __copy_constructor_b12f);
    }
}

impl __assignment<__traits_72b8, __copy_constructor_2b9b> {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        Self { base: __copy_constructor_2b9b::new_Ok__OwnedRelativeTo_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_3b047(this: *mut Self) {
        __copy_constructor_2b9b::__variant_detail_dtor_c6443(this as *mut __copy_constructor_2b9b);
    }
}

pub type __assignment_bb96 = __assignment<
    __traits_Ok__TimeZone_Err__TemporalError,
    __variant_detail___copy_constructor_de01d<__traits_Ok__TimeZone_Err__TemporalError, __base_0_Ok__TimeZone_2da2>,
>;

impl __assignment_bb96 {
    #[inline]
    pub unsafe fn new_Ok__TimeZone_ref(p1: in_place_index_t<0>, p2: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __traits_Ok__TimeZone_Err__TemporalError,
                __base_0_Ok__TimeZone_2da2,
            >::new_Ok__TimeZone_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __assignment_3afe =
    __assignment<__traits_2144, __variant_detail___copy_constructor_de01d<__traits_2144, __base_0_f6e5>>;

pub type __assignment_9dfd = __assignment<
    __traits_HistogramUpdate_84f8,
    __variant_detail___copy_constructor_de01d<__traits_HistogramUpdate_84f8, __base_0_0e5e>,
>;

impl __assignment_9dfd {
    #[inline]
    pub unsafe fn new_HistogramUpdate_ref(
        p1: in_place_index_t<0>,
        p2: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_de01d::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_HistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_StatsCounterUpdate_ref(
        p1: in_place_index_t<2>,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_de01d::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_2_StatsCounterUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_TimedHistogramUpdate_ref(
        p1: in_place_index_t<1>,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __variant_detail___copy_constructor_de01d::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_1_TimedHistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __assignment_6f48 = __assignment<
    __traits_PageIterator_LargePageIterator,
    __variant_detail___copy_constructor_de01d<
        __traits_PageIterator_LargePageIterator,
        __base_0_PageIterator_LargePageIterator,
    >,
>;

pub type __assignment_3edc =
    __assignment<__variant_detail___traits_1b87b<*mut Zone, *mut AccountingAllocator>, __copy_constructor_e795>;

pub type __assignment_2e2c = __assignment<
    __traits_Wildcard_8b43,
    __variant_detail___copy_constructor_de01d<__traits_Wildcard_8b43, __base_0_Wildcard_c059>,
>;

pub type __assignment_6a21 = __assignment<
    __traits_Wildcard_47cc,
    __variant_detail___copy_constructor_de01d<__traits_Wildcard_47cc, __base_0_Wildcard_bde9>,
>;

impl<T: Copy>
    __assignment<
        __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
            __variant_detail___base_30e35<
                0,
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___union_7b3af<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_69ec1(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___base_30e35<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_7b3af<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_05469(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __assignment_31db = __assignment<
    __traits_Wildcard_4a44,
    __variant_detail___copy_constructor_de01d<__traits_Wildcard_4a44, __base_0_Wildcard_2a3e>,
>;

pub type __assignment_23a8 = __assignment<
    __traits_Wildcard_OpIndex_OpIndex_ptr_f32,
    __variant_detail___copy_constructor_de01d<__traits_Wildcard_OpIndex_OpIndex_ptr_f32, __base_0_Wildcard_aae4>,
>;

impl<T: Copy, U: Copy>
    __assignment<
        __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                U,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_61577(p1: in_place_index_t<2>, p2: *mut V<T>) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_a2d7d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __assignment_4bea = __assignment<
    __traits_Wildcard_OpIndex_OpIndex_ptr,
    __variant_detail___copy_constructor_de01d<
        __traits_Wildcard_OpIndex_OpIndex_ptr,
        __base_0_Wildcard_OpIndex_OpIndex_ptr,
    >,
>;

impl __assignment_4bea {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_V_Word_ptr_ref(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __traits_Wildcard_OpIndex_OpIndex_ptr,
                __base_0_Wildcard_OpIndex_OpIndex_ptr,
            >::new_in_place_index_t_2_V_Word_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __assignment_733d = __assignment<
    __traits_Wildcard_OpIndex_OpIndex_ptr_u32,
    __variant_detail___copy_constructor_de01d<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52>,
>;

impl __assignment_733d {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_u32_ref(p1: in_place_index_t<3>, p2: u32) -> Self {
        Self {
            base: __variant_detail___copy_constructor_de01d::<
                __traits_Wildcard_OpIndex_OpIndex_ptr_u32,
                __base_0_Wildcard_ec52,
            >::new_in_place_index_t_3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __assignment_2aee = __assignment<
    __traits_Wildcard_OpIndex_391a,
    __variant_detail___copy_constructor_de01d<__traits_Wildcard_OpIndex_391a, __base_0_Wildcard_3f23>,
>;

pub type __assignment___traits_GenericKind_u32 =
    __assignment<__variant_detail___traits_1b87b<GenericKind, u32>, __copy_constructor___traits_GenericKind_u32_0>;

pub type __assignment___traits_WasmValue_PrintSymbol =
    __assignment<__variant_detail___traits_1b87b<WasmValue, i32>, __copy_constructor___traits_WasmValue_PrintSymbol_0>;

#[cfg(feature = "unittests")]
pub type __assignment_5254 = __assignment<
    __traits_FunctionType_17e1,
    __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
>;

#[cfg(feature = "unittests")]
pub type __assignment___traits_NumType_RefType =
    __assignment<__variant_detail___traits_1b87b<NumType, RefType>, __copy_constructor___traits_NumType_RefType_0>;

impl<T: Copy, _Args0: Copy>
    __assignment<
        __variant_detail___traits_1b87b<T, _Args0>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_1b87b<T, _Args0>,
            __variant_detail___base_42433<0, T, _Args0, __variant_detail___union_39f7b<0, T, _Args0, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail___emplace_T_926_84a31(this: *mut Self, __args: *mut _Args0) -> *mut _Args0 {
        __variant_detail___dtor_c42bd::<
            __variant_detail___traits_1b87b<T, _Args0>,
            __variant_detail___base_42433<0, T, _Args0, __variant_detail___union_39f7b<0, T, _Args0, 1, 2>>,
        >::__variant_detail___destroy_455b3(&raw mut (*this).base.base.base.base);
        __Cr___construct_at_T_in_place_index_t_1_ref_T_43_d0a7d::<T, _Args0>(
            &raw mut (*this).base.base.base.base.base.__data,
            in_place_index_1,
            *__args,
        );
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__access___get_alt_T_488_a89f5::<T, _Args0>(this)).__value
    }
}

impl<_Tp: Copy, T: Copy>
    __assignment<
        __variant_detail___traits_1b87b<_Tp, T>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_1b87b<_Tp, T>,
            __variant_detail___base_42433<0, _Tp, T, __variant_detail___union_39f7b<0, _Tp, T, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __assign_alt(this: *mut Self, __a: *mut __alt<0, _Tp>, __arg: *mut _Tp) {
        if (*this).base.base.base.base.base.__variant_detail_index_const_0da27() == 0 {
            (*__a).__value = *__arg;
        } else {
            Self::__variant_detail___emplace_T_926_cff4f(this, __arg);
        }
    }
}

impl __assignment_6f48 {
    #[inline]
    pub unsafe fn __assign_alt_1_597c(
        this: *mut Self,
        __a: *mut __alt_1_LargePageIterator,
        __arg: *mut PageIteratorImpl<LargePage, *mut LargePage>,
    ) {
        if (*this).base.base.base.base.base.__variant_detail_index_const_0da27() == 1 {
            (*__a).__value = *__arg;
        } else {
            Self::__variant_detail___emplace_T_926_84a31(this, __arg);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment___generic_assign_Lambda<_That, T, U, V, W> {
    pub this_: *mut __assignment<
        __variant_detail___traits_205bf<T, U, V>,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___base_30e35<1, T, U, V, W>,
        >,
    >,
    pub _of: std::marker::PhantomData<(_That, T, U, V)>,
}

#[cfg(feature = "unittests")]
pub type __assignment_5254___generic_assign_dbd6_Lambda = __assignment___generic_assign_Lambda<
    __move_assignment_59b4,
    FunctionType,
    StructType,
    ArrayType,
    __union_1_0_FunctionType_3b3d,
>;

#[cfg(feature = "unittests")]
pub type __assignment_a117___generic_assign_d70a_Lambda = __assignment___generic_assign_Lambda<
    __move_assignment_134b,
    monostate,
    __Cr_vector_Edge_d92ad,
    vector_ASTNode,
    __union_1_0_monostate_959e,
>;

#[cfg(feature = "unittests")]
pub type __assignment_a117___generic_assign_5ec1_Lambda = __assignment___generic_assign_Lambda<
    *const __copy_assignment_aea7,
    monostate,
    __Cr_vector_Edge_d92ad,
    vector_ASTNode,
    __union_1_0_monostate_959e,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___move_assignment_d777b<_Traits, T> {
    pub base: __assignment<_Traits, __variant_detail___copy_constructor_de01d<_Traits, T>>,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type __move_assignment_81cc = __variant_detail___move_assignment_d777b<
    __variant_detail___traits_1b87b<i8, ElementOfImplCorpusType>,
    __base_0_i8_ElementOfImplCorpusType,
>;

impl<T: Copy, U: Copy>
    __variant_detail___move_assignment_d777b<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_58503(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_bd667(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_93911(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_3a1bf(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __move_assignment_4ada = __variant_detail___move_assignment_d777b<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, i32>,
    __base_0_ElementOfImplCorpusType_i32,
>;

impl<T: Copy, U: Copy>
    __variant_detail___move_assignment_d777b<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_e1857(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_47ffb(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_bf713(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_296c3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __move_assignment_65e9 = __variant_detail___move_assignment_d777b<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, u32>,
    __base_0_ElementOfImplCorpusType_u32,
>;

pub type __move_assignment___traits_ExitCodeT_SignalT_0 =
    __variant_detail___move_assignment_d777b<__variant_detail___traits_1b87b<i32, i32>, __base_0_ExitCodeT_SignalT>;

impl __variant_detail___move_assignment_d777b<__traits_monostate_4db2, __base_0_monostate_f173> {
    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self {
            base: __assignment_ff10::__variant_detail_new_in_place_index_t_0_monostate_ref_79815(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_BinaryOperationHint_ref(
        p1: in_place_index_t<2>,
        p2: BinaryOperationHint,
    ) -> Self {
        Self {
            base: __assignment_ff10::new_in_place_index_t_2_BinaryOperationHint_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CompareOperationHint_ref(
        p1: in_place_index_t<1>,
        p2: CompareOperationHint,
    ) -> Self {
        Self {
            base: __assignment_ff10::new_in_place_index_t_1_CompareOperationHint_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __variant_detail___move_assignment_d777b<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___base_42433<
            0,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_c272f<Ok_<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_f5f2f(p1: in_place_index_t<0>, p2: Ok_<T>) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                    __variant_detail___base_42433<
                        0,
                        Ok_<T>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_c272f<Ok_<T>>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_8cdc9(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                    __variant_detail___base_42433<
                        0,
                        Ok_<T>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_c272f<Ok_<T>>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_c73af(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___move_assignment_d777b<__traits_Ok__TimeZone_Err__TemporalError, __base_0_Ok__TimeZone_2da2> {
    #[inline]
    pub unsafe fn new_Ok__TimeZone_ref(p1: in_place_index_t<0>, p2: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self { base: __assignment_bb96::new_Ok__TimeZone_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __variant_detail___move_assignment_d777b<__traits_HistogramUpdate_84f8, __base_0_0e5e> {
    #[inline]
    pub unsafe fn new_HistogramUpdate_ref(
        p1: in_place_index_t<0>,
        p2: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self { base: __assignment_9dfd::new_HistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_StatsCounterUpdate_ref(
        p1: in_place_index_t<2>,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self {
            base: __assignment_9dfd::new_in_place_index_t_2_StatsCounterUpdate_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_TimedHistogramUpdate_ref(
        p1: in_place_index_t<1>,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self {
            base: __assignment_9dfd::new_in_place_index_t_1_TimedHistogramUpdate_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __move_assignment_17be = __variant_detail___move_assignment_d777b<
    __variant_detail___traits_1b87b<*mut Zone, *mut AccountingAllocator>,
    __base_0_Zone_ptr_6c10,
>;

impl<T: Copy>
    __variant_detail___move_assignment_d777b<
        __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
        __variant_detail___base_30e35<
            0,
            OptionMatch_Wildcard<T>,
            T,
            *mut T,
            __variant_detail___union_7b3af<
                0,
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_Wildcard_ref(p1: in_place_index_t<0>, p2: OptionMatch_Wildcard<T>) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<T>,
                            T,
                            *mut T,
                            __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_8e707(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_4fd4d(p1: in_place_index_t<1>, p2: T) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<T>,
                            T,
                            *mut T,
                            __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_bd399(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_62ab7(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<T>,
                            T,
                            *mut T,
                            __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_69ec1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy>
    __variant_detail___move_assignment_d777b<
        __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
        __variant_detail___base_0c6d9<
            0,
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_ebe91(p1: in_place_index_t<2>, p2: *mut V<T>) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                    __variant_detail___base_0c6d9<
                        0,
                        ValueMatch_Wildcard<T>,
                        OpIndex,
                        *mut OpIndex,
                        U,
                        __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_61577(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl
    __variant_detail___move_assignment_d777b<
        __traits_Wildcard_OpIndex_OpIndex_ptr,
        __base_0_Wildcard_OpIndex_OpIndex_ptr,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_2_V_Word_ptr_ref(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self { base: __assignment_4bea::new_in_place_index_t_2_V_Word_ptr_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __variant_detail___move_assignment_d777b<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52> {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t<3>, p2: u32) -> Self {
        Self { base: __assignment_733d::new_in_place_index_t_3_u32_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __move_assignment___traits_GenericKind_u32_0 = __variant_detail___move_assignment_d777b<
    __variant_detail___traits_1b87b<GenericKind, u32>,
    __base_0_GenericKind_u32,
>;

pub type __move_assignment___traits_WasmValue_PrintSymbol_0 = __variant_detail___move_assignment_d777b<
    __variant_detail___traits_1b87b<WasmValue, i32>,
    __base_0_WasmValue_PrintSymbol,
>;

impl __move_assignment___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_0b5c1(
        p1: in_place_index_t<0>,
        p2: *mut WasmValue,
    ) -> Self {
        Self {
            base: __assignment___traits_WasmValue_PrintSymbol::__variant_detail_new_in_place_index_t_0_T_af955(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __move_assignment___traits_NumType_RefType_0 = __variant_detail___move_assignment_d777b<
    __variant_detail___traits_1b87b<NumType, RefType>,
    __base_0_NumType_RefType,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___move_assignment_4914f<_Traits, T> {
    pub base: __assignment<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[cfg(feature = "unittests")]
pub type __move_assignment_f1d8 = __variant_detail___move_assignment_4914f<
    __traits_CopyableAny_2370,
    __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
>;

#[cfg(feature = "unittests")]
pub type __move_assignment_1325 = __variant_detail___move_assignment_4914f<
    __traits_CopyableAny_afc7,
    __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
>;

#[cfg(feature = "unittests")]
pub type __move_assignment_6aa1 = __variant_detail___move_assignment_4914f<
    __traits_296e,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
>;

#[cfg(feature = "unittests")]
pub type __move_assignment_7272 = __variant_detail___move_assignment_4914f<
    __traits_4550,
    __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __variant_detail___move_assignment_4914f<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_3_T(
        p1: in_place_index_t<3>,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_ElementOfImplCorpusType_ref_81e43(
        p1: in_place_index_t<0>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::new_ElementOfImplCorpusType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_list_tuple_i8_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut list_tuple_i8,
    ) {
        __assignment::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_2_list_tuple_i8_ref(
            this as *mut __assignment<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_list_ff33_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut list_ff33) {
        __assignment::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_1_list_ff33_ref(
            this as *mut __assignment<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __move_assignment_601e = __variant_detail___move_assignment_4914f<
    __traits_7b04,
    __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>,
>;

pub type __move_assignment_8ef6 = __variant_detail___move_assignment_4914f<
    __traits_i32_pair_Register_ValueKind,
    __variant_detail___copy_constructor_de01d<
        __traits_i32_pair_Register_ValueKind,
        __base_0_i32_pair_Register_ValueKind,
    >,
>;

impl __move_assignment_8ef6 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_i32_ref_04154(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self {
            base: __assignment_0413::__variant_detail_new_in_place_index_t_0_T_47ffb(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy>
    __variant_detail___move_assignment_4914f<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_1b87b<T, U>,
            __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1_T(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_296c3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __move_assignment___traits_i32_string_1 = __variant_detail___move_assignment_4914f<
    __variant_detail___traits_1b87b<i32, string>,
    __copy_constructor___traits_i32_string_1,
>;

#[cfg(feature = "unittests")]
pub type __move_assignment_134b = __variant_detail___move_assignment_4914f<
    __traits_monostate_25bd,
    __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>,
>;

#[cfg(feature = "unittests")]
pub type __move_assignment_bfff = __variant_detail___move_assignment_4914f<
    __traits_monostate_usize_26d2,
    __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
>;

#[cfg(feature = "unittests")]
pub type __move_assignment_17a5 = __variant_detail___move_assignment_4914f<
    __traits_668c,
    __variant_detail___copy_constructor_de01d<__traits_668c, __base_0_f023>,
>;

#[cfg(feature = "unittests")]
pub type __move_assignment_fd60 = __variant_detail___move_assignment_4914f<
    __traits_e027,
    __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>,
>;

#[cfg(feature = "unittests")]
pub type __move_assignment_fa7f = __variant_detail___move_assignment_4914f<
    __variant_detail___traits_1b87b<tuple_7018, tuple_7018>,
    __copy_constructor_822d,
>;

#[cfg(feature = "unittests")]
pub type __move_assignment_a907 = __variant_detail___move_assignment_4914f<
    __traits_4b88,
    __variant_detail___copy_constructor_de01d<__traits_4b88, __base_0_668b>,
>;

pub type __move_assignment_b17d = __variant_detail___move_assignment_4914f<
    __traits_Ok__string_Err__TemporalError,
    __variant_detail___copy_constructor_f4995<
        __traits_Ok__string_Err__TemporalError,
        __base_1_Ok__string_Err__TemporalError,
    >,
>;

impl __move_assignment_b17d {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_91d70(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __assignment_2475::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_41c05(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_Ok__string_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut Ok_<string>,
    ) {
        __assignment_2475::ctor_in_place_index_t_0_Ok__string_ref(this as *mut __assignment_2475, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_6cbc0(this: *mut Self) {
        __assignment_2475::__variant_detail_dtor_25195(this as *mut __assignment_2475);
    }
}

impl<T: Copy>
    __variant_detail___move_assignment_4914f<
        __variant_detail___traits_1b87b<
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
        >,
        __variant_detail___copy_constructor_4aab7<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<
                0,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                1,
                2,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_T(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_1b87b<
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                >,
                __variant_detail___copy_constructor_4aab7<
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    temporal_rs_TemporalError,
                    __variant_detail___union_b582d<
                        0,
                        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        Err_<temporal_rs_TemporalError>,
                        1,
                        2,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_97c09(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __variant_detail___move_assignment_4914f<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___copy_constructor_4aab7<
            T,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_e5b89(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __assignment::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___copy_constructor_4aab7<
                    T,
                    temporal_rs_TemporalError,
                    __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                >,
            >::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_3c8df(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___move_assignment_4914f<__traits_93c5, __copy_constructor_14cc> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_96d99(this: *mut Self) {
        __assignment::<__traits_93c5, __copy_constructor_14cc>::__variant_detail_dtor_50167(
            this as *mut __assignment<__traits_93c5, __copy_constructor_14cc>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_b1dd, __copy_constructor_d304> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_141e4(this: *mut Self) {
        __assignment::<__traits_b1dd, __copy_constructor_d304>::__variant_detail_dtor_dcb69(
            this as *mut __assignment<__traits_b1dd, __copy_constructor_d304>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_35c4, __copy_constructor_769e> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_9efe0(this: *mut Self) {
        __assignment::<__traits_35c4, __copy_constructor_769e>::__variant_detail_dtor_40fcf(
            this as *mut __assignment<__traits_35c4, __copy_constructor_769e>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_a032, __copy_constructor_bab8> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_2407e(this: *mut Self) {
        __assignment::<__traits_a032, __copy_constructor_bab8>::__variant_detail_dtor_3a73b(
            this as *mut __assignment<__traits_a032, __copy_constructor_bab8>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_271a, __copy_constructor_f2b8> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_b30be(this: *mut Self) {
        __assignment::<__traits_271a, __copy_constructor_f2b8>::__variant_detail_dtor_b9f69(
            this as *mut __assignment<__traits_271a, __copy_constructor_f2b8>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_5836, __copy_constructor_9a33> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_df2c6(this: *mut Self) {
        __assignment::<__traits_5836, __copy_constructor_9a33>::__variant_detail_dtor_72ebf(
            this as *mut __assignment<__traits_5836, __copy_constructor_9a33>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_75ce, __copy_constructor_ebad> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_9b6bf(this: *mut Self) {
        __assignment::<__traits_75ce, __copy_constructor_ebad>::__variant_detail_dtor_c78db(
            this as *mut __assignment<__traits_75ce, __copy_constructor_ebad>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_d2d6, __copy_constructor_64d0> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_ed781(this: *mut Self) {
        __assignment::<__traits_d2d6, __copy_constructor_64d0>::__variant_detail_dtor_7fa6b(
            this as *mut __assignment<__traits_d2d6, __copy_constructor_64d0>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_83c0, __copy_constructor_314f> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_76214(this: *mut Self) {
        __assignment::<__traits_83c0, __copy_constructor_314f>::__variant_detail_dtor_c7a68(
            this as *mut __assignment<__traits_83c0, __copy_constructor_314f>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_2af9, __copy_constructor_eb8a> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_1cb80(this: *mut Self) {
        __assignment::<__traits_2af9, __copy_constructor_eb8a>::__variant_detail_dtor_7653f(
            this as *mut __assignment<__traits_2af9, __copy_constructor_eb8a>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_6db2, __copy_constructor_8ab7> {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider_ref(p1: in_place_index_t<0>, p2: *mut Ok_<unique_ptr_Provider>) -> Self {
        Self {
            base: __assignment::<__traits_6db2, __copy_constructor_8ab7>::new_Ok__unique_ptr_Provider_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__monostate_ref(p1: in_place_index_t<1>, p2: Err_<monostate>) -> Self {
        Self {
            base: __assignment::<__traits_6db2, __copy_constructor_8ab7>::new_in_place_index_t_1_Err__monostate_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_2c2fc(this: *mut Self) {
        __assignment::<__traits_6db2, __copy_constructor_8ab7>::__variant_detail_dtor_13266(
            this as *mut __assignment<__traits_6db2, __copy_constructor_8ab7>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_96c0, __copy_constructor_b12f> {
    #[inline]
    pub unsafe fn __variant_detail_dtor_b4c0b(this: *mut Self) {
        __assignment::<__traits_96c0, __copy_constructor_b12f>::__variant_detail_dtor_e6abf(
            this as *mut __assignment<__traits_96c0, __copy_constructor_b12f>,
        );
    }
}

impl __variant_detail___move_assignment_4914f<__traits_72b8, __copy_constructor_2b9b> {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        Self {
            base: __assignment::<__traits_72b8, __copy_constructor_2b9b>::new_Ok__OwnedRelativeTo_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_ae650(this: *mut Self) {
        __assignment::<__traits_72b8, __copy_constructor_2b9b>::__variant_detail_dtor_3b047(
            this as *mut __assignment<__traits_72b8, __copy_constructor_2b9b>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __move_assignment_59b4 = __variant_detail___move_assignment_4914f<
    __traits_FunctionType_17e1,
    __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___copy_assignment_acfc9<_Traits, T> {
    pub base: __variant_detail___move_assignment_d777b<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

pub type __copy_assignment_6f27 = __variant_detail___copy_assignment_acfc9<
    __variant_detail___traits_1b87b<i8, ElementOfImplCorpusType>,
    __base_0_i8_ElementOfImplCorpusType,
>;

impl<T: Copy, U: Copy>
    __variant_detail___copy_assignment_acfc9<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_0e9b7(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_58503(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_e06cf(p1: in_place_index_t<1>, p2: *mut U) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_ee079<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_1_T_93911(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __copy_assignment_6846 = __variant_detail___copy_assignment_acfc9<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, i32>,
    __base_0_ElementOfImplCorpusType_i32,
>;

impl<T: Copy, U: Copy>
    __variant_detail___copy_assignment_acfc9<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_3c0bd(p1: in_place_index_t<0>, p2: T) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_0_T_e1857(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_3a8ab(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
            >::__variant_detail_new_in_place_index_t_1_T_bf713(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __copy_assignment_9e6e = __variant_detail___copy_assignment_acfc9<
    __variant_detail___traits_1b87b<ElementOfImplCorpusType, u32>,
    __base_0_ElementOfImplCorpusType_u32,
>;

pub type __copy_assignment___traits_ExitCodeT_SignalT_0 =
    __variant_detail___copy_assignment_acfc9<__variant_detail___traits_1b87b<i32, i32>, __base_0_ExitCodeT_SignalT>;

impl __variant_detail___copy_assignment_acfc9<__traits_monostate_4db2, __base_0_monostate_f173> {
    #[inline]
    pub unsafe fn new_monostate_ref(p1: in_place_index_t<0>, p2: monostate) -> Self {
        Self { base: __variant_detail___move_assignment_d777b::<__traits_monostate_4db2, __base_0_monostate_f173>::new_monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_BinaryOperationHint_ref(
        p1: in_place_index_t<2>,
        p2: BinaryOperationHint,
    ) -> Self {
        Self { base: __variant_detail___move_assignment_d777b::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_2_BinaryOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CompareOperationHint_ref(
        p1: in_place_index_t<1>,
        p2: CompareOperationHint,
    ) -> Self {
        Self { base: __variant_detail___move_assignment_d777b::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_1_CompareOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl<T: Copy>
    __variant_detail___copy_assignment_acfc9<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
        __variant_detail___base_42433<
            0,
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_c272f<Ok_<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_be749(p1: in_place_index_t<0>, p2: Ok_<T>) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_f5f2f(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___copy_assignment_acfc9<__traits_Ok__TimeZone_Err__TemporalError, __base_0_Ok__TimeZone_2da2> {
    #[inline]
    pub unsafe fn new_Ok__TimeZone_ref(p1: in_place_index_t<0>, p2: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __traits_Ok__TimeZone_Err__TemporalError,
                __base_0_Ok__TimeZone_2da2,
            >::new_Ok__TimeZone_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___copy_assignment_acfc9<__traits_HistogramUpdate_84f8, __base_0_0e5e> {
    #[inline]
    pub unsafe fn new_HistogramUpdate_ref(
        p1: in_place_index_t<0>,
        p2: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self { base: __variant_detail___move_assignment_d777b::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_HistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_StatsCounterUpdate_ref(
        p1: in_place_index_t<2>,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __variant_detail___move_assignment_d777b::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_2_StatsCounterUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_TimedHistogramUpdate_ref(
        p1: in_place_index_t<1>,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __variant_detail___move_assignment_d777b::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_1_TimedHistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __copy_assignment_92a3 = __variant_detail___copy_assignment_acfc9<
    __variant_detail___traits_1b87b<*mut Zone, *mut AccountingAllocator>,
    __base_0_Zone_ptr_6c10,
>;

impl<T: Copy>
    __variant_detail___copy_assignment_acfc9<
        __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
        __variant_detail___base_30e35<
            0,
            OptionMatch_Wildcard<T>,
            T,
            *mut T,
            __variant_detail___union_7b3af<
                0,
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_Wildcard_ref(p1: in_place_index_t<0>, p2: OptionMatch_Wildcard<T>) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___base_30e35<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_7b3af<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::new_Wildcard_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_ec31b(p1: in_place_index_t<1>, p2: T) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___base_30e35<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_7b3af<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_4fd4d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_83829(p1: in_place_index_t<2>, p2: *mut T) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                __variant_detail___base_30e35<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_7b3af<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_62ab7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy>
    __variant_detail___copy_assignment_acfc9<
        __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
        __variant_detail___base_0c6d9<
            0,
            ValueMatch_Wildcard<T>,
            OpIndex,
            *mut OpIndex,
            U,
            __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_2_T_88a2b(p1: in_place_index_t<2>, p2: *mut V<T>) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    U,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_ebe91(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl
    __variant_detail___copy_assignment_acfc9<
        __traits_Wildcard_OpIndex_OpIndex_ptr,
        __base_0_Wildcard_OpIndex_OpIndex_ptr,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_2_V_Word_ptr_ref(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __traits_Wildcard_OpIndex_OpIndex_ptr,
                __base_0_Wildcard_OpIndex_OpIndex_ptr,
            >::new_in_place_index_t_2_V_Word_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __variant_detail___copy_assignment_acfc9<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52> {
    #[inline]
    pub unsafe fn new_in_place_index_t_3(p1: in_place_index_t<3>, p2: u32) -> Self {
        Self {
            base: __variant_detail___move_assignment_d777b::<
                __traits_Wildcard_OpIndex_OpIndex_ptr_u32,
                __base_0_Wildcard_ec52,
            >::new_in_place_index_t_3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __copy_assignment___traits_GenericKind_u32_0 = __variant_detail___copy_assignment_acfc9<
    __variant_detail___traits_1b87b<GenericKind, u32>,
    __base_0_GenericKind_u32,
>;

pub type __copy_assignment___traits_WasmValue_PrintSymbol_0 = __variant_detail___copy_assignment_acfc9<
    __variant_detail___traits_1b87b<WasmValue, i32>,
    __base_0_WasmValue_PrintSymbol,
>;

impl __copy_assignment___traits_WasmValue_PrintSymbol_0 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_35b1f(
        p1: in_place_index_t<0>,
        p2: *mut WasmValue,
    ) -> Self {
        Self { base: __move_assignment___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_0b5c1(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type __copy_assignment___traits_NumType_RefType_0 = __variant_detail___copy_assignment_acfc9<
    __variant_detail___traits_1b87b<NumType, RefType>,
    __base_0_NumType_RefType,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___copy_assignment_c92f9<_Traits, T> {
    pub base: __variant_detail___move_assignment_4914f<_Traits, T>,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[cfg(feature = "unittests")]
pub type __copy_assignment_920f = __variant_detail___copy_assignment_c92f9<
    __traits_CopyableAny_2370,
    __variant_detail___copy_constructor_f4995<__traits_CopyableAny_2370, __base_1_CopyableAny_c312>,
>;

#[cfg(feature = "unittests")]
pub type __copy_assignment_e846 = __variant_detail___copy_assignment_c92f9<
    __traits_CopyableAny_afc7,
    __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
>;

#[cfg(feature = "unittests")]
pub type __copy_assignment_0dc8 = __variant_detail___copy_assignment_c92f9<
    __traits_296e,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
>;

#[cfg(feature = "unittests")]
pub type __copy_assignment_1663 = __variant_detail___copy_assignment_c92f9<
    __traits_4550,
    __variant_detail___copy_constructor_f4995<__traits_4550, __base_1_49a7>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __variant_detail___copy_assignment_c92f9<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_3_T(
        p1: in_place_index_t<3>,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            base: __variant_detail___move_assignment_4914f::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_ElementOfImplCorpusType_ref_23663(
        p1: in_place_index_t<0>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __variant_detail___move_assignment_4914f::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_ElementOfImplCorpusType_ref_81e43(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2_list_tuple_i8_ref(
        this: *mut Self,
        p1: in_place_index_t<2>,
        p2: *mut list_tuple_i8,
    ) {
        __variant_detail___move_assignment_4914f::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_2_list_tuple_i8_ref(
            this as *mut __variant_detail___move_assignment_4914f<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1_list_ff33_ref(this: *mut Self, p1: in_place_index_t<1>, p2: *mut list_ff33) {
        __variant_detail___move_assignment_4914f::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_1_list_ff33_ref(
            this as *mut __variant_detail___move_assignment_4914f<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __copy_assignment_8804 = __variant_detail___copy_assignment_c92f9<
    __traits_7b04,
    __variant_detail___copy_constructor_f4995<__traits_7b04, __base_1_9e50>,
>;

pub type __copy_assignment_c51d = __variant_detail___copy_assignment_c92f9<
    __traits_i32_pair_Register_ValueKind,
    __variant_detail___copy_constructor_de01d<
        __traits_i32_pair_Register_ValueKind,
        __base_0_i32_pair_Register_ValueKind,
    >,
>;

impl __copy_assignment_c51d {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_i32_ref_c595f(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self {
            base: __move_assignment_8ef6::__variant_detail_new_in_place_index_t_0_i32_ref_04154(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy>
    __variant_detail___copy_assignment_c92f9<
        __variant_detail___traits_1b87b<T, U>,
        __variant_detail___copy_constructor_de01d<
            __variant_detail___traits_1b87b<T, U>,
            __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1_T(p1: in_place_index_t<1>, p2: U) -> Self {
        Self {
            base: __variant_detail___move_assignment_4914f::<
                __variant_detail___traits_1b87b<T, U>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<T, U>,
                    __variant_detail___base_42433<0, T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
                >,
            >::new_in_place_index_t_1_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __copy_assignment___traits_i32_string_1 = __variant_detail___copy_assignment_c92f9<
    __variant_detail___traits_1b87b<i32, string>,
    __copy_constructor___traits_i32_string_1,
>;

#[cfg(feature = "unittests")]
pub type __copy_assignment_aea7 = __variant_detail___copy_assignment_c92f9<
    __traits_monostate_25bd,
    __variant_detail___copy_constructor_f4995<__traits_monostate_25bd, __base_1_monostate_dce1>,
>;

#[cfg(feature = "unittests")]
pub type __copy_assignment_9ed2 = __variant_detail___copy_assignment_c92f9<
    __traits_monostate_usize_26d2,
    __variant_detail___copy_constructor_f4995<__traits_monostate_usize_26d2, __base_1_monostate_a896>,
>;

#[cfg(feature = "unittests")]
pub type __copy_assignment_20e7 = __variant_detail___copy_assignment_c92f9<
    __traits_668c,
    __variant_detail___copy_constructor_de01d<__traits_668c, __base_0_f023>,
>;

#[cfg(feature = "unittests")]
pub type __copy_assignment_f28d = __variant_detail___copy_assignment_c92f9<
    __traits_e027,
    __variant_detail___copy_constructor_f4995<__traits_e027, __base_1_2ded>,
>;

#[cfg(feature = "unittests")]
pub type __copy_assignment_1449 = __variant_detail___copy_assignment_c92f9<
    __variant_detail___traits_1b87b<tuple_7018, tuple_7018>,
    __copy_constructor_822d,
>;

#[cfg(feature = "unittests")]
pub type __copy_assignment_de91 = __variant_detail___copy_assignment_c92f9<
    __traits_4b88,
    __variant_detail___copy_constructor_de01d<__traits_4b88, __base_0_668b>,
>;

pub type __copy_assignment_1d63 = __variant_detail___copy_assignment_c92f9<
    __traits_Ok__string_Err__TemporalError,
    __variant_detail___copy_constructor_f4995<
        __traits_Ok__string_Err__TemporalError,
        __base_1_Ok__string_Err__TemporalError,
    >,
>;

impl __copy_assignment_1d63 {
    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __move_assignment_b17d::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_91d70(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0_Ok__string_ref(
        this: *mut Self,
        p1: in_place_index_t<0>,
        p2: *mut Ok_<string>,
    ) {
        __move_assignment_b17d::ctor_in_place_index_t_0_Ok__string_ref(this as *mut __move_assignment_b17d, p1, p2);
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_e8597(this: *mut Self) {
        __move_assignment_b17d::__variant_detail_dtor_6cbc0(this as *mut __move_assignment_b17d);
    }
}

#[cfg(feature = "unittests")]
pub type __copy_assignment_9e38 = __variant_detail___copy_assignment_c92f9<
    __traits_FunctionType_17e1,
    __variant_detail___copy_constructor_f4995<__traits_FunctionType_17e1, __base_1_FunctionType_a40a>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___copy_assignment_4c251<T, U, V> {
    pub base: __variant_detail___move_assignment_4914f<
        __variant_detail___traits_1b87b<Ok_<T>, Err_<U>>,
        __variant_detail___copy_constructor_4aab7<T, U, V>,
    >,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type __copy_assignment_0018 =
    __variant_detail___copy_assignment_4c251<unique_ptr_Duration, temporal_rs_TemporalError, __union_1_0_6e19>;

impl<T: Copy>
    __variant_detail___copy_assignment_4c251<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<
            0,
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
            1,
            2,
        >,
    >
{
    #[inline]
    pub unsafe fn new(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self {
            base: __variant_detail___move_assignment_4914f::<
                __variant_detail___traits_1b87b<
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                >,
                __variant_detail___copy_constructor_4aab7<
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    temporal_rs_TemporalError,
                    __variant_detail___union_b582d<
                        0,
                        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        Err_<temporal_rs_TemporalError>,
                        1,
                        2,
                    >,
                >,
            >::new_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __variant_detail___copy_assignment_4c251<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__TemporalError_ref(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___move_assignment_4914f::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___copy_constructor_4aab7<
                    T,
                    temporal_rs_TemporalError,
                    __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                >,
            >::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_e5b89(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __copy_assignment_0018 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_af25c(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_93c5, __copy_constructor_14cc>::__variant_detail_dtor_96d99(
            this as *mut __variant_detail___move_assignment_4914f<__traits_93c5, __copy_constructor_14cc>,
        );
    }
}

pub type __copy_assignment_9af0 =
    __variant_detail___copy_assignment_4c251<unique_ptr_Instant, temporal_rs_TemporalError, __union_1_0_9039>;

impl __copy_assignment_9af0 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_692b4(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_b1dd, __copy_constructor_d304>::__variant_detail_dtor_141e4(
            this as *mut __variant_detail___move_assignment_4914f<__traits_b1dd, __copy_constructor_d304>,
        );
    }
}

pub type __copy_assignment_a0d2 =
    __variant_detail___copy_assignment_4c251<unique_ptr_ParsedDate, temporal_rs_TemporalError, __union_1_0_8c1f>;

impl __copy_assignment_a0d2 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_32755(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_35c4, __copy_constructor_769e>::__variant_detail_dtor_9efe0(
            this as *mut __variant_detail___move_assignment_4914f<__traits_35c4, __copy_constructor_769e>,
        );
    }
}

pub type __copy_assignment_21b7 =
    __variant_detail___copy_assignment_4c251<unique_ptr_ParsedDateTime, temporal_rs_TemporalError, __union_1_0_abd6>;

impl __copy_assignment_21b7 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_5dbe5(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_a032, __copy_constructor_bab8>::__variant_detail_dtor_2407e(
            this as *mut __variant_detail___move_assignment_4914f<__traits_a032, __copy_constructor_bab8>,
        );
    }
}

pub type __copy_assignment_0742 = __variant_detail___copy_assignment_4c251<
    unique_ptr_ParsedZonedDateTime,
    temporal_rs_TemporalError,
    __union_1_0_fa01,
>;

impl __copy_assignment_0742 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_a757c(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_271a, __copy_constructor_f2b8>::__variant_detail_dtor_b30be(
            this as *mut __variant_detail___move_assignment_4914f<__traits_271a, __copy_constructor_f2b8>,
        );
    }
}

pub type __copy_assignment_cbbc =
    __variant_detail___copy_assignment_4c251<unique_ptr_PlainDate, temporal_rs_TemporalError, __union_1_0_0bd9>;

impl __copy_assignment_cbbc {
    #[inline]
    pub unsafe fn __variant_detail_dtor_361df(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_5836, __copy_constructor_9a33>::__variant_detail_dtor_df2c6(
            this as *mut __variant_detail___move_assignment_4914f<__traits_5836, __copy_constructor_9a33>,
        );
    }
}

pub type __copy_assignment_1afd =
    __variant_detail___copy_assignment_4c251<unique_ptr_PlainDateTime, temporal_rs_TemporalError, __union_1_0_c846>;

impl __copy_assignment_1afd {
    #[inline]
    pub unsafe fn __variant_detail_dtor_0ba3a(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_75ce, __copy_constructor_ebad>::__variant_detail_dtor_9b6bf(
            this as *mut __variant_detail___move_assignment_4914f<__traits_75ce, __copy_constructor_ebad>,
        );
    }
}

pub type __copy_assignment_5b27 =
    __variant_detail___copy_assignment_4c251<unique_ptr_PlainMonthDay, temporal_rs_TemporalError, __union_1_0_71a5>;

impl __copy_assignment_5b27 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_9b33f(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_d2d6, __copy_constructor_64d0>::__variant_detail_dtor_ed781(
            this as *mut __variant_detail___move_assignment_4914f<__traits_d2d6, __copy_constructor_64d0>,
        );
    }
}

pub type __copy_assignment_4d40 =
    __variant_detail___copy_assignment_4c251<unique_ptr_PlainTime, temporal_rs_TemporalError, __union_1_0_f38e>;

impl __copy_assignment_4d40 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_e900d(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_83c0, __copy_constructor_314f>::__variant_detail_dtor_76214(
            this as *mut __variant_detail___move_assignment_4914f<__traits_83c0, __copy_constructor_314f>,
        );
    }
}

pub type __copy_assignment_7757 =
    __variant_detail___copy_assignment_4c251<unique_ptr_PlainYearMonth, temporal_rs_TemporalError, __union_1_0_4829>;

impl __copy_assignment_7757 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_83060(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_2af9, __copy_constructor_eb8a>::__variant_detail_dtor_1cb80(
            this as *mut __variant_detail___move_assignment_4914f<__traits_2af9, __copy_constructor_eb8a>,
        );
    }
}

pub type __copy_assignment_fd5a =
    __variant_detail___copy_assignment_4c251<unique_ptr_Provider, monostate, __union_1_0_0054>;

impl __copy_assignment_fd5a {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider_ref(p1: in_place_index_t<0>, p2: *mut Ok_<unique_ptr_Provider>) -> Self {
        Self { base: __variant_detail___move_assignment_4914f::<__traits_6db2, __copy_constructor_8ab7>::new_Ok__unique_ptr_Provider_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__monostate_ref(p1: in_place_index_t<1>, p2: Err_<monostate>) -> Self {
        Self { base: __variant_detail___move_assignment_4914f::<__traits_6db2, __copy_constructor_8ab7>::new_in_place_index_t_1_Err__monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_00c35(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_6db2, __copy_constructor_8ab7>::__variant_detail_dtor_2c2fc(
            this as *mut __variant_detail___move_assignment_4914f<__traits_6db2, __copy_constructor_8ab7>,
        );
    }
}

pub type __copy_assignment_8637 =
    __variant_detail___copy_assignment_4c251<unique_ptr_ZonedDateTime, temporal_rs_TemporalError, __union_1_0_f45c>;

impl __copy_assignment_8637 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_e8023(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_96c0, __copy_constructor_b12f>::__variant_detail_dtor_b4c0b(
            this as *mut __variant_detail___move_assignment_4914f<__traits_96c0, __copy_constructor_b12f>,
        );
    }
}

pub type __copy_assignment_d24d =
    __variant_detail___copy_assignment_4c251<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError, __union_1_0_ca76>;

impl __copy_assignment_d24d {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        Self { base: __variant_detail___move_assignment_4914f::<__traits_72b8, __copy_constructor_2b9b>::new_Ok__OwnedRelativeTo_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_0a041(this: *mut Self) {
        __variant_detail___move_assignment_4914f::<__traits_72b8, __copy_constructor_2b9b>::__variant_detail_dtor_ae650(
            this as *mut __variant_detail___move_assignment_4914f<__traits_72b8, __copy_constructor_2b9b>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___impl_01213<_Types0, _Types1, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

pub type __impl_i8_ElementOfImplCorpusType =
    __variant_detail___impl_01213<i8, ElementOfImplCorpusType, __copy_assignment_6f27>;

impl<_Types0: Copy, _Types1: Copy>
    __variant_detail___impl_01213<
        _Types0,
        _Types1,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_1b87b<_Types0, _Types1>,
            __variant_detail___base_42433<
                0,
                _Types0,
                _Types1,
                __variant_detail___union_ee079<0, _Types0, _Types1, 1, 2>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_9265f(p1: in_place_index_t<0>, p2: _Types0) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___base_42433<
                    0,
                    _Types0,
                    _Types1,
                    __variant_detail___union_ee079<0, _Types0, _Types1, 1, 2>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_0e9b7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_4cc75(p1: in_place_index_t<1>, p2: *mut _Types1) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___base_42433<
                    0,
                    _Types0,
                    _Types1,
                    __variant_detail___union_ee079<0, _Types0, _Types1, 1, 2>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_e06cf(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___impl_61b8f<_Types0, _Types1, _Types2, _Types3, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[cfg(feature = "unittests")]
pub type __impl_CopyableAny_94ea =
    __variant_detail___impl_61b8f<CopyableAny, CopyableAny, CopyableAny, CopyableAny, __copy_assignment_920f>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___impl_daf05<_Types0, _Types1, _Types2, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type __impl_CopyableAny_3f19 = __variant_detail___impl_daf05<
    CopyableAny,
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __copy_assignment_e846,
>;

#[cfg(feature = "unittests")]
pub type __impl_a508 =
    __variant_detail___impl_daf05<ElementOfImplCorpusType, ElementOfImplCorpusType, tuple_cefd, __copy_assignment_0dc8>;

pub type __impl_ElementOfImplCorpusType_i32 =
    __variant_detail___impl_01213<ElementOfImplCorpusType, i32, __copy_assignment_6846>;

impl<_Types0: Copy, _Types1: Copy>
    __variant_detail___impl_01213<
        _Types0,
        _Types1,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_1b87b<_Types0, _Types1>,
            __variant_detail___base_42433<
                0,
                _Types0,
                _Types1,
                __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_4d7ef(p1: in_place_index_t<0>, p2: _Types0) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___base_42433<
                    0,
                    _Types0,
                    _Types1,
                    __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_3c0bd(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_6ba39(p1: in_place_index_t<1>, p2: _Types1) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___base_42433<
                    0,
                    _Types0,
                    _Types1,
                    __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_3a8ab(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __assign(this: *mut Self, __arg: *mut _Types0) {
        __assignment::<
            __variant_detail___traits_1b87b<_Types0, _Types1>,
            __variant_detail___copy_constructor_de01d<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___base_42433<
                    0,
                    _Types0,
                    _Types1,
                    __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                >,
            >,
        >::__assign_alt(
            &raw mut (*this).base.base.base,
            __access___base::__access___get_alt_T_488_11e7b::<_Types0, _Types1>(this),
            __arg,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __impl_5027 = __variant_detail___impl_61b8f<
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    vector_JsType,
    __copy_assignment_1663,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __variant_detail___impl_61b8f<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_3_T(
        p1: in_place_index_t<3>,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            base: __variant_detail___copy_assignment_c92f9::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0_ElementOfImplCorpusType_ref(
        p1: in_place_index_t<0>,
        p2: ElementOfImplCorpusType,
    ) -> Self {
        Self {
            base: __variant_detail___copy_assignment_c92f9::<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_ElementOfImplCorpusType_ref_23663(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t<2>, p2: *mut list_tuple_i8) {
        __variant_detail___copy_assignment_c92f9::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_2_list_tuple_i8_ref(
            this as *mut __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t<1>, p2: *mut list_ff33) {
        __variant_detail___copy_assignment_c92f9::<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_1_list_ff33_ref(
            this as *mut __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
            p1,
            p2,
        );
        // get in_place_index_t constructor & friends
    }
}

#[cfg(feature = "unittests")]
pub type __impl_49a2 = __variant_detail___impl_61b8f<
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    vector_u16,
    __copy_assignment_8804,
>;

pub type __impl_ElementOfImplCorpusType_u32 =
    __variant_detail___impl_01213<ElementOfImplCorpusType, u32, __copy_assignment_9e6e>;

pub type __impl_ExitCodeT_SignalT =
    __variant_detail___impl_01213<i32, i32, __copy_assignment___traits_ExitCodeT_SignalT_0>;

pub type __impl_i32_pair_Register_ValueKind =
    __variant_detail___impl_01213<i32, pair<Register, ValueKind>, __copy_assignment_c51d>;

impl __impl_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_i32_ref_d81d3(p1: in_place_index_t<0>, p2: i32) -> Self {
        Self {
            base: __copy_assignment_c51d::__variant_detail_new_in_place_index_t_0_i32_ref_c595f(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<_Types0: Copy, _Types1: Copy>
    __variant_detail___impl_01213<
        _Types0,
        _Types1,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_1b87b<_Types0, _Types1>,
            __variant_detail___copy_constructor_de01d<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___base_42433<
                    0,
                    _Types0,
                    _Types1,
                    __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_T_87b19(p1: in_place_index_t<1>, p2: _Types1) -> Self {
        Self {
            base: __variant_detail___copy_assignment_c92f9::<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___copy_constructor_de01d<
                    __variant_detail___traits_1b87b<_Types0, _Types1>,
                    __variant_detail___base_42433<
                        0,
                        _Types0,
                        _Types1,
                        __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                    >,
                >,
            >::new_in_place_index_t_1_T(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __impl_i32_string = __variant_detail___impl_01213<i32, string, __copy_assignment___traits_i32_string_1>;

#[cfg(feature = "unittests")]
pub type __impl_monostate_2404 =
    __variant_detail___impl_daf05<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode, __copy_assignment_aea7>;

pub type __impl_monostate_cf6f = __variant_detail___impl_daf05<
    monostate,
    CompareOperationHint,
    BinaryOperationHint,
    __variant_detail___copy_assignment_acfc9<__traits_monostate_4db2, __base_0_monostate_f173>,
>;

impl __impl_monostate_cf6f {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_monostate_ref_e8723(
        p1: in_place_index_t<0>,
        p2: monostate,
    ) -> Self {
        Self { base: __variant_detail___copy_assignment_acfc9::<__traits_monostate_4db2, __base_0_monostate_f173>::new_monostate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_BinaryOperationHint_ref(
        p1: in_place_index_t<2>,
        p2: BinaryOperationHint,
    ) -> Self {
        Self { base: __variant_detail___copy_assignment_acfc9::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_2_BinaryOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_CompareOperationHint_ref(
        p1: in_place_index_t<1>,
        p2: CompareOperationHint,
    ) -> Self {
        Self { base: __variant_detail___copy_assignment_acfc9::<__traits_monostate_4db2, __base_0_monostate_f173>::new_in_place_index_t_1_CompareOperationHint_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type __impl_5eb5 = __variant_detail___impl_01213<__Cr_tuple_39ed7<usize>, tuple_7caf, __copy_assignment_20e7>;

#[cfg(feature = "unittests")]
pub type __impl_e2d6 = __variant_detail___impl_daf05<
    tuple_4b37,
    __Cr_tuple_39ed7<list_c801>,
    __Cr_tuple_39ed7<tuple_f893>,
    __copy_assignment_f28d,
>;

#[cfg(feature = "unittests")]
pub type __impl_bc6e = __variant_detail___impl_01213<
    __Cr_tuple_39ed7<variant_09ab>,
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    __copy_assignment_de91,
>;

pub type __impl_Ok__bool_Err__TemporalError = __variant_detail___impl_01213<
    Ok_<bool>,
    Err_<temporal_rs_TemporalError>,
    __variant_detail___copy_assignment_acfc9<
        __traits_Ok__bool_Err__TemporalError,
        __base_0_Ok__bool_Err__TemporalError,
    >,
>;

pub type __impl_Ok__f64_Err__TemporalError = __variant_detail___impl_01213<
    Ok_<f64>,
    Err_<temporal_rs_TemporalError>,
    __variant_detail___copy_assignment_acfc9<__traits_Ok__f64_Err__TemporalError, __base_0_Ok__f64_Err__TemporalError>,
>;

impl<T: Copy>
    __variant_detail___impl_01213<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
            __variant_detail___base_42433<
                0,
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___union_c272f<Ok_<T>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_57283(p1: in_place_index_t<0>, p2: Ok_<T>) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_be749(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_45227(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                __variant_detail___base_42433<
                    0,
                    Ok_<T>,
                    Err_<temporal_rs_TemporalError>,
                    __variant_detail___union_c272f<Ok_<T>>,
                >,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __impl_Ok__isize_Err__TemporalError = __variant_detail___impl_01213<
    Ok_<isize>,
    Err_<temporal_rs_TemporalError>,
    __variant_detail___copy_assignment_acfc9<
        __traits_Ok__isize_Err__TemporalError,
        __base_0_Ok__isize_Err__TemporalError,
    >,
>;

pub type __impl_Ok__i8_Err__TemporalError = __variant_detail___impl_01213<
    Ok_<i8>,
    Err_<temporal_rs_TemporalError>,
    __variant_detail___copy_assignment_acfc9<__traits_Ok__i8_Err__TemporalError, __base_0_Ok__i8_Err__TemporalError>,
>;

pub type __impl_Ok__string_Err__TemporalError =
    __variant_detail___impl_01213<Ok_<string>, Err_<temporal_rs_TemporalError>, __copy_assignment_1d63>;

impl __impl_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_a1655(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __copy_assignment_1d63::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_0(this: *mut Self, p1: in_place_index_t<0>, p2: *mut Ok_<string>) {
        __copy_assignment_1d63::ctor_in_place_index_t_0_Ok__string_ref(this as *mut __copy_assignment_1d63, p1, p2);
        // get in_place_index_t constructor & friends
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_7750c(this: *mut Self) {
        __copy_assignment_1d63::__variant_detail_dtor_e8597(this as *mut __copy_assignment_1d63);
    }
}

pub type __impl_fcff =
    __variant_detail___impl_01213<Ok_<unique_ptr_Duration>, Err_<temporal_rs_TemporalError>, __copy_assignment_0018>;

impl<T: Copy>
    __variant_detail___impl_01213<
        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___copy_assignment_4c251<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<
                0,
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                1,
                2,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_T_f527f(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> Self {
        Self {
            base: __variant_detail___copy_assignment_4c251::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<
                    0,
                    Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    Err_<temporal_rs_TemporalError>,
                    1,
                    2,
                >,
            >::new(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __variant_detail___impl_01213<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___copy_assignment_4c251<
            T,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >,
    >
{
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_aa931(
        p1: in_place_index_t<1>,
        p2: *mut Err_<temporal_rs_TemporalError>,
    ) -> Self {
        Self {
            base: __variant_detail___copy_assignment_4c251::<
                T,
                temporal_rs_TemporalError,
                __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
            >::new_in_place_index_t_1_Err__TemporalError_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __impl_fcff {
    #[inline]
    pub unsafe fn __variant_detail_dtor_44e64(this: *mut Self) {
        __copy_assignment_0018::__variant_detail_dtor_af25c(this as *mut __copy_assignment_0018);
    }
}

pub type __impl_9daf =
    __variant_detail___impl_01213<Ok_<unique_ptr_Instant>, Err_<temporal_rs_TemporalError>, __copy_assignment_9af0>;

impl __impl_9daf {
    #[inline]
    pub unsafe fn __variant_detail_dtor_0a2cd(this: *mut Self) {
        __copy_assignment_9af0::__variant_detail_dtor_692b4(this as *mut __copy_assignment_9af0);
    }
}

pub type __impl_ac59 =
    __variant_detail___impl_01213<Ok_<unique_ptr_ParsedDate>, Err_<temporal_rs_TemporalError>, __copy_assignment_a0d2>;

impl __impl_ac59 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_3b9d7(this: *mut Self) {
        __copy_assignment_a0d2::__variant_detail_dtor_32755(this as *mut __copy_assignment_a0d2);
    }
}

pub type __impl_1abf = __variant_detail___impl_01213<
    Ok_<unique_ptr_ParsedDateTime>,
    Err_<temporal_rs_TemporalError>,
    __copy_assignment_21b7,
>;

impl __impl_1abf {
    #[inline]
    pub unsafe fn __variant_detail_dtor_6e933(this: *mut Self) {
        __copy_assignment_21b7::__variant_detail_dtor_5dbe5(this as *mut __copy_assignment_21b7);
    }
}

pub type __impl_e2bd = __variant_detail___impl_01213<
    Ok_<unique_ptr_ParsedZonedDateTime>,
    Err_<temporal_rs_TemporalError>,
    __copy_assignment_0742,
>;

impl __impl_e2bd {
    #[inline]
    pub unsafe fn __variant_detail_dtor_6bec0(this: *mut Self) {
        __copy_assignment_0742::__variant_detail_dtor_a757c(this as *mut __copy_assignment_0742);
    }
}

pub type __impl_8e11 =
    __variant_detail___impl_01213<Ok_<unique_ptr_PlainDate>, Err_<temporal_rs_TemporalError>, __copy_assignment_cbbc>;

impl __impl_8e11 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_be139(this: *mut Self) {
        __copy_assignment_cbbc::__variant_detail_dtor_361df(this as *mut __copy_assignment_cbbc);
    }
}

pub type __impl_2cec = __variant_detail___impl_01213<
    Ok_<unique_ptr_PlainDateTime>,
    Err_<temporal_rs_TemporalError>,
    __copy_assignment_1afd,
>;

impl __impl_2cec {
    #[inline]
    pub unsafe fn __variant_detail_dtor_2a32b(this: *mut Self) {
        __copy_assignment_1afd::__variant_detail_dtor_0ba3a(this as *mut __copy_assignment_1afd);
    }
}

pub type __impl_af1d = __variant_detail___impl_01213<
    Ok_<unique_ptr_PlainMonthDay>,
    Err_<temporal_rs_TemporalError>,
    __copy_assignment_5b27,
>;

impl __impl_af1d {
    #[inline]
    pub unsafe fn __variant_detail_dtor_69ce5(this: *mut Self) {
        __copy_assignment_5b27::__variant_detail_dtor_9b33f(this as *mut __copy_assignment_5b27);
    }
}

pub type __impl_b2b2 =
    __variant_detail___impl_01213<Ok_<unique_ptr_PlainTime>, Err_<temporal_rs_TemporalError>, __copy_assignment_4d40>;

impl __impl_b2b2 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_2138b(this: *mut Self) {
        __copy_assignment_4d40::__variant_detail_dtor_e900d(this as *mut __copy_assignment_4d40);
    }
}

pub type __impl_7c45 = __variant_detail___impl_01213<
    Ok_<unique_ptr_PlainYearMonth>,
    Err_<temporal_rs_TemporalError>,
    __copy_assignment_7757,
>;

impl __impl_7c45 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_3f365(this: *mut Self) {
        __copy_assignment_7757::__variant_detail_dtor_83060(this as *mut __copy_assignment_7757);
    }
}

pub type __impl_8990 = __variant_detail___impl_01213<Ok_<unique_ptr_Provider>, Err_<monostate>, __copy_assignment_fd5a>;

impl __impl_8990 {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider_ref(p1: in_place_index_t<0>, p2: *mut Ok_<unique_ptr_Provider>) -> Self {
        Self { base: __copy_assignment_fd5a::new_Ok__unique_ptr_Provider_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_Err__monostate_ref(p1: in_place_index_t<1>, p2: Err_<monostate>) -> Self {
        Self {
            base: __copy_assignment_fd5a::new_in_place_index_t_1_Err__monostate_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_23a72(this: *mut Self) {
        __copy_assignment_fd5a::__variant_detail_dtor_00c35(this as *mut __copy_assignment_fd5a);
    }
}

pub type __impl_dcf4 = __variant_detail___impl_01213<
    Ok_<unique_ptr_ZonedDateTime>,
    Err_<temporal_rs_TemporalError>,
    __copy_assignment_8637,
>;

impl __impl_dcf4 {
    #[inline]
    pub unsafe fn __variant_detail_dtor_3d985(this: *mut Self) {
        __copy_assignment_8637::__variant_detail_dtor_e8023(this as *mut __copy_assignment_8637);
    }
}

pub type __impl_cff7 = __variant_detail___impl_01213<
    Ok_<temporal_rs_OwnedRelativeTo>,
    Err_<temporal_rs_TemporalError>,
    __copy_assignment_d24d,
>;

impl __impl_cff7 {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo_ref(
        p1: in_place_index_t<0>,
        p2: *mut Ok_<temporal_rs_OwnedRelativeTo>,
    ) -> Self {
        Self { base: __copy_assignment_d24d::new_Ok__OwnedRelativeTo_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __variant_detail_dtor_a49e8(this: *mut Self) {
        __copy_assignment_d24d::__variant_detail_dtor_0a041(this as *mut __copy_assignment_d24d);
    }
}

pub type __impl_Ok__TimeZone_Err__TemporalError = __variant_detail___impl_01213<
    Ok_<temporal_rs_TimeZone>,
    Err_<temporal_rs_TemporalError>,
    __variant_detail___copy_assignment_acfc9<__traits_Ok__TimeZone_Err__TemporalError, __base_0_Ok__TimeZone_2da2>,
>;

impl __impl_Ok__TimeZone_Err__TemporalError {
    #[inline]
    pub unsafe fn new_Ok__TimeZone_ref(p1: in_place_index_t<0>, p2: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __traits_Ok__TimeZone_Err__TemporalError,
                __base_0_Ok__TimeZone_2da2,
            >::new_Ok__TimeZone_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __impl_61cb = __variant_detail___impl_01213<
    Local<WasmModuleObject>,
    Local<Value>,
    __variant_detail___copy_assignment_acfc9<__traits_2144, __base_0_f6e5>,
>;

pub type __impl_HistogramUpdate_ad7a = __variant_detail___impl_daf05<
    DelayedCounterUpdates_HistogramUpdate,
    DelayedCounterUpdates_TimedHistogramUpdate,
    DelayedCounterUpdates_StatsCounterUpdate,
    __variant_detail___copy_assignment_acfc9<__traits_HistogramUpdate_84f8, __base_0_0e5e>,
>;

impl __impl_HistogramUpdate_ad7a {
    #[inline]
    pub unsafe fn new_HistogramUpdate_ref(
        p1: in_place_index_t<0>,
        p2: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self { base: __variant_detail___copy_assignment_acfc9::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_HistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_StatsCounterUpdate_ref(
        p1: in_place_index_t<2>,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __variant_detail___copy_assignment_acfc9::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_2_StatsCounterUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_TimedHistogramUpdate_ref(
        p1: in_place_index_t<1>,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __variant_detail___copy_assignment_acfc9::<__traits_HistogramUpdate_84f8, __base_0_0e5e>::new_in_place_index_t_1_TimedHistogramUpdate_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type __impl_PageIterator_LargePageIterator = __variant_detail___impl_01213<
    PageIteratorImpl<NormalPage, *mut NormalPage>,
    PageIteratorImpl<LargePage, *mut LargePage>,
    __variant_detail___copy_assignment_acfc9<
        __traits_PageIterator_LargePageIterator,
        __base_0_PageIterator_LargePageIterator,
    >,
>;

pub type __impl_Zone_ptr_AccountingAllocator_ptr =
    __variant_detail___impl_01213<*mut Zone, *mut AccountingAllocator, __copy_assignment_92a3>;

pub type __impl_Wildcard_37e2 = __variant_detail___impl_daf05<
    OptionMatch_Wildcard<u8>,
    u8,
    *mut u8,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_8b43, __base_0_Wildcard_c059>,
>;

impl<_Types1: Copy>
    __variant_detail___impl_daf05<
        OptionMatch_Wildcard<_Types1>,
        _Types1,
        *mut _Types1,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_205bf<OptionMatch_Wildcard<_Types1>, _Types1, *mut _Types1>,
            __variant_detail___base_30e35<
                0,
                OptionMatch_Wildcard<_Types1>,
                _Types1,
                *mut _Types1,
                __variant_detail___union_7b3af<
                    0,
                    OptionMatch_Wildcard<_Types1>,
                    _Types1,
                    *mut _Types1,
                    __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_Wildcard_ref(p1: in_place_index_t<0>, p2: OptionMatch_Wildcard<_Types1>) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<_Types1>, _Types1, *mut _Types1>,
                __variant_detail___base_30e35<
                    0,
                    OptionMatch_Wildcard<_Types1>,
                    _Types1,
                    *mut _Types1,
                    __variant_detail___union_7b3af<
                        0,
                        OptionMatch_Wildcard<_Types1>,
                        _Types1,
                        *mut _Types1,
                        __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                    >,
                >,
            >::new_Wildcard_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1_T(p1: in_place_index_t<1>, p2: _Types1) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<_Types1>, _Types1, *mut _Types1>,
                __variant_detail___base_30e35<
                    0,
                    OptionMatch_Wildcard<_Types1>,
                    _Types1,
                    *mut _Types1,
                    __variant_detail___union_7b3af<
                        0,
                        OptionMatch_Wildcard<_Types1>,
                        _Types1,
                        *mut _Types1,
                        __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_ec31b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2_T(p1: in_place_index_t<2>, p2: *mut _Types1) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_205bf<OptionMatch_Wildcard<_Types1>, _Types1, *mut _Types1>,
                __variant_detail___base_30e35<
                    0,
                    OptionMatch_Wildcard<_Types1>,
                    _Types1,
                    *mut _Types1,
                    __variant_detail___union_7b3af<
                        0,
                        OptionMatch_Wildcard<_Types1>,
                        _Types1,
                        *mut _Types1,
                        __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_83829(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __impl_Wildcard_9f39 = __variant_detail___impl_daf05<
    OptionMatch_Wildcard<RegisterRepresentation>,
    RegisterRepresentation,
    *mut RegisterRepresentation,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_47cc, __base_0_Wildcard_bde9>,
>;

pub type __impl_Wildcard_4340 = __variant_detail___impl_daf05<
    OptionMatch_Wildcard<WordRepresentation>,
    WordRepresentation,
    *mut WordRepresentation,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_4a44, __base_0_Wildcard_2a3e>,
>;

pub type __impl_Wildcard_OpIndex_OpIndex_ptr_f32 = __variant_detail___impl_61b8f<
    ValueMatch_Wildcard<FloatWithBits<32>>,
    OpIndex,
    *mut OpIndex,
    f32,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_OpIndex_OpIndex_ptr_f32, __base_0_Wildcard_aae4>,
>;

impl<T: Copy, _Types3: Copy>
    __variant_detail___impl_61b8f<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        _Types3,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, _Types3>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                _Types3,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new(p1: in_place_index_t<2>, p2: *mut V<T>) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, _Types3>,
                __variant_detail___base_0c6d9<
                    0,
                    ValueMatch_Wildcard<T>,
                    OpIndex,
                    *mut OpIndex,
                    _Types3,
                    __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3>,
                >,
            >::__variant_detail_new_in_place_index_t_2_T_88a2b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __impl_Wildcard_OpIndex_OpIndex_ptr = __variant_detail___impl_daf05<
    ValueMatch_Word_0_Wildcard,
    OpIndex,
    *mut OpIndex,
    __variant_detail___copy_assignment_acfc9<
        __traits_Wildcard_OpIndex_OpIndex_ptr,
        __base_0_Wildcard_OpIndex_OpIndex_ptr,
    >,
>;

impl __impl_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_in_place_index_t_2_V_Word_ptr_ref(p1: in_place_index_t<2>, p2: *mut V<Word>) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __traits_Wildcard_OpIndex_OpIndex_ptr,
                __base_0_Wildcard_OpIndex_OpIndex_ptr,
            >::new_in_place_index_t_2_V_Word_ptr_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __impl_Wildcard_OpIndex_OpIndex_ptr_u32 = __variant_detail___impl_61b8f<
    ValueMatch_Wildcard<WordWithBits<32>>,
    OpIndex,
    *mut OpIndex,
    u32,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52>,
>;

impl __impl_Wildcard_OpIndex_OpIndex_ptr_u32 {
    #[inline]
    pub unsafe fn new_in_place_index_t_3_u32_ref(p1: in_place_index_t<3>, p2: u32) -> Self {
        Self {
            base: __variant_detail___copy_assignment_acfc9::<
                __traits_Wildcard_OpIndex_OpIndex_ptr_u32,
                __base_0_Wildcard_ec52,
            >::new_in_place_index_t_3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __impl_Wildcard_OpIndex_508f = __variant_detail___impl_61b8f<
    ValueMatch_Wildcard<WordWithBits<64>>,
    OpIndex,
    *mut OpIndex,
    usize,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_OpIndex_391a, __base_0_Wildcard_3f23>,
>;

pub type __impl_GenericKind_u32 =
    __variant_detail___impl_01213<GenericKind, u32, __copy_assignment___traits_GenericKind_u32_0>;

pub type __impl_WasmValue_PrintSymbol =
    __variant_detail___impl_01213<WasmValue, i32, __copy_assignment___traits_WasmValue_PrintSymbol_0>;

impl __impl_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_WasmValue_ref_93847(
        p1: in_place_index_t<0>,
        p2: *mut WasmValue,
    ) -> Self {
        Self { base: __copy_assignment___traits_WasmValue_PrintSymbol_0::__variant_detail_new_in_place_index_t_0_WasmValue_ref_35b1f(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type __impl_FunctionType_e8f2 =
    __variant_detail___impl_daf05<FunctionType, StructType, ArrayType, __copy_assignment_9e38>;

#[cfg(feature = "unittests")]
pub type __impl_NumType_RefType =
    __variant_detail___impl_01213<NumType, RefType, __copy_assignment___traits_NumType_RefType_0>;

impl __impl_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn __assign_1_LargePageIterator(
        this: *mut Self,
        __arg: *mut PageIteratorImpl<LargePage, *mut LargePage>,
    ) {
        __assignment_6f48::__assign_alt_1_597c(
            &raw mut (*this).base.base.base,
            __access___base::__access___get_alt_T_488_979a7::<
                PageIteratorImpl<NormalPage, *mut NormalPage>,
                PageIteratorImpl<LargePage, *mut LargePage>,
            >(this),
            __arg,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_variant_38731<_Types0, _Types1, T> {
    pub __impl_: __variant_detail___impl_01213<
        _Types0,
        _Types1,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_1b87b<_Types0, _Types1>,
            __variant_detail___base_42433<0, _Types0, _Types1, T>,
        >,
    >,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

pub type variant_i8_ElementOfImplCorpusType =
    __Cr_variant_38731<i8, ElementOfImplCorpusType, __union_0_0_i8_ElementOfImplCorpusType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_variant_f03ad<_Types0, _Types1, _Types2, _Types3, T> {
    pub __impl_: __variant_detail___impl_61b8f<_Types0, _Types1, _Types2, _Types3, T>,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2, _Types3)>,
}

#[cfg(feature = "unittests")]
pub type variant_CopyableAny_dc04 =
    __Cr_variant_f03ad<CopyableAny, CopyableAny, CopyableAny, CopyableAny, __copy_assignment_920f>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_variant_8a68b<_Types0, _Types1, _Types2, T> {
    pub __impl_: __variant_detail___impl_daf05<_Types0, _Types1, _Types2, T>,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type variant_CopyableAny_f486 = __Cr_variant_8a68b<
    CopyableAny,
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __copy_assignment_e846,
>;

#[cfg(feature = "unittests")]
pub type variant_ede0 =
    __Cr_variant_8a68b<ElementOfImplCorpusType, ElementOfImplCorpusType, tuple_cefd, __copy_assignment_0dc8>;

#[cfg(feature = "unittests")]
pub type variant_d3fa =
    __Cr_variant_f03ad<ElementOfImplCorpusType, list_ff33, list_tuple_i8, vector_JsType, __copy_assignment_1663>;

#[cfg(feature = "unittests")]
pub type variant_e1d0 =
    __Cr_variant_f03ad<ElementOfImplCorpusType, list_ff33, list_tuple_i8, vector_u16, __copy_assignment_8804>;

pub type variant_ElementOfImplCorpusType_u32 =
    __Cr_variant_38731<ElementOfImplCorpusType, u32, __union_0_0_ElementOfImplCorpusType_u32>;

pub type variant_ExitCodeT_SignalT = __Cr_variant_38731<i32, i32, __union_0_0_ExitCodeT_SignalT>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_variant_ff0ed<_Types0, _Types1, T> {
    pub __impl_: T,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

pub type variant_i32_pair_Register_ValueKind =
    __Cr_variant_ff0ed<i32, pair<Register, ValueKind>, __impl_i32_pair_Register_ValueKind>;

pub type variant_i32_string = __Cr_variant_ff0ed<i32, string, __impl_i32_string>;

#[cfg(feature = "unittests")]
pub type variant_monostate_0335 =
    __Cr_variant_8a68b<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode, __copy_assignment_aea7>;

pub type variant_monostate_1e5d = __Cr_variant_8a68b<
    monostate,
    CompareOperationHint,
    BinaryOperationHint,
    __variant_detail___copy_assignment_acfc9<__traits_monostate_4db2, __base_0_monostate_f173>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_variant_deab1<_Types0, _Types1, _Types2, T> {
    pub _empty: [u8; 8],
    pub __impl_: __variant_detail___impl_daf05<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
                __variant_detail___base_30e35<1, _Types0, _Types1, _Types2, T>,
            >,
        >,
    >,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "unittests")]
pub type variant_00fe =
    __Cr_variant_deab1<tuple_4b37, __Cr_tuple_39ed7<list_c801>, __Cr_tuple_39ed7<tuple_f893>, __union_1_0_88a5>;

#[cfg(feature = "unittests")]
pub type variant_37e9 = __Cr_variant_ff0ed<tuple_7018, tuple_7018, __impl_5f4a>;

pub type variant_Ok__bool_Err__TemporalError =
    __Cr_variant_38731<Ok_<bool>, Err_<temporal_rs_TemporalError>, __union_0_0_Ok__bool_Err__TemporalError>;

pub type variant_Ok__f64_Err__TemporalError =
    __Cr_variant_38731<Ok_<f64>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<f64>>>;

pub type variant_Ok__isize_Err__TemporalError =
    __Cr_variant_38731<Ok_<isize>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<isize>>>;

pub type variant_Ok__i8_Err__TemporalError =
    __Cr_variant_38731<Ok_<i8>, Err_<temporal_rs_TemporalError>, __union_0_0_Ok__i8_Err__TemporalError>;

pub type variant_Ok__string_Err__TemporalError =
    __Cr_variant_ff0ed<Ok_<string>, Err_<temporal_rs_TemporalError>, __impl_Ok__string_Err__TemporalError>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_variant_cdab3<T, U, V> {
    pub __impl_: __variant_detail___impl_01213<Ok_<T>, Err_<U>, __variant_detail___copy_assignment_4c251<T, U, V>>,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type variant_7873 = __Cr_variant_cdab3<unique_ptr_Duration, temporal_rs_TemporalError, __union_1_0_6e19>;

pub type variant_ba0a = __Cr_variant_cdab3<unique_ptr_Instant, temporal_rs_TemporalError, __union_1_0_9039>;

pub type variant_4cc7 = __Cr_variant_cdab3<unique_ptr_ParsedDate, temporal_rs_TemporalError, __union_1_0_8c1f>;

pub type variant_50c2 = __Cr_variant_cdab3<unique_ptr_ParsedDateTime, temporal_rs_TemporalError, __union_1_0_abd6>;

pub type variant_94bb = __Cr_variant_cdab3<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError, __union_1_0_fa01>;

pub type variant_0b56 = __Cr_variant_cdab3<unique_ptr_PlainDate, temporal_rs_TemporalError, __union_1_0_0bd9>;

pub type variant_f66e = __Cr_variant_cdab3<unique_ptr_PlainDateTime, temporal_rs_TemporalError, __union_1_0_c846>;

pub type variant_217a = __Cr_variant_cdab3<unique_ptr_PlainMonthDay, temporal_rs_TemporalError, __union_1_0_71a5>;

pub type variant_c8e2 = __Cr_variant_cdab3<unique_ptr_PlainTime, temporal_rs_TemporalError, __union_1_0_f38e>;

pub type variant_3d19 = __Cr_variant_cdab3<unique_ptr_PlainYearMonth, temporal_rs_TemporalError, __union_1_0_4829>;

pub type variant_41cd = __Cr_variant_cdab3<unique_ptr_Provider, monostate, __union_1_0_0054>;

pub type variant_315b = __Cr_variant_cdab3<unique_ptr_ZonedDateTime, temporal_rs_TemporalError, __union_1_0_f45c>;

pub type variant_0772 = __Cr_variant_cdab3<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError, __union_1_0_ca76>;

pub type variant_Ok__TimeZone_Err__TemporalError =
    __Cr_variant_38731<Ok_<temporal_rs_TimeZone>, Err_<temporal_rs_TemporalError>, __union_0_0_Ok__TimeZone_d7b8>;

pub type variant_5f3a = __Cr_variant_38731<Local<WasmModuleObject>, Local<Value>, __union_0_0_cb65>;

pub type variant_HistogramUpdate_4b84 = __Cr_variant_8a68b<
    DelayedCounterUpdates_HistogramUpdate,
    DelayedCounterUpdates_TimedHistogramUpdate,
    DelayedCounterUpdates_StatsCounterUpdate,
    __variant_detail___copy_assignment_acfc9<__traits_HistogramUpdate_84f8, __base_0_0e5e>,
>;

pub type variant_PageIterator_LargePageIterator = __Cr_variant_38731<
    PageIteratorImpl<NormalPage, *mut NormalPage>,
    PageIteratorImpl<LargePage, *mut LargePage>,
    __union_0_0_PageIterator_22c9,
>;

pub type variant_Zone_ptr_AccountingAllocator_ptr =
    __Cr_variant_38731<*mut Zone, *mut AccountingAllocator, __union_0_0_Zone_ptr_c1ff>;

pub type variant_Wildcard_4ba4 = __Cr_variant_8a68b<
    OptionMatch_Wildcard<u8>,
    u8,
    *mut u8,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_8b43, __base_0_Wildcard_c059>,
>;

pub type variant_Wildcard_2477 = __Cr_variant_8a68b<
    OptionMatch_Wildcard<RegisterRepresentation>,
    RegisterRepresentation,
    *mut RegisterRepresentation,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_47cc, __base_0_Wildcard_bde9>,
>;

pub type variant_Wildcard_de64 = __Cr_variant_8a68b<
    OptionMatch_Wildcard<WordRepresentation>,
    WordRepresentation,
    *mut WordRepresentation,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_4a44, __base_0_Wildcard_2a3e>,
>;

pub type variant_Wildcard_OpIndex_OpIndex_ptr_f32 = __Cr_variant_f03ad<
    ValueMatch_Wildcard<FloatWithBits<32>>,
    OpIndex,
    *mut OpIndex,
    f32,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_OpIndex_OpIndex_ptr_f32, __base_0_Wildcard_aae4>,
>;

pub type variant_Wildcard_OpIndex_OpIndex_ptr = __Cr_variant_8a68b<
    ValueMatch_Word_0_Wildcard,
    OpIndex,
    *mut OpIndex,
    __variant_detail___copy_assignment_acfc9<
        __traits_Wildcard_OpIndex_OpIndex_ptr,
        __base_0_Wildcard_OpIndex_OpIndex_ptr,
    >,
>;

pub type variant_Wildcard_OpIndex_OpIndex_ptr_u32 = __Cr_variant_f03ad<
    ValueMatch_Wildcard<WordWithBits<32>>,
    OpIndex,
    *mut OpIndex,
    u32,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_OpIndex_OpIndex_ptr_u32, __base_0_Wildcard_ec52>,
>;

pub type variant_Wildcard_OpIndex_cb55 = __Cr_variant_f03ad<
    ValueMatch_Wildcard<WordWithBits<64>>,
    OpIndex,
    *mut OpIndex,
    usize,
    __variant_detail___copy_assignment_acfc9<__traits_Wildcard_OpIndex_391a, __base_0_Wildcard_3f23>,
>;

pub type variant_GenericKind_u32 = __Cr_variant_38731<GenericKind, u32, __union_0_0_GenericKind_u32>;

pub type variant_WasmValue_PrintSymbol = __Cr_variant_38731<WasmValue, i32, __union_0_0_WasmValue_PrintSymbol>;

#[cfg(feature = "unittests")]
pub type variant_FunctionType_a37b =
    __Cr_variant_deab1<FunctionType, StructType, ArrayType, __union_1_0_FunctionType_3b3d>;

impl<_Types0: Copy, _Types1: Copy>
    __Cr_variant_38731<_Types0, _Types1, __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>>
{
    #[inline]
    pub unsafe fn __Cr_new_T_1199_190ad(__arg: _Types0) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                _Types0,
                _Types1,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_1b87b<_Types0, _Types1>,
                    __variant_detail___base_42433<
                        0,
                        _Types0,
                        _Types1,
                        __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_4d7ef(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_1199_7e8d7(__arg: _Types1) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                _Types0,
                _Types1,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_1b87b<_Types0, _Types1>,
                    __variant_detail___base_42433<
                        0,
                        _Types0,
                        _Types1,
                        __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_6ba39(in_place_index_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t<0>, __args: _Types0) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                _Types0,
                _Types1,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_1b87b<_Types0, _Types1>,
                    __variant_detail___base_42433<
                        0,
                        _Types0,
                        _Types1,
                        __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_4d7ef(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t<1>, __args: _Types1) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                _Types0,
                _Types1,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_1b87b<_Types0, _Types1>,
                    __variant_detail___base_42433<
                        0,
                        _Types0,
                        _Types1,
                        __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_6ba39(in_place_index_1, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __arg: *mut _Types0) -> *mut Self {
        __variant_detail___impl_01213::<
            _Types0,
            _Types1,
            __variant_detail___copy_assignment_acfc9<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___base_42433<
                    0,
                    _Types0,
                    _Types1,
                    __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                >,
            >,
        >::__assign(&raw mut (*this).__impl_, __arg);
        this
    }

    #[inline]
    pub unsafe fn __Cr_emplace_T_1263_ae817(this: *mut Self, __args: *mut _Types0) -> *mut _Types0 {
        __assignment::<
            __variant_detail___traits_1b87b<_Types0, _Types1>,
            __variant_detail___copy_constructor_de01d<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___base_42433<
                    0,
                    _Types0,
                    _Types1,
                    __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                >,
            >,
        >::__variant_detail___emplace_T_926_cff4f(&raw mut (*this).__impl_.base.base.base, __args)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_T_1263_29c2b(this: *mut Self, __args: *mut _Types1) -> *mut _Types1 {
        __assignment::<
            __variant_detail___traits_1b87b<_Types0, _Types1>,
            __variant_detail___copy_constructor_de01d<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___base_42433<
                    0,
                    _Types0,
                    _Types1,
                    __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>,
                >,
            >,
        >::__variant_detail___emplace_T_926_84a31(&raw mut (*this).__impl_.base.base.base, __args)
    }
}

impl variant_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn new_i32_0_0_0_i32_0_0(__arg: i32) -> Self {
        Self {
            __impl_: __impl_i32_pair_Register_ValueKind::__variant_detail_new_in_place_index_t_0_i32_ref_d81d3(
                in_place_index_0,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_590c(__arg: pair<Register, ValueKind>) -> Self {
        Self {
            __impl_: __impl_i32_pair_Register_ValueKind::__variant_detail_new_in_place_index_t_1_T_87b19(
                in_place_index_1,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_f1a41(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.__variant_detail_valueless_by_exception_const_04313()
    }

    #[inline]
    pub unsafe fn __Cr_index_const_d4da8(self) -> usize {
        self.__impl_.base.base.base.base.base.base.base.base.__variant_detail_index_const_0da27()
    }
}

impl variant_monostate_1e5d {
    #[inline]
    pub unsafe fn new_a06b(__arg: BinaryOperationHint) -> Self {
        Self {
            __impl_: __impl_monostate_cf6f::new_in_place_index_t_2_BinaryOperationHint_ref(in_place_index_2, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_a86d(__arg: CompareOperationHint) -> Self {
        Self {
            __impl_: __impl_monostate_cf6f::new_in_place_index_t_1_CompareOperationHint_ref(in_place_index_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_monostate_0_0_0_monostate_0_0_monostate_ref_1199_067f9(__arg: monostate) -> Self {
        Self {
            __impl_: __impl_monostate_cf6f::__variant_detail_new_in_place_index_t_0_monostate_ref_e8723(
                in_place_index_0,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __Cr_variant_38731<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_Err__TemporalError_ref_1199_34769(__arg: *mut Err_<temporal_rs_TemporalError>) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                    __variant_detail___base_42433<
                        0,
                        Ok_<T>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_T_4cc75(in_place_index_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_1199_64c7d(__arg: Ok_<T>) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                    __variant_detail___base_42433<
                        0,
                        Ok_<T>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_9265f(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>> {
    #[inline]
    pub unsafe fn __Cr_new_Err__TemporalError_ref_1199_7594f(__arg: *mut Err_<temporal_rs_TemporalError>) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                    __variant_detail___base_42433<
                        0,
                        Ok_<T>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_c272f<Ok_<T>>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_45227(
                in_place_index_1, __arg
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_1199_a7af1(__arg: Ok_<T>) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_1b87b<Ok_<T>, Err_<temporal_rs_TemporalError>>,
                    __variant_detail___base_42433<
                        0,
                        Ok_<T>,
                        Err_<temporal_rs_TemporalError>,
                        __variant_detail___union_c272f<Ok_<T>>,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_57283(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl variant_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn new_6662(__arg: *mut Err_<temporal_rs_TemporalError>) -> Self {
        Self { __impl_: __impl_Ok__string_Err__TemporalError::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_a1655(in_place_index_1, __arg), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ctor_Ok__string_0_0_0_Ok__string_0_0(this: *mut Self, __arg: *mut Ok_<string>) {
        __impl_Ok__string_Err__TemporalError::ctor_in_place_index_t_0(
            &raw mut (*this).__impl_,
            in_place_index_0,
            __arg,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d92ee(this: *mut Self) {
        __impl_Ok__string_Err__TemporalError::__variant_detail_dtor_7750c(&raw mut (*this).__impl_);
    }
}

impl<T: Copy>
    __Cr_variant_cdab3<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >
{
    #[inline]
    pub unsafe fn new_Err__TemporalError_ref(__arg: *mut Err_<temporal_rs_TemporalError>) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                Ok_<T>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___copy_assignment_4c251<
                    T,
                    temporal_rs_TemporalError,
                    __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
                >,
            >::__variant_detail_new_in_place_index_t_1_Err__TemporalError_ref_aa931(
                in_place_index_1, __arg
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __Cr_variant_cdab3<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<
            0,
            Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            Err_<temporal_rs_TemporalError>,
            1,
            2,
        >,
    >
{
    #[inline]
    pub unsafe fn new(__arg: *mut Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>) -> Self {
        Self {
            __impl_: __variant_detail___impl_01213::<
                Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                Err_<temporal_rs_TemporalError>,
                __variant_detail___copy_assignment_4c251<
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    temporal_rs_TemporalError,
                    __variant_detail___union_b582d<
                        0,
                        Ok_<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        Err_<temporal_rs_TemporalError>,
                        1,
                        2,
                    >,
                >,
            >::__variant_detail_new_in_place_index_t_0_T_f527f(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl variant_41cd {
    #[inline]
    pub unsafe fn new_Err__monostate_0_0dd8(__arg: Err_<monostate>) -> Self {
        Self {
            __impl_: __impl_8990::new_in_place_index_t_1_Err__monostate_ref(in_place_index_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_2875(__arg: *mut Ok_<unique_ptr_Provider>) -> Self {
        Self {
            __impl_: __impl_8990::new_Ok__unique_ptr_Provider_ref(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a75ad(this: *mut Self) {
        __impl_8990::__variant_detail_dtor_23a72(&raw mut (*this).__impl_);
    }
}

impl variant_0772 {
    #[inline]
    pub unsafe fn new_a7e7(__arg: *mut Ok_<temporal_rs_OwnedRelativeTo>) -> Self {
        Self {
            __impl_: __impl_cff7::new_Ok__OwnedRelativeTo_ref(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a0db3(this: *mut Self) {
        __impl_cff7::__variant_detail_dtor_a49e8(&raw mut (*this).__impl_);
    }
}

impl variant_Ok__TimeZone_Err__TemporalError {
    #[inline]
    pub unsafe fn new_Ok__TimeZone_0_0_22d9(__arg: *mut Ok_<temporal_rs_TimeZone>) -> Self {
        Self {
            __impl_: __impl_Ok__TimeZone_Err__TemporalError::new_Ok__TimeZone_ref(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl variant_HistogramUpdate_4b84 {
    #[inline]
    pub unsafe fn new_HistogramUpdate_7bac(__arg: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self {
            __impl_: __impl_HistogramUpdate_ad7a::new_HistogramUpdate_ref(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_ae41(__arg: *mut DelayedCounterUpdates_StatsCounterUpdate) -> Self {
        Self {
            __impl_: __impl_HistogramUpdate_ad7a::new_in_place_index_t_2_StatsCounterUpdate_ref(
                in_place_index_2,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_8fd1(__arg: *mut DelayedCounterUpdates_TimedHistogramUpdate) -> Self {
        Self {
            __impl_: __impl_HistogramUpdate_ad7a::new_in_place_index_t_1_TimedHistogramUpdate_ref(
                in_place_index_1,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_0530b(this: *const Self) -> bool {
        __base_0_0e5e::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_index_const_29be0(this: *const Self) -> usize {
        __base_0_0e5e::__variant_detail_index_const_c46d1(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl<_Types1: Copy>
    __Cr_variant_8a68b<
        OptionMatch_Wildcard<_Types1>,
        _Types1,
        *mut _Types1,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_205bf<OptionMatch_Wildcard<_Types1>, _Types1, *mut _Types1>,
            __variant_detail___base_30e35<
                0,
                OptionMatch_Wildcard<_Types1>,
                _Types1,
                *mut _Types1,
                __variant_detail___union_7b3af<
                    0,
                    OptionMatch_Wildcard<_Types1>,
                    _Types1,
                    *mut _Types1,
                    __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_Wildcard_ref(__arg: OptionMatch_Wildcard<_Types1>) -> Self {
        Self {
            __impl_: __variant_detail___impl_daf05::<
                OptionMatch_Wildcard<_Types1>,
                _Types1,
                *mut _Types1,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<_Types1>, _Types1, *mut _Types1>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<_Types1>,
                        _Types1,
                        *mut _Types1,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<_Types1>,
                            _Types1,
                            *mut _Types1,
                            __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                        >,
                    >,
                >,
            >::new_Wildcard_ref(in_place_index_0, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_1199_764e1(__arg: _Types1) -> Self {
        Self {
            __impl_: __variant_detail___impl_daf05::<
                OptionMatch_Wildcard<_Types1>,
                _Types1,
                *mut _Types1,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<_Types1>, _Types1, *mut _Types1>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<_Types1>,
                        _Types1,
                        *mut _Types1,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<_Types1>,
                            _Types1,
                            *mut _Types1,
                            __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                        >,
                    >,
                >,
            >::new_in_place_index_t_1_T(in_place_index_1, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_1199_244f3(__arg: *mut _Types1) -> Self {
        Self {
            __impl_: __variant_detail___impl_daf05::<
                OptionMatch_Wildcard<_Types1>,
                _Types1,
                *mut _Types1,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<_Types1>, _Types1, *mut _Types1>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<_Types1>,
                        _Types1,
                        *mut _Types1,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<_Types1>,
                            _Types1,
                            *mut _Types1,
                            __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                        >,
                    >,
                >,
            >::new_in_place_index_t_2_T(in_place_index_2, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, _Types3: Copy>
    __Cr_variant_f03ad<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        _Types3,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, _Types3>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                _Types3,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new(__arg: *mut V<T>) -> Self {
        Self {
            __impl_: __variant_detail___impl_61b8f::<
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                _Types3,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, _Types3>,
                    __variant_detail___base_0c6d9<
                        0,
                        ValueMatch_Wildcard<T>,
                        OpIndex,
                        *mut OpIndex,
                        _Types3,
                        __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3>,
                    >,
                >,
            >::new(in_place_index_2, __arg),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_fc829(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.__variant_detail_valueless_by_exception_const_313f1()
    }

    #[inline]
    pub unsafe fn __Cr_index_const_9b027(self) -> usize {
        self.__impl_.base.base.base.base.base.base.base.base.__variant_detail_index_const_af167()
    }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_V_Word_ptr_ref_0_a3da(__arg: *mut V<Word>) -> Self {
        Self {
            __impl_: __impl_Wildcard_OpIndex_OpIndex_ptr::new_in_place_index_t_2_V_Word_ptr_ref(
                in_place_index_2,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr_u32 {
    #[inline]
    pub unsafe fn new_u32_ref_0_0_0_u32_3_0(__arg: u32) -> Self {
        Self {
            __impl_: __impl_Wildcard_OpIndex_OpIndex_ptr_u32::new_in_place_index_t_3_u32_ref(in_place_index_3, __arg),
            _of: std::marker::PhantomData,
        }
    }
}

impl variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn new_WasmValue_ref(__arg: *mut WasmValue) -> Self {
        Self {
            __impl_: __impl_WasmValue_PrintSymbol::__variant_detail_new_in_place_index_t_0_WasmValue_ref_93847(
                in_place_index_0,
                __arg,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t<0>, __args: ElementOfImplCorpusType) -> Self {
        Self {
            __impl_: __variant_detail___impl_61b8f::<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___copy_assignment_c92f9<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___copy_constructor_f4995<
                        __variant_detail___traits_3951b<
                            ElementOfImplCorpusType,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                        >,
                        __variant_detail___base_0c6d9<
                            1,
                            ElementOfImplCorpusType,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_d70fb<
                                0,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_c1de9<
                                    1,
                                    list_ff33,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_8360d<
                                        2,
                                        list_tuple_i8,
                                        __Cr_vector_a38e9<T, allocator<T>>,
                                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_0_ElementOfImplCorpusType_ref(in_place_index_0, __args),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_1(this: *mut Self, p1: in_place_index_t<1>, __args: *mut list_ff33) {
        __variant_detail___impl_61b8f::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_1(&raw mut (*this).__impl_, in_place_index_1, __args);
    }

    #[inline]
    pub unsafe fn ctor_in_place_index_t_2(this: *mut Self, p1: in_place_index_t<2>, __args: *mut list_tuple_i8) {
        __variant_detail___impl_61b8f::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::ctor_in_place_index_t_2(&raw mut (*this).__impl_, in_place_index_2, __args);
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_3(
        p1: in_place_index_t<3>,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self {
            __impl_: __variant_detail___impl_61b8f::<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___copy_assignment_c92f9<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___copy_constructor_f4995<
                        __variant_detail___traits_3951b<
                            ElementOfImplCorpusType,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                        >,
                        __variant_detail___base_0c6d9<
                            1,
                            ElementOfImplCorpusType,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_d70fb<
                                0,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_c1de9<
                                    1,
                                    list_ff33,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_8360d<
                                        2,
                                        list_tuple_i8,
                                        __Cr_vector_a38e9<T, allocator<T>>,
                                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >::new_in_place_index_t_3_T(in_place_index_3, __args),
            _of: std::marker::PhantomData,
        }
    }
}

impl variant_7873 {
    #[inline]
    pub unsafe fn __Cr_dtor_65ce6(this: *mut Self) {
        __impl_fcff::__variant_detail_dtor_44e64(&raw mut (*this).__impl_);
    }
}

impl variant_ba0a {
    #[inline]
    pub unsafe fn __Cr_dtor_39c92(this: *mut Self) {
        __impl_9daf::__variant_detail_dtor_0a2cd(&raw mut (*this).__impl_);
    }
}

impl variant_4cc7 {
    #[inline]
    pub unsafe fn __Cr_dtor_23934(this: *mut Self) {
        __impl_ac59::__variant_detail_dtor_3b9d7(&raw mut (*this).__impl_);
    }
}

impl variant_50c2 {
    #[inline]
    pub unsafe fn __Cr_dtor_bb740(this: *mut Self) {
        __impl_1abf::__variant_detail_dtor_6e933(&raw mut (*this).__impl_);
    }
}

impl variant_94bb {
    #[inline]
    pub unsafe fn __Cr_dtor_3c730(this: *mut Self) {
        __impl_e2bd::__variant_detail_dtor_6bec0(&raw mut (*this).__impl_);
    }
}

impl variant_0b56 {
    #[inline]
    pub unsafe fn __Cr_dtor_f6392(this: *mut Self) {
        __impl_8e11::__variant_detail_dtor_be139(&raw mut (*this).__impl_);
    }
}

impl variant_f66e {
    #[inline]
    pub unsafe fn __Cr_dtor_5819f(this: *mut Self) {
        __impl_2cec::__variant_detail_dtor_2a32b(&raw mut (*this).__impl_);
    }
}

impl variant_217a {
    #[inline]
    pub unsafe fn __Cr_dtor_92c91(this: *mut Self) {
        __impl_af1d::__variant_detail_dtor_69ce5(&raw mut (*this).__impl_);
    }
}

impl variant_c8e2 {
    #[inline]
    pub unsafe fn __Cr_dtor_3daed(this: *mut Self) {
        __impl_b2b2::__variant_detail_dtor_2138b(&raw mut (*this).__impl_);
    }
}

impl variant_3d19 {
    #[inline]
    pub unsafe fn __Cr_dtor_8134e(this: *mut Self) {
        __impl_7c45::__variant_detail_dtor_3f365(&raw mut (*this).__impl_);
    }
}

impl variant_315b {
    #[inline]
    pub unsafe fn __Cr_dtor_c4335(this: *mut Self) {
        __impl_dcf4::__variant_detail_dtor_3d985(&raw mut (*this).__impl_);
    }
}

impl variant_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn op_assign_da0e(
        this: *mut Self,
        __arg: *mut PageIteratorImpl<LargePage, *mut LargePage>,
    ) -> *mut Self {
        __impl_PageIterator_LargePageIterator::__assign_1_LargePageIterator(&raw mut (*this).__impl_, __arg);
        this
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy> __Cr_variant_38731<_Types0, _Types1, T> {
    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_75ea9(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.__variant_detail_valueless_by_exception_const_04313()
    }

    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_2f6cb(this: *const Self) -> bool {
        __variant_detail___base_42433::<0, _Types0, _Types1, T>::__variant_detail_valueless_by_exception_const_45167(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_index_const_55223(self) -> usize {
        self.__impl_.base.base.base.base.base.base.base.base.__variant_detail_index_const_0da27()
    }

    #[inline]
    pub unsafe fn __Cr_index_const_279db(this: *const Self) -> usize {
        __variant_detail___base_42433::<0, _Types0, _Types1, T>::__variant_detail_index_const_ed213(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, _Types3: Copy, T: Copy>
    __Cr_variant_f03ad<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<_Types0, _Types1, _Types2, _Types3>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<_Types0, _Types1, _Types2, _Types3>,
                __variant_detail___base_0c6d9<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_52f93(this: *const Self) -> bool {
        __variant_detail___base_0c6d9::<1, _Types0, _Types1, _Types2, _Types3, T>::__variant_detail_valueless_by_exception_const_83167(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn __Cr_index_const_f7d35(this: *const Self) -> usize {
        __variant_detail___base_0c6d9::<1, _Types0, _Types1, _Types2, _Types3, T>::__variant_detail_index_const_f4dab(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy>
    __Cr_variant_8a68b<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
                __variant_detail___base_30e35<
                    1,
                    _Types0,
                    _Types1,
                    _Types2,
                    __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_504b5(this: *const Self) -> bool {
        __variant_detail___base_30e35::<
            1,
            _Types0,
            _Types1,
            _Types2,
            __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
        >::__variant_detail_valueless_by_exception_const_c258d(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_index_const_c68d5(this: *const Self) -> usize {
        __variant_detail___base_30e35::<
            1,
            _Types0,
            _Types1,
            _Types2,
            __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
        >::__variant_detail_index_const_c46d1(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl<_Types0: Copy, _Types1: Copy, T: Copy>
    __Cr_variant_ff0ed<
        _Types0,
        _Types1,
        __variant_detail___impl_01213<
            _Types0,
            _Types1,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_1b87b<_Types0, _Types1>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_1b87b<_Types0, _Types1>,
                    __variant_detail___base_42433<1, _Types0, _Types1, T>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_8dcfd(this: *const Self) -> bool {
        __variant_detail___base_42433::<1, _Types0, _Types1, T>::__variant_detail_valueless_by_exception_const_45167(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_index_const_79791(this: *const Self) -> usize {
        __variant_detail___base_42433::<1, _Types0, _Types1, T>::__variant_detail_index_const_ed213(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy>
    __Cr_variant_8a68b<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___base_30e35<0, _Types0, _Types1, _Types2, T>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_valueless_by_exception_const_66445(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.__variant_detail_valueless_by_exception_const_e6c9f()
    }

    #[inline]
    pub unsafe fn __Cr_index_const_3a0eb(self) -> usize {
        self.__impl_.base.base.base.base.base.base.base.base.__variant_detail_index_const_30bc7()
    }
}

impl<_Types0: Copy, _Types1: Copy, _Types2: Copy, T: Copy> __Cr_variant_deab1<_Types0, _Types1, _Types2, T> {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __variant_detail___base_30e35::<1, _Types0, _Types1, _Types2, T>::__variant_detail_valueless_by_exception_const_c258d(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __variant_detail___base_30e35::<1, _Types0, _Types1, _Types2, T>::__variant_detail_index_const_c46d1(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> __Cr_variant_cdab3<T, U, V> {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __variant_detail___base_42433::<1, Ok_<T>, Err_<U>, V>::__variant_detail_valueless_by_exception_const_45167(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __variant_detail___base_42433::<1, Ok_<T>, Err_<U>, V>::__variant_detail_index_const_ed213(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

#[inline]
pub unsafe fn __Cr___holds_alternative_T_1340_39689<_Types0: Copy, _Types1: Copy, T: Copy, const _Ip: usize>(
    __v: __Cr_variant_38731<_Types0, _Types1, T>,
) -> bool {
    __v.__Cr_index_const_55223() == _Ip
}

#[inline]
pub unsafe fn __Cr___holds_alternative_T_1340_d75c1<
    _Types0: Copy,
    _Types1: Copy,
    _Types2: Copy,
    _Types3: Copy,
    T: Copy,
    const _Ip: usize,
>(
    __v: *const __Cr_variant_f03ad<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<_Types0, _Types1, _Types2, _Types3>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<_Types0, _Types1, _Types2, _Types3>,
                __variant_detail___base_0c6d9<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >,
) -> bool {
    __Cr_variant_f03ad::<
        _Types0,
        _Types1,
        _Types2,
        _Types3,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<_Types0, _Types1, _Types2, _Types3>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<_Types0, _Types1, _Types2, _Types3>,
                __variant_detail___base_0c6d9<1, _Types0, _Types1, _Types2, _Types3, T>,
            >,
        >,
    >::__Cr_index_const_f7d35(__v)
        == _Ip
}

#[inline]
pub unsafe fn __Cr___holds_alternative_T_1340_a5585<_Types0: Copy, _Types1: Copy, _Types2: Copy, const _Ip: usize>(
    __v: *const __Cr_variant_8a68b<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
                __variant_detail___base_30e35<
                    1,
                    _Types0,
                    _Types1,
                    _Types2,
                    __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                >,
            >,
        >,
    >,
) -> bool {
    __Cr_variant_8a68b::<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
                __variant_detail___base_30e35<
                    1,
                    _Types0,
                    _Types1,
                    _Types2,
                    __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                >,
            >,
        >,
    >::__Cr_index_const_c68d5(__v)
        == _Ip
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __holds_alternative_variant_ede0_ref<const _Ip: usize>(__v: *const variant_ede0) -> bool {
    variant_ede0::__Cr_index_const_8e5e9(__v) == _Ip
}

#[inline]
pub unsafe fn __holds_alternative_variant_i32_pair_Register_ValueKind_ref<const _Ip: usize>(
    __v: variant_i32_pair_Register_ValueKind,
) -> bool {
    __v.__Cr_index_const_d4da8() == _Ip
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __holds_alternative_variant_monostate_usize_0d8c_ref<const _Ip: usize>(
    __v: *const variant_monostate_usize_0d8c,
) -> bool {
    variant_monostate_usize_0d8c::index(__v) == _Ip
}

#[inline]
pub unsafe fn __Cr___holds_alternative_T_1340_febf5<
    _Types0: Copy,
    _Types1: Copy,
    _Types2: Copy,
    T: Copy,
    const _Ip: usize,
>(
    __v: __Cr_variant_8a68b<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___base_30e35<0, _Types0, _Types1, _Types2, T>,
        >,
    >,
) -> bool {
    __v.__Cr_index_const_3a0eb() == _Ip
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __holds_alternative_variant_09ab_ref<const _Ip: usize>(__v: *const variant_09ab) -> bool {
    variant_09ab::index(__v) == _Ip
}

#[inline]
pub unsafe fn __Cr___holds_alternative_T_1340_34c41<
    _Types0: Copy,
    _Types1: Copy,
    _Types2: Copy,
    T: Copy,
    const _Ip: usize,
>(
    __v: *const __Cr_variant_deab1<_Types0, _Types1, _Types2, T>,
) -> bool {
    __Cr_variant_deab1::<_Types0, _Types1, _Types2, T>::index(__v) == _Ip
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __holds_alternative_variant_37e9_ref<const _Ip: usize>(__v: *const variant_37e9) -> bool {
    variant_37e9::__Cr_index_const_791c8(__v) == _Ip
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __holds_alternative_variant_1f78_ref<const _Ip: usize>(__v: *const variant_1f78) -> bool {
    variant_1f78::index(__v) == _Ip
}

#[inline]
pub unsafe fn __Cr___holds_alternative_T_1340_16157<_Types0: Copy, _Types1: Copy, T: Copy, const _Ip: usize>(
    __v: *const __Cr_variant_38731<_Types0, _Types1, T>,
) -> bool {
    __Cr_variant_38731::<_Types0, _Types1, T>::__Cr_index_const_279db(__v) == _Ip
}

#[inline]
pub unsafe fn __holds_alternative_variant_Ok__string_Err__TemporalError_ref<const _Ip: usize>(
    __v: *const variant_Ok__string_Err__TemporalError,
) -> bool {
    variant_Ok__string_Err__TemporalError::__Cr_index_const_79791(__v) == _Ip
}

#[inline]
pub unsafe fn __Cr___holds_alternative_T_1340_53685<T: Copy, U: Copy, V: Copy, const _Ip: usize>(
    __v: *const __Cr_variant_cdab3<T, U, V>,
) -> bool {
    __Cr_variant_cdab3::<T, U, V>::index(__v) == _Ip
}

#[inline]
pub unsafe fn __holds_alternative_variant_HistogramUpdate_4b84_ref<const _Ip: usize>(
    __v: *const variant_HistogramUpdate_4b84,
) -> bool {
    variant_HistogramUpdate_4b84::__Cr_index_const_29be0(__v) == _Ip
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __holds_alternative_variant_NumType_RefType_ref<const _Ip: usize>(
    __v: *const variant_NumType_RefType,
) -> bool {
    variant_NumType_RefType::index(__v) == _Ip
}

#[inline]
pub unsafe fn __Cr___holds_alternative_T_1340_cdc67<T: Copy, _Types3: Copy, const _Ip: usize>(
    __v: __Cr_variant_f03ad<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        _Types3,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, _Types3>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                _Types3,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3>,
            >,
        >,
    >,
) -> bool {
    __v.__Cr_index_const_9b027() == _Ip
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn holds_alternative_variant_monostate_usize_0d8c_ref<const N: usize>(
    __v: *const variant_monostate_usize_0d8c,
) -> bool {
    __holds_alternative_variant_monostate_usize_0d8c_ref::<N>(__v)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn holds_alternative_variant_monostate_0335_ref<const N: usize>(__v: *const variant_monostate_0335) -> bool {
    __Cr___holds_alternative_T_1340_a5585::<monostate, __Cr_vector_Edge_d92ad, vector_ASTNode, N>(__v)
}

#[inline]
pub unsafe fn holds_alternative_monostate_2c3a(__v: variant_monostate_1e5d) -> bool {
    __Cr___holds_alternative_T_1340_febf5::<
        monostate,
        CompareOperationHint,
        BinaryOperationHint,
        __union_0_0_monostate_f731,
        0,
    >(__v)
}

#[inline]
pub unsafe fn __Cr_holds_alternative_T_1345_635a5<_Types0: Copy, _Types1: Copy, T: Copy, const N: usize>(
    __v: *const __Cr_variant_38731<_Types0, _Types1, T>,
) -> bool {
    __Cr___holds_alternative_T_1340_16157::<_Types0, _Types1, T, N>(__v)
}

#[inline]
pub unsafe fn holds_alternative_variant_Ok__string_Err__TemporalError_ref<const N: usize>(
    __v: *const variant_Ok__string_Err__TemporalError,
) -> bool {
    __holds_alternative_variant_Ok__string_Err__TemporalError_ref::<N>(__v)
}

#[inline]
pub unsafe fn __Cr_holds_alternative_T_1345_af379<T: Copy, U: Copy, V: Copy, const N: usize>(
    __v: *const __Cr_variant_cdab3<T, U, V>,
) -> bool {
    __Cr___holds_alternative_T_1340_53685::<T, U, V, N>(__v)
}

#[inline]
pub unsafe fn __Cr_holds_alternative_T_1345_975eb<_Tp: Copy, _Types1: Copy, const N: usize>(
    __v: __Cr_variant_38731<_Tp, _Types1, __variant_detail___union_39f7b<0, _Tp, _Types1, 1, 2>>,
) -> bool {
    __Cr___holds_alternative_T_1340_39689::<_Tp, _Types1, __variant_detail___union_39f7b<0, _Tp, _Types1, 1, 2>, N>(__v)
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_f881f<T: Copy, U: Copy>(
    __v: *const __Cr_variant_38731<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
) -> *const T {
    if !__Cr___holds_alternative_T_1340_39689::<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>, 0>(*__v) {
        if (*__v).__Cr_valueless_by_exception_const_75ea9() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_T_495_36f33::<T, U>(__v)).__value
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___generic_get_T_1350_5877b<T: Copy>(
    __v: *const __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *const ElementOfImplCorpusType {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        0,
    >(__v)
    {
        if __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::__Cr_valueless_by_exception_const_52f93(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_T_495_04ee1::<T>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_1f4bf<T: Copy, U: Copy>(
    __v: *mut __Cr_variant_38731<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
) -> *mut T {
    if !__Cr___holds_alternative_T_1340_39689::<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>, 0>(*__v) {
        if (*__v).__Cr_valueless_by_exception_const_75ea9() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_0c8bd::<T, U>(__v)).__value
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___generic_get_T_1350_b6e99<T: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *mut ElementOfImplCorpusType {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        0,
    >(__v)
    {
        if __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::__Cr_valueless_by_exception_const_52f93(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_6342b::<T>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_5bd73<T: Copy>(
    __v: *mut __Cr_variant_38731<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Ok_<T> {
    if !__Cr___holds_alternative_T_1340_16157::<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        0,
    >(__v)
    {
        if __Cr_variant_38731::<
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >::__Cr_valueless_by_exception_const_2f6cb(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_62f2f::<Ok_<T>, Err_<temporal_rs_TemporalError>>(__v))
        .__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_5c953<T: Copy>(
    __v: *mut __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>,
) -> *mut Ok_<T> {
    if !__Cr___holds_alternative_T_1340_16157::<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_c272f<Ok_<T>>,
        0,
    >(__v)
    {
        if __Cr_variant_38731::<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>::__Cr_valueless_by_exception_const_2f6cb(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_da489::<T>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_3d1b(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut Ok_<string> {
    if !__holds_alternative_variant_Ok__string_Err__TemporalError_ref::<0>(__v) {
        if variant_Ok__string_Err__TemporalError::__Cr_valueless_by_exception_const_8dcfd(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_3418(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_ab90b<T: Copy>(
    __v: *mut __Cr_variant_cdab3<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Ok_<T> {
    if !__Cr___holds_alternative_T_1340_53685::<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        0,
    >(__v)
    {
        if __Cr_variant_cdab3::<
            T,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >::valueless_by_exception(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_7f683::<T>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_13b5(__v: *mut variant_41cd) -> *mut Ok_<unique_ptr_Provider> {
    if !__Cr___holds_alternative_T_1340_53685::<unique_ptr_Provider, monostate, __union_1_0_0054, 0>(__v) {
        if variant_41cd::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_f8b2(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_9003b(__v: *mut variant_WasmValue_PrintSymbol) -> *mut WasmValue {
    if !__Cr___holds_alternative_T_1340_16157::<WasmValue, i32, __union_0_0_WasmValue_PrintSymbol, 0>(__v) {
        if variant_WasmValue_PrintSymbol::__Cr_valueless_by_exception_const_2f6cb(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_0c8bd::<WasmValue, i32>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_160b7<T: Copy, U: Copy, V: Copy>(
    __v: *const __Cr_variant_8a68b<
        T,
        U,
        V,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
            >,
        >,
    >,
) -> *const U {
    if !__Cr___holds_alternative_T_1340_a5585::<T, U, V, 1>(__v) {
        if __Cr_variant_8a68b::<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >::__Cr_valueless_by_exception_const_504b5(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_T_495_944c9::<T, U, V>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_65031<T: Copy, U: Copy>(
    __v: *const __Cr_variant_38731<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
) -> *const U {
    if !__Cr___holds_alternative_T_1340_39689::<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>, 1>(*__v) {
        if (*__v).__Cr_valueless_by_exception_const_75ea9() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_T_495_a7427::<T, U>(__v)).__value
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___generic_get_T_1350_6a9bf<T: Copy>(
    __v: *const __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *const list_ff33 {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        1,
    >(__v)
    {
        if __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::__Cr_valueless_by_exception_const_52f93(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_T_495_43dc7::<T>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_2c8e(__v: *const variant_monostate_1e5d) -> *const CompareOperationHint {
    if !__Cr___holds_alternative_T_1340_febf5::<
        monostate,
        CompareOperationHint,
        BinaryOperationHint,
        __union_0_0_monostate_f731,
        1,
    >(*__v)
    {
        if (*__v).__Cr_valueless_by_exception_const_66445() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_01a8(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_67ce3<T: Copy, U: Copy, V: Copy>(
    __v: *mut __Cr_variant_8a68b<
        T,
        U,
        V,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
            >,
        >,
    >,
) -> *mut U {
    if !__Cr___holds_alternative_T_1340_a5585::<T, U, V, 1>(__v) {
        if __Cr_variant_8a68b::<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >::__Cr_valueless_by_exception_const_504b5(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_92a97::<T, U, V>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_50a6d<T: Copy, U: Copy>(
    __v: *mut __Cr_variant_38731<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>>,
) -> *mut U {
    if !__Cr___holds_alternative_T_1340_39689::<T, U, __variant_detail___union_39f7b<0, T, U, 1, 2>, 1>(*__v) {
        if (*__v).__Cr_valueless_by_exception_const_75ea9() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_c5d53::<T, U>(__v)).__value
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___generic_get_T_1350_30f63<T: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *mut list_ff33 {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        1,
    >(__v)
    {
        if __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::__Cr_valueless_by_exception_const_52f93(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_4a73d::<T>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_4680(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut pair<Register, ValueKind> {
    if !__holds_alternative_variant_i32_pair_Register_ValueKind_ref::<1>(*__v) {
        if (*__v).__Cr_valueless_by_exception_const_f1a41() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_a4c5(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_5eca5<T: Copy>(
    __v: *mut __Cr_variant_38731<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Err_<temporal_rs_TemporalError> {
    if !__Cr___holds_alternative_T_1340_16157::<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        1,
    >(__v)
    {
        if __Cr_variant_38731::<
            Ok_<T>,
            Err_<temporal_rs_TemporalError>,
            __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >::__Cr_valueless_by_exception_const_2f6cb(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_7083d::<Ok_<T>, Err_<temporal_rs_TemporalError>>(__v))
        .__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_d8cdd<T: Copy>(
    __v: *mut __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>,
) -> *mut Err_<temporal_rs_TemporalError> {
    if !__Cr___holds_alternative_T_1340_16157::<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_c272f<Ok_<T>>,
        1,
    >(__v)
    {
        if __Cr_variant_38731::<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>::__Cr_valueless_by_exception_const_2f6cb(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_e2bb9::<T>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_3efa(
    __v: *mut variant_Ok__string_Err__TemporalError,
) -> *mut Err_<temporal_rs_TemporalError> {
    if !__holds_alternative_variant_Ok__string_Err__TemporalError_ref::<1>(__v) {
        if variant_Ok__string_Err__TemporalError::__Cr_valueless_by_exception_const_8dcfd(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_5f59(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_03409<T: Copy>(
    __v: *mut __Cr_variant_cdab3<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Err_<temporal_rs_TemporalError> {
    if !__Cr___holds_alternative_T_1340_53685::<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        1,
    >(__v)
    {
        if __Cr_variant_cdab3::<
            T,
            temporal_rs_TemporalError,
            __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
        >::valueless_by_exception(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_142f7::<T>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_3bb4d<T: Copy, U: Copy>(
    __v: *mut __Cr_variant_8a68b<
        T,
        U,
        *mut U,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_205bf<T, U, *mut U>,
            __variant_detail___base_30e35<
                0,
                T,
                U,
                *mut U,
                __variant_detail___union_7b3af<0, T, U, *mut U, __variant_detail___union_ee079<1, U, *mut U, 2, 3>>,
            >,
        >,
    >,
) -> *mut U {
    if !__Cr___holds_alternative_T_1340_febf5::<
        T,
        U,
        *mut U,
        __variant_detail___union_7b3af<0, T, U, *mut U, __variant_detail___union_ee079<1, U, *mut U, 2, 3>>,
        1,
    >(*__v)
    {
        if (*__v).__Cr_valueless_by_exception_const_66445() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_3717b::<T, U>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_28357<T: Copy, U: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        U,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                U,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
            >,
        >,
    >,
) -> *mut OpIndex {
    if !__Cr___holds_alternative_T_1340_cdc67::<T, U, 1>(*__v) {
        if (*__v).__Cr_valueless_by_exception_const_fc829() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_f3b9b::<T, U>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_9f9c(__v: *mut variant_WasmValue_PrintSymbol) -> *mut MessageTemplate {
    if !__Cr___holds_alternative_T_1340_16157::<WasmValue, MessageTemplate, __union_0_0_WasmValue_PrintSymbol, 1>(__v) {
        if variant_WasmValue_PrintSymbol::__Cr_valueless_by_exception_const_2f6cb(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_c5d53::<WasmValue, MessageTemplate>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_8844b<T: Copy, U: Copy, V: Copy>(
    __v: *const __Cr_variant_8a68b<
        T,
        U,
        V,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
            >,
        >,
    >,
) -> *const V {
    if !__Cr___holds_alternative_T_1340_a5585::<T, U, V, 2>(__v) {
        if __Cr_variant_8a68b::<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >::__Cr_valueless_by_exception_const_504b5(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_T_495_2a18f::<T, U, V>(__v)).__value
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___generic_get_T_1350_1074f<T: Copy>(
    __v: *const __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *const list_tuple_i8 {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        2,
    >(__v)
    {
        if __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::__Cr_valueless_by_exception_const_52f93(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_T_495_397eb::<T>(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_e915(__v: *const variant_monostate_1e5d) -> *const BinaryOperationHint {
    if !__Cr___holds_alternative_T_1340_febf5::<
        monostate,
        CompareOperationHint,
        BinaryOperationHint,
        __union_0_0_monostate_f731,
        2,
    >(*__v)
    {
        if (*__v).__Cr_valueless_by_exception_const_66445() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_58e7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_7277(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_StatsCounterUpdate {
    if !__holds_alternative_variant_HistogramUpdate_4b84_ref::<2>(__v) {
        if variant_HistogramUpdate_4b84::__Cr_valueless_by_exception_const_0530b(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_6700(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_8cd5f<T: Copy, U: Copy, V: Copy>(
    __v: *mut __Cr_variant_8a68b<
        T,
        U,
        V,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<T, U, V>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
            >,
        >,
    >,
) -> *mut V {
    if !__Cr___holds_alternative_T_1340_a5585::<T, U, V, 2>(__v) {
        if __Cr_variant_8a68b::<
            T,
            U,
            V,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_205bf<T, U, V>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_205bf<T, U, V>,
                    __variant_detail___base_30e35<1, T, U, V, __variant_detail___union_5e2bd<0, T, U, V, 1, 2, 3>>,
                >,
            >,
        >::__Cr_valueless_by_exception_const_504b5(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_9e35b::<T, U, V>(__v)).__value
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___generic_get_T_1350_d278f<T: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *mut list_tuple_i8 {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        2,
    >(__v)
    {
        if __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::__Cr_valueless_by_exception_const_52f93(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_dd92f::<T>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_52571<T: Copy, U: Copy>(
    __v: *mut __Cr_variant_8a68b<
        T,
        U,
        *mut U,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_205bf<T, U, *mut U>,
            __variant_detail___base_30e35<
                0,
                T,
                U,
                *mut U,
                __variant_detail___union_7b3af<0, T, U, *mut U, __variant_detail___union_ee079<1, U, *mut U, 2, 3>>,
            >,
        >,
    >,
) -> *mut *mut U {
    if !__Cr___holds_alternative_T_1340_febf5::<
        T,
        U,
        *mut U,
        __variant_detail___union_7b3af<0, T, U, *mut U, __variant_detail___union_ee079<1, U, *mut U, 2, 3>>,
        2,
    >(*__v)
    {
        if (*__v).__Cr_valueless_by_exception_const_66445() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_6cd13::<T, U>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_80de1<T: Copy, U: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        U,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                U,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
            >,
        >,
    >,
) -> *mut *mut OpIndex {
    if !__Cr___holds_alternative_T_1340_cdc67::<T, U, 2>(*__v) {
        if (*__v).__Cr_valueless_by_exception_const_fc829() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_202c3::<T, U>(__v)).__value
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___generic_get_T_1350_e963d<T: Copy>(
    __v: *const __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *const __Cr_vector_a38e9<T, allocator<T>> {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        3,
    >(__v)
    {
        if __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::__Cr_valueless_by_exception_const_52f93(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__access___get_alt_T_495_8d5e7::<T>(__v)).__value
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___generic_get_T_1350_6cafb<T: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *mut __Cr_vector_a38e9<T, allocator<T>> {
    if !__Cr___holds_alternative_T_1340_d75c1::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
        3,
    >(__v)
    {
        if __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::__Cr_valueless_by_exception_const_52f93(__v)
        {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_a3541::<T>(__v)).__value
}

#[inline]
pub unsafe fn __Cr___generic_get_T_1350_5c88d<T: Copy, U: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        U,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                U,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
            >,
        >,
    >,
) -> *mut U {
    if !__Cr___holds_alternative_T_1340_cdc67::<T, U, 3>(*__v) {
        if (*__v).__Cr_valueless_by_exception_const_fc829() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__access___get_alt_T_495_f8b15::<T, U>(__v)).__value
}

#[inline]
pub unsafe fn __Cr_get_T_1362_c3c8f<_Types0: Copy, _Types1: Copy>(
    __v: *mut __Cr_variant_38731<_Types0, _Types1, __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>>,
) -> *mut _Types0 {
    __Cr___generic_get_T_1350_1f4bf::<_Types0, _Types1>(__v)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_get_T_1362_010f7<T: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *mut ElementOfImplCorpusType {
    __Cr___generic_get_T_1350_b6e99::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1362_ea485(__v: *mut variant_WasmValue_PrintSymbol) -> *mut WasmValue {
    __Cr___generic_get_T_1350_9003b(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1362_0bc79<_Types0: Copy, _Types1: Copy, _Types2: Copy>(
    __v: *mut __Cr_variant_8a68b<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
                __variant_detail___base_30e35<
                    1,
                    _Types0,
                    _Types1,
                    _Types2,
                    __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                >,
            >,
        >,
    >,
) -> *mut _Types1 {
    __Cr___generic_get_T_1350_67ce3::<_Types0, _Types1, _Types2>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1362_55f99<_Types0: Copy, _Types1: Copy>(
    __v: *mut __Cr_variant_38731<_Types0, _Types1, __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>>,
) -> *mut _Types1 {
    __Cr___generic_get_T_1350_50a6d::<_Types0, _Types1>(__v)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_get_T_1362_9ed1f<T: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *mut list_ff33 {
    __Cr___generic_get_T_1350_30f63::<T>(__v)
}

#[inline]
pub unsafe fn get_1_i32_pair_Register_ValueKind(
    __v: *mut variant_i32_pair_Register_ValueKind,
) -> *mut pair<Register, ValueKind> {
    __generic_get_1_4680(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1362_ef615<_Types0: Copy, _Types1: Copy>(
    __v: *mut __Cr_variant_8a68b<
        _Types0,
        _Types1,
        *mut _Types1,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_205bf<_Types0, _Types1, *mut _Types1>,
            __variant_detail___base_30e35<
                0,
                _Types0,
                _Types1,
                *mut _Types1,
                __variant_detail___union_7b3af<
                    0,
                    _Types0,
                    _Types1,
                    *mut _Types1,
                    __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                >,
            >,
        >,
    >,
) -> *mut _Types1 {
    __Cr___generic_get_T_1350_3bb4d::<_Types0, _Types1>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1362_7a9d7<T: Copy, _Types3: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        _Types3,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, _Types3>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                _Types3,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3>,
            >,
        >,
    >,
) -> *mut OpIndex {
    __Cr___generic_get_T_1350_28357::<T, _Types3>(__v)
}

#[inline]
pub unsafe fn get_1_WasmValue_MessageTemplate(__v: *mut variant_WasmValue_PrintSymbol) -> *mut MessageTemplate {
    __generic_get_1_9f9c(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1362_c6f39<_Types0: Copy, _Types1: Copy, _Types2: Copy>(
    __v: *mut __Cr_variant_8a68b<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
                __variant_detail___base_30e35<
                    1,
                    _Types0,
                    _Types1,
                    _Types2,
                    __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                >,
            >,
        >,
    >,
) -> *mut _Types2 {
    __Cr___generic_get_T_1350_8cd5f::<_Types0, _Types1, _Types2>(__v)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_get_T_1362_93131<T: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *mut list_tuple_i8 {
    __Cr___generic_get_T_1350_d278f::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1362_67a97<_Types0: Copy, _Types1: Copy>(
    __v: *mut __Cr_variant_8a68b<
        _Types0,
        _Types1,
        *mut _Types1,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_205bf<_Types0, _Types1, *mut _Types1>,
            __variant_detail___base_30e35<
                0,
                _Types0,
                _Types1,
                *mut _Types1,
                __variant_detail___union_7b3af<
                    0,
                    _Types0,
                    _Types1,
                    *mut _Types1,
                    __variant_detail___union_ee079<1, _Types1, *mut _Types1, 2, 3>,
                >,
            >,
        >,
    >,
) -> *mut *mut _Types1 {
    __Cr___generic_get_T_1350_52571::<_Types0, _Types1>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1362_ec1bf<T: Copy, _Types3: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        _Types3,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, _Types3>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                _Types3,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3>,
            >,
        >,
    >,
) -> *mut *mut OpIndex {
    __Cr___generic_get_T_1350_80de1::<T, _Types3>(__v)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_get_T_1362_e5031<T: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *mut __Cr_vector_a38e9<T, allocator<T>> {
    __Cr___generic_get_T_1350_6cafb::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1362_781e7<T: Copy, _Types3: Copy>(
    __v: *mut __Cr_variant_f03ad<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        _Types3,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, _Types3>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                _Types3,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, _Types3>,
            >,
        >,
    >,
) -> *mut _Types3 {
    __Cr___generic_get_T_1350_5c88d::<T, _Types3>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1370_13735<T: Copy>(
    __v: *mut __Cr_variant_38731<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Ok_<T> {
    __Cr___generic_get_T_1350_5bd73::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1370_53115<T: Copy>(
    __v: *mut __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>,
) -> *mut Ok_<T> {
    __Cr___generic_get_T_1350_5c953::<T>(__v)
}

#[inline]
pub unsafe fn get_0_Ok__string_Err__TemporalError(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut Ok_<string> {
    __generic_get_0_3d1b(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1370_6fb87<T: Copy>(
    __v: *mut __Cr_variant_cdab3<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Ok_<T> {
    __Cr___generic_get_T_1350_ab90b::<T>(__v)
}

#[inline]
pub unsafe fn get_0_d106(__v: *mut variant_41cd) -> *mut Ok_<unique_ptr_Provider> { __generic_get_0_13b5(__v) }

#[inline]
pub unsafe fn __Cr_get_T_1370_2a971<T: Copy>(
    __v: *mut __Cr_variant_38731<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Err_<temporal_rs_TemporalError> {
    __Cr___generic_get_T_1350_5eca5::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1370_4761d<T: Copy>(
    __v: *mut __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>,
) -> *mut Err_<temporal_rs_TemporalError> {
    __Cr___generic_get_T_1350_d8cdd::<T>(__v)
}

#[inline]
pub unsafe fn get_1_Ok__string_Err__TemporalError(
    __v: *mut variant_Ok__string_Err__TemporalError,
) -> *mut Err_<temporal_rs_TemporalError> {
    __generic_get_1_3efa(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1370_0a7ad<T: Copy>(
    __v: *mut __Cr_variant_cdab3<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Err_<temporal_rs_TemporalError> {
    __Cr___generic_get_T_1350_03409::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1378_1c6b7<_Types0: Copy, _Types1: Copy>(
    __v: *const __Cr_variant_38731<_Types0, _Types1, __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>>,
) -> *const _Types0 {
    __Cr___generic_get_T_1350_f881f::<_Types0, _Types1>(__v)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_get_T_1378_c24db<T: Copy>(
    __v: *const __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *const ElementOfImplCorpusType {
    __Cr___generic_get_T_1350_5877b::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1378_a4a37<_Types0: Copy, _Types1: Copy, _Types2: Copy>(
    __v: *const __Cr_variant_8a68b<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
                __variant_detail___base_30e35<
                    1,
                    _Types0,
                    _Types1,
                    _Types2,
                    __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                >,
            >,
        >,
    >,
) -> *const _Types1 {
    __Cr___generic_get_T_1350_160b7::<_Types0, _Types1, _Types2>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1378_7ec69<_Types0: Copy, _Types1: Copy>(
    __v: *const __Cr_variant_38731<_Types0, _Types1, __variant_detail___union_39f7b<0, _Types0, _Types1, 1, 2>>,
) -> *const _Types1 {
    __Cr___generic_get_T_1350_65031::<_Types0, _Types1>(__v)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_get_T_1378_45a01<T: Copy>(
    __v: *const __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *const list_ff33 {
    __Cr___generic_get_T_1350_6a9bf::<T>(__v)
}

#[inline]
pub unsafe fn get_1_monostate_fd03(__v: *const variant_monostate_1e5d) -> *const CompareOperationHint {
    __generic_get_1_2c8e(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1378_52a39<_Types0: Copy, _Types1: Copy, _Types2: Copy>(
    __v: *const __Cr_variant_8a68b<
        _Types0,
        _Types1,
        _Types2,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<_Types0, _Types1, _Types2>,
                __variant_detail___base_30e35<
                    1,
                    _Types0,
                    _Types1,
                    _Types2,
                    __variant_detail___union_5e2bd<0, _Types0, _Types1, _Types2, 1, 2, 3>,
                >,
            >,
        >,
    >,
) -> *const _Types2 {
    __Cr___generic_get_T_1350_8844b::<_Types0, _Types1, _Types2>(__v)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_get_T_1378_99c31<T: Copy>(
    __v: *const __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *const list_tuple_i8 {
    __Cr___generic_get_T_1350_1074f::<T>(__v)
}

#[inline]
pub unsafe fn get_2_monostate_a9e1(__v: *const variant_monostate_1e5d) -> *const BinaryOperationHint {
    __generic_get_2_e915(__v)
}

#[inline]
pub unsafe fn get_2_b4cb(__v: *const variant_HistogramUpdate_4b84) -> *const DelayedCounterUpdates_StatsCounterUpdate {
    __generic_get_2_7277(__v)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_get_T_1378_a6db1<T: Copy>(
    __v: *const __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
) -> *const __Cr_vector_a38e9<T, allocator<T>> {
    __Cr___generic_get_T_1350_e963d::<T>(__v)
}

#[inline]
pub unsafe fn get_d1e7(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut pair<Register, ValueKind> {
    get_1_i32_pair_Register_ValueKind(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1393_53ea5<_Types0: Copy, _Tp: Copy>(
    __v: *mut __Cr_variant_38731<_Types0, _Tp, __variant_detail___union_39f7b<0, _Types0, _Tp, 1, 2>>,
) -> *mut _Tp {
    __Cr_get_T_1362_55f99::<_Types0, _Tp>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1393_0fdf7<_Tp: Copy, _Types1: Copy>(
    __v: *mut __Cr_variant_38731<_Tp, _Types1, __variant_detail___union_39f7b<0, _Tp, _Types1, 1, 2>>,
) -> *mut _Tp {
    __Cr_get_T_1362_c3c8f::<_Tp, _Types1>(__v)
}

#[inline]
pub unsafe fn get_MessageTemplate_d18e(__v: *mut variant_WasmValue_PrintSymbol) -> *mut MessageTemplate {
    get_1_WasmValue_MessageTemplate(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1393_641f3(__v: *mut variant_WasmValue_PrintSymbol) -> *mut WasmValue {
    __Cr_get_T_1362_ea485(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1399_764af<T: Copy>(
    __v: *mut __Cr_variant_38731<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Err_<temporal_rs_TemporalError> {
    __Cr_get_T_1370_2a971::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1399_87915<T: Copy>(
    __v: *mut __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>,
) -> *mut Err_<temporal_rs_TemporalError> {
    __Cr_get_T_1370_4761d::<T>(__v)
}

#[inline]
pub unsafe fn get_6e35(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut Err_<temporal_rs_TemporalError> {
    get_1_Ok__string_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1399_0ee07<T: Copy>(
    __v: *mut __Cr_variant_cdab3<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Err_<temporal_rs_TemporalError> {
    __Cr_get_T_1370_0a7ad::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1399_94709<T: Copy>(
    __v: *mut __Cr_variant_38731<
        Ok_<T>,
        Err_<temporal_rs_TemporalError>,
        __variant_detail___union_ee079<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Ok_<T> {
    __Cr_get_T_1370_13735::<T>(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1399_0c8d3<T: Copy>(
    __v: *mut __Cr_variant_38731<Ok_<T>, Err_<temporal_rs_TemporalError>, __variant_detail___union_c272f<Ok_<T>>>,
) -> *mut Ok_<T> {
    __Cr_get_T_1370_53115::<T>(__v)
}

#[inline]
pub unsafe fn get_Ok__string_a23e(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut Ok_<string> {
    get_0_Ok__string_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn __Cr_get_T_1399_38b13<T: Copy>(
    __v: *mut __Cr_variant_cdab3<
        T,
        temporal_rs_TemporalError,
        __variant_detail___union_b582d<0, Ok_<T>, Err_<temporal_rs_TemporalError>, 1, 2>,
    >,
) -> *mut Ok_<T> {
    __Cr_get_T_1370_6fb87::<T>(__v)
}

#[inline]
pub unsafe fn get_b491(__v: *mut variant_41cd) -> *mut Ok_<unique_ptr_Provider> { get_0_d106(__v) }

#[inline]
pub unsafe fn get_c176(__v: *const variant_monostate_1e5d) -> *const BinaryOperationHint { get_2_monostate_a9e1(__v) }

#[inline]
pub unsafe fn get_09a7(__v: *const variant_monostate_1e5d) -> *const CompareOperationHint { get_1_monostate_fd03(__v) }

#[inline]
pub unsafe fn get_d4c6(__v: *const variant_HistogramUpdate_4b84) -> *const DelayedCounterUpdates_StatsCounterUpdate {
    get_2_b4cb(__v)
}

#[inline]
pub unsafe fn __generic_get_if_0_f20d(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_HistogramUpdate {
    if !__v.is_null() && __holds_alternative_variant_HistogramUpdate_4b84_ref::<0>(__v) {
        &raw const (*__access___variant::__get_alt_0_a82c(__v)).__value
    } else {
        std::ptr::null::<DelayedCounterUpdates_HistogramUpdate>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_0_8d96(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut i32 {
    if !__v.is_null() && __holds_alternative_variant_i32_pair_Register_ValueKind_ref::<0>(*__v) {
        &raw mut (*__access___variant::__get_alt_0_87fd(__v)).__value
    } else {
        std::ptr::null_mut::<i32>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_30b3(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_TimedHistogramUpdate {
    if !__v.is_null() && __holds_alternative_variant_HistogramUpdate_4b84_ref::<1>(__v) {
        &raw const (*__access___variant::__get_alt_1_aae7(__v)).__value
    } else {
        std::ptr::null::<DelayedCounterUpdates_TimedHistogramUpdate>()
    }
}

#[inline]
pub unsafe fn get_if_0_i32_pair_Register_ValueKind(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut i32 {
    __generic_get_if_0_8d96(__v)
}

#[inline]
pub unsafe fn get_if_0_fb57(__v: *const variant_HistogramUpdate_4b84) -> *const DelayedCounterUpdates_HistogramUpdate {
    __generic_get_if_0_f20d(__v)
}

#[inline]
pub unsafe fn get_if_1_304f(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_TimedHistogramUpdate {
    __generic_get_if_1_30b3(__v)
}

#[inline]
pub unsafe fn get_if_i32_i32_pair_Register_ValueKind(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut i32 {
    get_if_0_i32_pair_Register_ValueKind(__v)
}

#[inline]
pub unsafe fn get_if_HistogramUpdate_710e(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_HistogramUpdate {
    get_if_0_fb57(__v)
}

#[inline]
pub unsafe fn get_if_530d(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_TimedHistogramUpdate {
    get_if_1_304f(__v)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __convert_to_bool<_Operator> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Operator>,
}

impl __convert_to_bool<__Cr_equal_to_ba65a> {
    #[inline]
    pub unsafe fn call_monostate_ref_monostate_ref(self, __t1: monostate, __t2: monostate) -> bool {
        __Cr_equal_to_ba65a { _empty: 0 }.call_monostate_ref_monostate_ref(__t1, __t2)
    }

    #[inline]
    pub unsafe fn call(self, __t1: u8, __t2: u8) -> bool {
        __Cr_equal_to_ba65a { _empty: 0 }.__Cr_call_T_T_const_311_90f7f(__t1, __t2)
    }
}

#[inline]
pub unsafe fn op_eq_monostate_4c9c(__lhs: *const variant_monostate_1e5d, __rhs: *const variant_monostate_1e5d) -> bool {
    if (*__lhs).__Cr_index_const_3a0eb() != (*__rhs).__Cr_index_const_3a0eb() {
        return false;
    }
    if (*__lhs).__Cr_valueless_by_exception_const_66445() {
        return true;
    }
    __visitation___variant::__visit_value_at_c3aa(
        (*__lhs).__Cr_index_const_3a0eb(),
        &mut __convert_to_bool::<__Cr_equal_to_ba65a> { _empty: 0, _of: std::marker::PhantomData },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn visit_Lambda_1422(__visitor: *mut hash_value_Lambda, __vs: *const variant_monostate_1e5d) -> usize {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = (*__vs).__Cr_index_const_3a0eb();
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_7edd4(
                __visitor,
                (*__access___variant::__get_alt_0_334c(__vs)).__value,
            )
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_ref_T_88_4e449(__visitor, (*__access___variant::__get_alt_1_01a8(__vs)).__value)
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_ref_T_88_4e449(__visitor, (*__access___variant::__get_alt_2_58e7(__vs)).__value)
        }
        _ => {
            match on_1 {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr())
        }
    }
}

#[inline]
pub unsafe fn visit_Lambda_84fe(__visitor: *mut op_shl_Lambda, __vs: *const variant_monostate_1e5d) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = (*__vs).__Cr_index_const_3a0eb();
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_a67e8(
                __visitor,
                (*__access___variant::__get_alt_0_334c(__vs)).__value,
            );
        }
        1 => {
            // New line required
            __invoke_Lambda_CompareOperationHint_ref(__visitor, (*__access___variant::__get_alt_1_01a8(__vs)).__value);
        }
        2 => {
            // New line required
            __invoke_Lambda_BinaryOperationHint_ref(__visitor, (*__access___variant::__get_alt_2_58e7(__vs)).__value);
        }
        _ => {
            match on_1 {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[inline]
pub unsafe fn visit_Lambda_be21(
    __visitor: *mut JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda,
    __vs: *const variant_monostate_1e5d,
) -> bool {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = (*__vs).__Cr_index_const_3a0eb();
    match on_1 {
        0 => {
            // New line required
            __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_768fc(
                __visitor,
                (*__access___variant::__get_alt_0_334c(__vs)).__value,
            )
        }
        1 => {
            // New line required
            __Cr___invoke_Lambda_ref_T_88_c0d25::<{ compare_operation_hint::kNone }>(
                __visitor,
                (*__access___variant::__get_alt_1_01a8(__vs)).__value,
            )
        }
        2 => {
            // New line required
            __Cr___invoke_Lambda_ref_T_88_c0d25::<{ binary_operation_hint::kNone }>(
                __visitor,
                (*__access___variant::__get_alt_2_58e7(__vs)).__value,
            )
        }
        _ => {
            match on_1 {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr())
        }
    }
}
