// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::{FileResult, Harness_Run_Lambda};
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType, DiscoveredApi, EnumList, OptionsBag};
use crate::experimental::redline::corpus::corpus::{RarityState, RarityState_Params};
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
use crate::experimental::redline::engine::fuzzer::{Fuzzer_SignatureInfo, Fuzzer_TargetFlagEntry};
use crate::experimental::redline::fast::ast::Statement;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::wasm_module::WasmSignature;
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__hash_table::__hash_node;
use crate::lib::__memory::allocator::{
    allocator, allocator_2146, allocator_37d1, allocator_5b20, allocator_ae49, allocator_e372, allocator_e982,
};
use crate::lib::__memory::construct_at::{__Cr_construct_at_T_T_35_c5733, __Cr_construct_at_T_T_35_d9053};
use crate::lib::__memory::unique_ptr::{unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_node_2f8d, __tree_node_87f1, __tree_node_string_void_ptr};
use crate::lib::__utility::pair::{
    pair, pair_const_string_Action, pair_const_string_const_string, pair_const_string_map_string_usize,
    pair_const_string_vector_Hit, pair_const_string_view_BindingInfo, pair_const_string_view_i32,
    pair_string_JsonValue,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::__Cr_vector_Statement_ptr_35b77;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_bb6fb, __Cr_tuple_string_view_ref_c4d50,
};
use crate::opaque::{
    __hash_value_type_string_Action, __hash_value_type_string_view_BindingInfo, __value_type_const_string_const_string,
    __value_type_string_map_string_usize, __value_type_string_vector_Hit, __value_type_string_view_i32,
};

// construct_at

#[inline]
pub unsafe fn construct_at_FileResult_FileResult_ptr(__location: *mut FileResult) -> *mut FileResult {
    FileResult::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_Hit_Hit_ptr(__location: *mut Hit, p1: *mut Hit) -> *mut Hit {
    Hit::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_RarityState_RarityState_ptr(
    __location: *mut RarityState,
    params: *const RarityState_Params,
) -> *mut RarityState {
    RarityState::ctor(__location, params);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Rule_Rule_ptr_Rule_ptr_Rule_ref_35_98d33(
    __location: *mut Rule,
    p1: *const Rule,
) -> *mut Rule {
    Rule::local_ctor_Rule_ref_5b682(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Rule_Rule_ptr_Rule_ptr_Rule_ref_35_66752(
    __location: *mut Rule,
    p1: *mut Rule,
) -> *mut Rule {
    Rule::local_ctor_Rule_ref_79449(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_5019(
    __location: *mut AmplifyStrategyInfo,
    p1: *const AmplifyStrategyInfo,
) -> *mut AmplifyStrategyInfo {
    AmplifyStrategyInfo::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_BuiltinGlobal_BuiltinGlobal_ptr(
    __location: *mut BuiltinGlobal,
    p1: *const BuiltinGlobal,
) -> *mut BuiltinGlobal {
    BuiltinGlobal::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_BuiltinType_BuiltinType_ptr(
    __location: *mut BuiltinType,
    p1: *const BuiltinType,
) -> *mut BuiltinType {
    BuiltinType::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_ExploreArg_ExploreArg_ptr_ExploreArg_ptr_ExploreArg_ref_35_7c19c(
    __location: *mut ExploreArg,
    p1: *const ExploreArg,
) -> *mut ExploreArg {
    ExploreArg::redline_ctor_ExploreArg_ref_0c687(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_ExploreArg_ExploreArg_ptr_ExploreArg_ptr_ExploreArg_ref_35_bd8fa(
    __location: *mut ExploreArg,
    p1: *mut ExploreArg,
) -> *mut ExploreArg {
    ExploreArg::redline_ctor_ExploreArg_ref_cf0e3(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_ExploreProbe_ExploreProbe_ptr(
    __location: *mut ExploreProbe,
    p1: *mut ExploreProbe,
) -> *mut ExploreProbe {
    ExploreProbe::ctor_ExploreProbe_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_GenContext_GenContext_ptr(
    __location: *mut GenContext,
    p1: *mut GenContext,
) -> *mut GenContext {
    GenContext::redline_ctor_GenContext_ref_354b0(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_JsonValue_JsonValue_ptr(__location: *mut JsonValue) -> *mut JsonValue {
    JsonValue::ctor(__location);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_JsonValue_JsonValue_ptr_JsonValue_ptr_JsonValue_ref_35_eaf0b(
    __location: *mut JsonValue,
    p1: *const JsonValue,
) -> *mut JsonValue {
    JsonValue::redline_ctor_JsonValue_ref_034e9(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_JsonValue_JsonValue_ptr_JsonValue_ptr_JsonValue_ref_35_dc7f2(
    __location: *mut JsonValue,
    p1: *mut JsonValue,
) -> *mut JsonValue {
    JsonValue::redline_ctor_JsonValue_ref_db0df(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_WasmSignature_WasmSignature_ptr(
    __location: *mut WasmSignature,
    p1: *const WasmSignature,
) -> *mut WasmSignature {
    WasmSignature::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_b981(
    __location: *mut __hash_node<__hash_value_type_string_Action, pair_const_string_Action>,
    __hash: usize,
    __na: allocator_e982,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_Action, pair_const_string_Action> {
    __hash_node::<__hash_value_type_string_Action, pair_const_string_Action>::ctor_22b3(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_a1ae(
    __location: *mut __hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>,
    __hash: usize,
    __na: allocator_5b20,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_string_view_ref_c4d50,
    __args_3: __Cr_tuple_39ed7<*mut BindingInfo>,
) -> *mut __hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo> {
    __hash_node::<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>::ctor_d122(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_9d9c(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
    __na: allocator_2146,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize> {
    __Cr___tree_node_c55ed::<__value_type_string_map_string_usize, pair_const_string_map_string_usize>::ctor_4615(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_b5e8(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __na: allocator_37d1,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_5143(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f596(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
    __na: allocator_e372,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit> {
    __Cr___tree_node_c55ed::<__value_type_string_vector_Hit, pair_const_string_vector_Hit>::ctor_6e4a(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_7686(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
    __na: allocator_ae49,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_string_view_ref_bb6fb,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32> {
    __Cr___tree_node_c55ed::<__value_type_string_view_i32, pair_const_string_view_i32>::ctor_49cc(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_0f61(
    __location: *mut __tree_node_87f1,
    __na: allocator<__tree_node_87f1>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const usize>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_87f1 {
    __tree_node_87f1::ctor_8e0e(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3cf5(
    __location: *mut __tree_node_2f8d,
    __na: allocator<__tree_node_2f8d>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut usize>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_2f8d {
    __tree_node_2f8d::ctor_8c3b(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_a263(
    __location: *mut __tree_node_string_void_ptr,
    __na: allocator<__tree_node_string_void_ptr>,
    __args: basic_string_view<i8, char_traits_i8>,
) -> *mut __tree_node_string_void_ptr {
    __tree_node_string_void_ptr::ctor_8441(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2d73(
    __location: *mut pair_const_string_Action,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_Action {
    pair_const_string_Action::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_47a90(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_b281(
    __location: *mut pair_const_string_map_string_usize,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_map_string_usize {
    pair_const_string_map_string_usize::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_bac97(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3042(
    __location: *mut pair_const_string_const_string,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_ee84e(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_b6e7(
    __location: *mut pair_const_string_vector_Hit,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_vector_Hit {
    pair_const_string_vector_Hit::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_80b83(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_30f5(
    __location: *mut pair<usize, Fuzzer_SignatureInfo>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const usize>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<usize, Fuzzer_SignatureInfo> {
    pair::<usize, Fuzzer_SignatureInfo>::ctor_usize_ref(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_6873(
    __location: *mut pair_string_JsonValue,
    __u1: *mut basic_string<i8>,
    __u2: *mut JsonValue,
) -> *mut pair_string_JsonValue {
    pair_string_JsonValue::ctor_string_JsonValue_0_string_ref(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_35c6(
    __location: *mut pair_string_JsonValue,
    p1: *const pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    pair_string_JsonValue::__Cr_ctor_pair_string_JsonValue_ref_9fda3(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_327c(
    __location: *mut pair_string_JsonValue,
    p1: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    pair_string_JsonValue::__Cr_ctor_pair_string_JsonValue_ref_bed9e(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_8ff6(
    __location: *mut pair_const_string_const_string,
    __u1: *const basic_string<i8>,
    __u2: *mut basic_string<i8>,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::ctor_string_ref_string_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_a927(
    __location: *mut pair_const_string_const_string,
    __u1: *const basic_string<i8>,
    __u2: *mut basic_string<i8>,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_string_ref_string_ref_0_string_ref_string_ref_155_6f193(
        __location, __u1, __u2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1b3c(
    __location: *mut pair_const_string_const_string,
    __u1: *const [i8; 7],
    __u2: *const basic_string<i8>,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_i8_array_ref_string_ref_0_i8_array_ref_string_ref_155_a9099(
        __location, __u1, __u2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_5cca(
    __location: *mut pair_const_string_const_string,
    __u1: *const [i8; 9],
    __u2: *mut basic_string<i8>,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_i8_array_ref_string_ref_0_i8_array_ref_string_ref_155_2ddeb(
        __location, __u1, __u2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_0b86(
    __location: *mut pair_const_string_const_string,
    __u1: *const i8,
    __u2: *mut *const i8,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::ctor_i8_ptr_ref_i8_ptr_ref_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_thread_thread_ptr(__location: *mut thread, __f: *mut Harness_Run_Lambda) -> *mut thread {
    thread::__Cr_ctor_Lambda_0_Lambda_ref_218_cd37b(__location, __f);
    __location
}

#[inline]
pub unsafe fn __construct_at_FileResult_FileResult_ptr(__location: *mut FileResult) -> *mut FileResult {
    construct_at_FileResult_FileResult_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Hit_Hit_Hit_ptr(__location: *mut Hit, __args: *mut Hit) -> *mut Hit {
    construct_at_Hit_Hit_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_RarityState_eea5(
    __location: *mut RarityState,
    __args: *const RarityState_Params,
) -> *mut RarityState {
    construct_at_RarityState_RarityState_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Rule_Rule_ref_Rule_ptr(__location: *mut Rule, __args: *const Rule) -> *mut Rule {
    __Cr_construct_at_Rule_Rule_ptr_Rule_ptr_Rule_ref_35_98d33(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Rule_Rule_Rule_ptr(__location: *mut Rule, __args: *mut Rule) -> *mut Rule {
    __Cr_construct_at_Rule_Rule_ptr_Rule_ptr_Rule_ref_35_66752(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ac54(
    __location: *mut AmplifyStrategyInfo,
    __args: *const AmplifyStrategyInfo,
) -> *mut AmplifyStrategyInfo {
    construct_at_5019(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BuiltinGlobal_89ff(
    __location: *mut BuiltinGlobal,
    __args: *const BuiltinGlobal,
) -> *mut BuiltinGlobal {
    construct_at_BuiltinGlobal_BuiltinGlobal_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BuiltinGlobal_1a31(
    __location: *mut BuiltinGlobal,
    __args: *mut BuiltinGlobal,
) -> *mut BuiltinGlobal {
    __Cr_construct_at_T_T_35_d9053::<BuiltinGlobal>(__location, BuiltinGlobal::new(__args))
}

#[inline]
pub unsafe fn __construct_at_BuiltinType_9c4f(
    __location: *mut BuiltinType,
    __args: *const BuiltinType,
) -> *mut BuiltinType {
    construct_at_BuiltinType_BuiltinType_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BuiltinType_171f(
    __location: *mut BuiltinType,
    __args: *mut BuiltinType,
) -> *mut BuiltinType {
    __Cr_construct_at_T_T_35_d9053::<BuiltinType>(__location, BuiltinType::new(__args))
}

#[inline]
pub unsafe fn __construct_at_DiscoveredApi_3487(
    __location: *mut DiscoveredApi,
    __args: *mut DiscoveredApi,
) -> *mut DiscoveredApi {
    __Cr_construct_at_T_T_35_d9053::<DiscoveredApi>(__location, DiscoveredApi::new_DiscoveredApi_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_EnumList_EnumList_EnumList_ptr(
    __location: *mut EnumList,
    __args: *mut EnumList,
) -> *mut EnumList {
    __Cr_construct_at_T_T_35_d9053::<EnumList>(__location, EnumList::new(__args))
}

#[inline]
pub unsafe fn __construct_at_ExploreArg_5cb9(
    __location: *mut ExploreArg,
    __args: *const ExploreArg,
) -> *mut ExploreArg {
    __Cr_construct_at_ExploreArg_ExploreArg_ptr_ExploreArg_ptr_ExploreArg_ref_35_7c19c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ExploreArg_5367(__location: *mut ExploreArg, __args: *mut ExploreArg) -> *mut ExploreArg {
    __Cr_construct_at_ExploreArg_ExploreArg_ptr_ExploreArg_ptr_ExploreArg_ref_35_bd8fa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ExploreProbe_6bef(
    __location: *mut ExploreProbe,
    __args: *mut ExploreProbe,
) -> *mut ExploreProbe {
    construct_at_ExploreProbe_ExploreProbe_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TargetFlagEntry_47e3(
    __location: *mut Fuzzer_TargetFlagEntry,
    __args: *mut Fuzzer_TargetFlagEntry,
) -> *mut Fuzzer_TargetFlagEntry {
    __Cr_construct_at_T_T_35_d9053::<Fuzzer_TargetFlagEntry>(__location, Fuzzer_TargetFlagEntry::new(__args))
}

#[inline]
pub unsafe fn __construct_at_GenContext_c1c1(__location: *mut GenContext, __args: *mut GenContext) -> *mut GenContext {
    construct_at_GenContext_GenContext_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_JsonValue_fc48(__location: *mut JsonValue, __args: *const JsonValue) -> *mut JsonValue {
    __Cr_construct_at_JsonValue_JsonValue_ptr_JsonValue_ptr_JsonValue_ref_35_eaf0b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_JsonValue_JsonValue_ptr(__location: *mut JsonValue) -> *mut JsonValue {
    construct_at_JsonValue_JsonValue_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_JsonValue_f16f(__location: *mut JsonValue, __args: *mut JsonValue) -> *mut JsonValue {
    __Cr_construct_at_JsonValue_JsonValue_ptr_JsonValue_ptr_JsonValue_ref_35_dc7f2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OptionsBag_f682(__location: *mut OptionsBag, __args: *mut OptionsBag) -> *mut OptionsBag {
    __Cr_construct_at_T_T_35_d9053::<OptionsBag>(__location, OptionsBag::new(__args))
}

#[inline]
pub unsafe fn __construct_at_WasmSignature_0940(
    __location: *mut WasmSignature,
    __args: *const WasmSignature,
) -> *mut WasmSignature {
    construct_at_WasmSignature_WasmSignature_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmSignature_35e7(
    __location: *mut WasmSignature,
    __args: *mut WasmSignature,
) -> *mut WasmSignature {
    __Cr_construct_at_T_T_35_d9053::<WasmSignature>(__location, WasmSignature::new_WasmSignature_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_Binding_Binding_ptr(__location: *mut Binding) -> *mut Binding {
    __Cr_construct_at_T_T_35_d9053::<Binding>(__location, Binding::new())
}

#[inline]
pub unsafe fn __construct_at_Scope_Scope_ptr(__location: *mut Scope) -> *mut Scope {
    __Cr_construct_at_T_T_35_d9053::<Scope>(__location, Scope::new())
}

#[inline]
pub unsafe fn __construct_at_de88(
    __location: *mut __hash_node<__hash_value_type_string_Action, pair_const_string_Action>,
    __args: usize,
    __args_3: allocator_e982,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_Action, pair_const_string_Action> {
    construct_at_b981(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1293(
    __location: *mut __hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>,
    __args: usize,
    __args_3: allocator_5b20,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_view_ref_c4d50,
    __args_6: __Cr_tuple_39ed7<*mut BindingInfo>,
) -> *mut __hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo> {
    construct_at_a1ae(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_3f03(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
    __args: allocator_2146,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize> {
    construct_at_9d9c(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7c7e(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_b5e8(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_ede0(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
    __args: allocator_e372,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit> {
    construct_at_f596(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6b37(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32>,
    __args: allocator_ae49,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_view_ref_bb6fb,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_view_i32, pair_const_string_view_i32> {
    construct_at_7686(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_32ea(
    __location: *mut __tree_node_87f1,
    __args: allocator<__tree_node_87f1>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const usize>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_87f1 {
    construct_at_0f61(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2c8e(
    __location: *mut __tree_node_2f8d,
    __args: allocator<__tree_node_2f8d>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut usize>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_2f8d {
    construct_at_3cf5(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_ae4a(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator<__tree_node_string_void_ptr>,
    __args_3: basic_string_view<i8, char_traits_i8>,
) -> *mut __tree_node_string_void_ptr {
    construct_at_a263(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c262(
    __location: *mut pair_const_string_Action,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_Action {
    construct_at_2d73(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_bb58(
    __location: *mut pair_const_string_map_string_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_map_string_usize {
    construct_at_b281(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_7f60(
    __location: *mut pair_const_string_const_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_const_string {
    construct_at_3042(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b506(
    __location: *mut pair_const_string_vector_Hit,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_vector_Hit {
    construct_at_b6e7(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_840d(
    __location: *mut pair_const_string_view_BindingInfo,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_view_ref_c4d50,
    __args_4: __Cr_tuple_39ed7<*mut BindingInfo>,
) -> *mut pair_const_string_view_BindingInfo {
    __Cr_construct_at_T_T_35_d9053::<pair_const_string_view_BindingInfo>(
        __location,
        pair_const_string_view_BindingInfo::new_string_view_ref_BindingInfo_ref(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_a593(
    __location: *mut pair<usize, Fuzzer_SignatureInfo>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const usize>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<usize, Fuzzer_SignatureInfo> {
    construct_at_30f5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_432f(
    __location: *mut pair_string_JsonValue,
    __args: *const pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    construct_at_35c6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c6eb(
    __location: *mut pair_string_JsonValue,
    __args: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    construct_at_327c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a26b(
    __location: *mut pair_string_JsonValue,
    __args: *mut basic_string<i8>,
    __args_3: *mut JsonValue,
) -> *mut pair_string_JsonValue {
    construct_at_6873(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d6b9(
    __location: *mut pair_const_string_const_string,
    __args: *const [i8; 7],
    __args_3: *const basic_string<i8>,
) -> *mut pair_const_string_const_string {
    construct_at_1b3c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d65b(
    __location: *mut pair_const_string_const_string,
    __args: *const [i8; 9],
    __args_3: *mut basic_string<i8>,
) -> *mut pair_const_string_const_string {
    construct_at_5cca(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0864(
    __location: *mut pair_const_string_const_string,
    __args: *const i8,
    __args_3: *mut *const i8,
) -> *mut pair_const_string_const_string {
    construct_at_0b86(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b5d2(
    __location: *mut pair_const_string_const_string,
    __args: *const basic_string<i8>,
    __args_3: *mut basic_string<i8>,
) -> *mut pair_const_string_const_string {
    construct_at_a927(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2dac(
    __location: *mut pair_const_string_const_string,
    __args: *const basic_string<i8>,
    __args_3: *mut basic_string<i8>,
) -> *mut pair_const_string_const_string {
    construct_at_8ff6(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_view_fecf(
    __location: *mut basic_string_view<i8, char_traits_i8>,
    __args: *const i8,
) -> *mut basic_string_view<i8, char_traits_i8> {
    __Cr_construct_at_T_T_35_d9053::<basic_string_view<i8, char_traits_i8>>(
        __location,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_thread_Lambda_thread_ptr(
    __location: *mut thread,
    __args: *mut Harness_Run_Lambda,
) -> *mut thread {
    construct_at_thread_thread_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_thread_thread_thread_ptr(__location: *mut thread, __args: *mut thread) -> *mut thread {
    __Cr_construct_at_T_T_35_d9053::<thread>(__location, thread::new_thread_ref(__args))
}

#[inline]
pub unsafe fn __construct_at_69cd(
    __location: *mut __Cr_vector_Statement_ptr_35b77,
    __args: *mut __Cr_vector_Statement_ptr_35b77,
) -> *mut __Cr_vector_Statement_ptr_35b77 {
    __Cr_construct_at_T_T_35_c5733::<*mut Statement>(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_FileResult(__loc: *mut FileResult) { FileResult::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Hit(__loc: *mut Hit) { Hit::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_RarityState(__loc: *mut RarityState) { RarityState::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Rule(__loc: *mut Rule) { Rule::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_AmplifyStrategyInfo(__loc: *mut AmplifyStrategyInfo) { AmplifyStrategyInfo::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BuiltinGlobal(__loc: *mut BuiltinGlobal) { BuiltinGlobal::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BuiltinType(__loc: *mut BuiltinType) { BuiltinType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DiscoveredApi(__loc: *mut DiscoveredApi) { DiscoveredApi::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_EnumList(__loc: *mut EnumList) { EnumList::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ExploreArg(__loc: *mut ExploreArg) { ExploreArg::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ExploreProbe(__loc: *mut ExploreProbe) { ExploreProbe::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TargetFlagEntry(__loc: *mut Fuzzer_TargetFlagEntry) { Fuzzer_TargetFlagEntry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_GenContext(__loc: *mut GenContext) { GenContext::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_JsonValue(__loc: *mut JsonValue) { JsonValue::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_OptionsBag(__loc: *mut OptionsBag) { OptionsBag::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_WasmSignature(__loc: *mut WasmSignature) { WasmSignature::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Binding(__loc: *mut Binding) { Binding::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Scope(__loc: *mut Scope) { Scope::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_Action(__loc: *mut pair_const_string_Action) {
    pair_const_string_Action::__Cr_dtor_34bdb(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a3ec(__loc: *mut pair_const_string_map_string_usize) {
    pair_const_string_map_string_usize::__Cr_dtor_a5052(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_vector_Hit(__loc: *mut pair_const_string_vector_Hit) {
    pair_const_string_vector_Hit::__Cr_dtor_a2ff9(__loc);
}

#[inline]
pub unsafe fn __destroy_at_c91a(__loc: *mut pair_const_string_view_BindingInfo) {
    pair_const_string_view_BindingInfo::__Cr_dtor_705e9(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_usize_SignatureInfo(__loc: *mut pair<usize, Fuzzer_SignatureInfo>) {
    pair::<usize, Fuzzer_SignatureInfo>::__Cr_dtor_85bb3(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_string_JsonValue(__loc: *mut pair_string_JsonValue) {
    pair_string_JsonValue::__Cr_dtor_c2212(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Generator(__loc: *mut unique_ptr_Generator) {
    unique_ptr_Generator::__Cr_dtor_39876(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Mutator(__loc: *mut unique_ptr_Mutator) {
    unique_ptr_Mutator::__Cr_dtor_e50bf(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Reducer(__loc: *mut unique_ptr_Reducer) {
    unique_ptr_Reducer::__Cr_dtor_2c657(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Worker(__loc: *mut unique_ptr_Worker) {
    unique_ptr_Worker::__Cr_dtor_3e2e4(__loc);
}
