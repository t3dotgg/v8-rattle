// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::{FileResult, Harness_Run_Lambda};
use crate::experimental::redline::copies::lib::__memory::construct_at::{
    __construct_at_0864, __construct_at_2dac, __construct_at_432f, __construct_at_69cd, __construct_at_7f60,
    __construct_at_840d, __construct_at_Binding_Binding_ptr, __construct_at_BuiltinGlobal_1a31,
    __construct_at_BuiltinGlobal_89ff, __construct_at_BuiltinType_171f, __construct_at_BuiltinType_9c4f,
    __construct_at_DiscoveredApi_3487, __construct_at_EnumList_EnumList_EnumList_ptr, __construct_at_ExploreArg_5367,
    __construct_at_ExploreArg_5cb9, __construct_at_ExploreProbe_6bef, __construct_at_FileResult_FileResult_ptr,
    __construct_at_GenContext_c1c1, __construct_at_Hit_Hit_Hit_ptr, __construct_at_JsonValue_JsonValue_ptr,
    __construct_at_JsonValue_f16f, __construct_at_JsonValue_fc48, __construct_at_OptionsBag_f682,
    __construct_at_RarityState_eea5, __construct_at_Rule_Rule_Rule_ptr, __construct_at_Rule_Rule_ref_Rule_ptr,
    __construct_at_Scope_Scope_ptr, __construct_at_TargetFlagEntry_47e3, __construct_at_WasmSignature_0940,
    __construct_at_WasmSignature_35e7, __construct_at_a26b, __construct_at_a593, __construct_at_ac54,
    __construct_at_b506, __construct_at_b5d2, __construct_at_bb58, __construct_at_c262, __construct_at_c6eb,
    __construct_at_d65b, __construct_at_d6b9, __construct_at_string_view_fecf, __construct_at_thread_Lambda_thread_ptr,
    __construct_at_thread_thread_thread_ptr, __destroy_at_AmplifyStrategyInfo, __destroy_at_Binding,
    __destroy_at_BuiltinGlobal, __destroy_at_BuiltinType, __destroy_at_DiscoveredApi, __destroy_at_EnumList,
    __destroy_at_ExploreArg, __destroy_at_ExploreProbe, __destroy_at_FileResult, __destroy_at_GenContext,
    __destroy_at_Hit, __destroy_at_JsonValue, __destroy_at_OptionsBag, __destroy_at_RarityState, __destroy_at_Rule,
    __destroy_at_Scope, __destroy_at_TargetFlagEntry, __destroy_at_WasmSignature, __destroy_at_a3ec, __destroy_at_c91a,
    __destroy_at_pair_const_string_Action, __destroy_at_pair_const_string_vector_Hit,
    __destroy_at_pair_const_usize_SignatureInfo, __destroy_at_pair_string_JsonValue, __destroy_at_unique_ptr_Generator,
    __destroy_at_unique_ptr_Mutator, __destroy_at_unique_ptr_Reducer, __destroy_at_unique_ptr_Worker,
};
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType, DiscoveredApi, EnumList, OptionsBag};
use crate::experimental::redline::corpus::corpus::{RarityState, RarityState_Params};
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
use crate::experimental::redline::engine::fuzzer::{Fuzzer_SignatureInfo, Fuzzer_TargetFlagEntry};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::wasm_module::WasmSignature;
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__memory::allocator::{
    allocator, allocator_2146, allocator_37d1, allocator_5b20, allocator_e372, allocator_e982, allocator_string_view,
};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::{unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::__tree::__tree_node_87f1;
use crate::lib::__utility::pair::{
    pair, pair_const_string_Action, pair_const_string_const_string, pair_const_string_map_string_usize,
    pair_const_string_vector_Hit, pair_const_string_view_BindingInfo, pair_string_JsonValue,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::__Cr_vector_Statement_ptr_35b77;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50};

impl allocator_traits<allocator<FileResult>> {
    #[inline]
    pub unsafe fn construct_FileResult_0(p1: allocator<FileResult>, __p: *mut FileResult) {
        __construct_at_FileResult_FileResult_ptr(__p);
    }

    #[inline]
    pub unsafe fn destroy_FileResult_0(p1: allocator<FileResult>, __p: *mut FileResult) {
        __destroy_at_FileResult(__p);
    }
}

impl allocator_traits<allocator<Hit>> {
    #[inline]
    pub unsafe fn construct_Hit_Hit_0(p1: allocator<Hit>, __p: *mut Hit, __args: *mut Hit) {
        __construct_at_Hit_Hit_Hit_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Hit_0(p1: allocator<Hit>, __p: *mut Hit) { __destroy_at_Hit(__p); }
}

impl allocator_traits<allocator<RarityState>> {
    #[inline]
    pub unsafe fn construct_RarityState_Params_ref_0(
        p1: allocator<RarityState>,
        __p: *mut RarityState,
        __args: *const RarityState_Params,
    ) {
        __construct_at_RarityState_eea5(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_RarityState_0(p1: allocator<RarityState>, __p: *mut RarityState) {
        __destroy_at_RarityState(__p);
    }
}

impl allocator_traits<allocator<Rule>> {
    #[inline]
    pub unsafe fn construct_Rule_Rule_ref_0(p1: allocator<Rule>, __p: *mut Rule, __args: *const Rule) {
        __construct_at_Rule_Rule_ref_Rule_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Rule_Rule_0(p1: allocator<Rule>, __p: *mut Rule, __args: *mut Rule) {
        __construct_at_Rule_Rule_Rule_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Rule_0(p1: allocator<Rule>, __p: *mut Rule) { __destroy_at_Rule(__p); }
}

impl allocator_traits<allocator<AmplifyStrategyInfo>> {
    #[inline]
    pub unsafe fn construct_05dc(
        p1: allocator<AmplifyStrategyInfo>,
        __p: *mut AmplifyStrategyInfo,
        __args: *const AmplifyStrategyInfo,
    ) {
        __construct_at_ac54(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_AmplifyStrategyInfo_0(p1: allocator<AmplifyStrategyInfo>, __p: *mut AmplifyStrategyInfo) {
        __destroy_at_AmplifyStrategyInfo(__p);
    }
}

impl allocator_traits<allocator<BuiltinGlobal>> {
    #[inline]
    pub unsafe fn construct_BuiltinGlobal_a1db(
        p1: allocator<BuiltinGlobal>,
        __p: *mut BuiltinGlobal,
        __args: *const BuiltinGlobal,
    ) {
        __construct_at_BuiltinGlobal_89ff(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_BuiltinGlobal_BuiltinGlobal_0(
        p1: allocator<BuiltinGlobal>,
        __p: *mut BuiltinGlobal,
        __args: *mut BuiltinGlobal,
    ) {
        __construct_at_BuiltinGlobal_1a31(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_BuiltinGlobal_0(p1: allocator<BuiltinGlobal>, __p: *mut BuiltinGlobal) {
        __destroy_at_BuiltinGlobal(__p);
    }
}

impl allocator_traits<allocator<BuiltinType>> {
    #[inline]
    pub unsafe fn construct_BuiltinType_BuiltinType_ref_0(
        p1: allocator<BuiltinType>,
        __p: *mut BuiltinType,
        __args: *const BuiltinType,
    ) {
        __construct_at_BuiltinType_9c4f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_BuiltinType_BuiltinType_0(
        p1: allocator<BuiltinType>,
        __p: *mut BuiltinType,
        __args: *mut BuiltinType,
    ) {
        __construct_at_BuiltinType_171f(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_BuiltinType_0(p1: allocator<BuiltinType>, __p: *mut BuiltinType) {
        __destroy_at_BuiltinType(__p);
    }
}

impl allocator_traits<allocator<DiscoveredApi>> {
    #[inline]
    pub unsafe fn construct_DiscoveredApi_DiscoveredApi_0(
        p1: allocator<DiscoveredApi>,
        __p: *mut DiscoveredApi,
        __args: *mut DiscoveredApi,
    ) {
        __construct_at_DiscoveredApi_3487(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_DiscoveredApi_0(p1: allocator<DiscoveredApi>, __p: *mut DiscoveredApi) {
        __destroy_at_DiscoveredApi(__p);
    }
}

impl allocator_traits<allocator<EnumList>> {
    #[inline]
    pub unsafe fn construct_EnumList_EnumList_0(p1: allocator<EnumList>, __p: *mut EnumList, __args: *mut EnumList) {
        __construct_at_EnumList_EnumList_EnumList_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_EnumList_0(p1: allocator<EnumList>, __p: *mut EnumList) { __destroy_at_EnumList(__p); }
}

impl allocator_traits<allocator<ExploreArg>> {
    #[inline]
    pub unsafe fn construct_ExploreArg_ExploreArg_ref_0(
        p1: allocator<ExploreArg>,
        __p: *mut ExploreArg,
        __args: *const ExploreArg,
    ) {
        __construct_at_ExploreArg_5cb9(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ExploreArg_ExploreArg_0(
        p1: allocator<ExploreArg>,
        __p: *mut ExploreArg,
        __args: *mut ExploreArg,
    ) {
        __construct_at_ExploreArg_5367(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ExploreArg_0(p1: allocator<ExploreArg>, __p: *mut ExploreArg) {
        __destroy_at_ExploreArg(__p);
    }
}

impl allocator_traits<allocator<ExploreProbe>> {
    #[inline]
    pub unsafe fn construct_ExploreProbe_ExploreProbe_0(
        p1: allocator<ExploreProbe>,
        __p: *mut ExploreProbe,
        __args: *mut ExploreProbe,
    ) {
        __construct_at_ExploreProbe_6bef(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ExploreProbe_0(p1: allocator<ExploreProbe>, __p: *mut ExploreProbe) {
        __destroy_at_ExploreProbe(__p);
    }
}

impl allocator_traits<allocator<Fuzzer_TargetFlagEntry>> {
    #[inline]
    pub unsafe fn construct_TargetFlagEntry_e58d(
        p1: allocator<Fuzzer_TargetFlagEntry>,
        __p: *mut Fuzzer_TargetFlagEntry,
        __args: *mut Fuzzer_TargetFlagEntry,
    ) {
        __construct_at_TargetFlagEntry_47e3(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_TargetFlagEntry_0(p1: allocator<Fuzzer_TargetFlagEntry>, __p: *mut Fuzzer_TargetFlagEntry) {
        __destroy_at_TargetFlagEntry(__p);
    }
}

impl allocator_traits<allocator<GenContext>> {
    #[inline]
    pub unsafe fn construct_GenContext_GenContext_0(
        p1: allocator<GenContext>,
        __p: *mut GenContext,
        __args: *mut GenContext,
    ) {
        __construct_at_GenContext_c1c1(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_GenContext_0(p1: allocator<GenContext>, __p: *mut GenContext) {
        __destroy_at_GenContext(__p);
    }
}

impl allocator_traits<allocator<JsonValue>> {
    #[inline]
    pub unsafe fn construct_JsonValue_0(p1: allocator<JsonValue>, __p: *mut JsonValue) {
        __construct_at_JsonValue_JsonValue_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_JsonValue_JsonValue_ref_0(
        p1: allocator<JsonValue>,
        __p: *mut JsonValue,
        __args: *const JsonValue,
    ) {
        __construct_at_JsonValue_fc48(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_JsonValue_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_JsonValue_f92fd(
        p1: allocator<JsonValue>,
        __p: *mut JsonValue,
        __args: *mut JsonValue,
    ) {
        __construct_at_JsonValue_f16f(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_372_4b006(
        p1: allocator<JsonValue>,
        __p: *mut JsonValue,
    ) {
        __destroy_at_JsonValue(__p);
    }
}

impl allocator_traits<allocator<OptionsBag>> {
    #[inline]
    pub unsafe fn construct_OptionsBag_OptionsBag_0(
        p1: allocator<OptionsBag>,
        __p: *mut OptionsBag,
        __args: *mut OptionsBag,
    ) {
        __construct_at_OptionsBag_f682(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_OptionsBag_0(p1: allocator<OptionsBag>, __p: *mut OptionsBag) {
        __destroy_at_OptionsBag(__p);
    }
}

impl allocator_traits<allocator<WasmSignature>> {
    #[inline]
    pub unsafe fn construct_WasmSignature_70bd(
        p1: allocator<WasmSignature>,
        __p: *mut WasmSignature,
        __args: *const WasmSignature,
    ) {
        __construct_at_WasmSignature_0940(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_WasmSignature_WasmSignature_0(
        p1: allocator<WasmSignature>,
        __p: *mut WasmSignature,
        __args: *mut WasmSignature,
    ) {
        __construct_at_WasmSignature_35e7(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_WasmSignature_0(p1: allocator<WasmSignature>, __p: *mut WasmSignature) {
        __destroy_at_WasmSignature(__p);
    }
}

impl allocator_traits<allocator<Binding>> {
    #[inline]
    pub unsafe fn construct_Binding_0(p1: allocator<Binding>, __p: *mut Binding) {
        __construct_at_Binding_Binding_ptr(__p);
    }

    #[inline]
    pub unsafe fn destroy_Binding_0(p1: allocator<Binding>, __p: *mut Binding) { __destroy_at_Binding(__p); }
}

impl allocator_traits<allocator<Scope>> {
    #[inline]
    pub unsafe fn construct_Scope_0(p1: allocator<Scope>, __p: *mut Scope) { __construct_at_Scope_Scope_ptr(__p); }

    #[inline]
    pub unsafe fn destroy_Scope_0(p1: allocator<Scope>, __p: *mut Scope) { __destroy_at_Scope(__p); }
}

impl allocator_traits<allocator_e982> {
    #[inline]
    pub unsafe fn construct_ef43(
        p1: allocator_e982,
        __p: *mut pair_const_string_Action,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_c262(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_Action_0(p1: allocator_e982, __p: *mut pair_const_string_Action) {
        __destroy_at_pair_const_string_Action(__p);
    }
}

impl allocator_traits<allocator_5b20> {
    #[inline]
    pub unsafe fn construct_9733(
        p1: allocator_5b20,
        __p: *mut pair_const_string_view_BindingInfo,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_view_ref_c4d50,
        __args_5: __Cr_tuple_39ed7<*mut BindingInfo>,
    ) {
        __construct_at_840d(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_82ee(p1: allocator_5b20, __p: *mut pair_const_string_view_BindingInfo) {
        __destroy_at_c91a(__p);
    }
}

impl allocator_traits<allocator_2146> {
    #[inline]
    pub unsafe fn construct_bc3f(
        p1: allocator_2146,
        __p: *mut pair_const_string_map_string_usize,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_bb58(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_695d(p1: allocator_2146, __p: *mut pair_const_string_map_string_usize) {
        __destroy_at_a3ec(__p);
    }
}

impl allocator_traits<allocator_37d1> {
    #[inline]
    pub unsafe fn construct_5495(
        p1: allocator_37d1,
        __p: *mut pair_const_string_const_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_7f60(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_e372> {
    #[inline]
    pub unsafe fn construct_308c(
        p1: allocator_e372,
        __p: *mut pair_const_string_vector_Hit,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_b506(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_vector_Hit_0(p1: allocator_e372, __p: *mut pair_const_string_vector_Hit) {
        __destroy_at_pair_const_string_vector_Hit(__p);
    }
}

impl allocator_traits<allocator<__tree_node_87f1>> {
    #[inline]
    pub unsafe fn construct_b06a(
        p1: allocator<__tree_node_87f1>,
        __p: *mut pair<usize, Fuzzer_SignatureInfo>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const usize>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_a593(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_usize_SignatureInfo_0(
        p1: allocator<__tree_node_87f1>,
        __p: *mut pair<usize, Fuzzer_SignatureInfo>,
    ) {
        __destroy_at_pair_const_usize_SignatureInfo(__p);
    }
}

impl allocator_traits<allocator<pair_string_JsonValue>> {
    #[inline]
    pub unsafe fn construct_429a(
        p1: allocator<pair_string_JsonValue>,
        __p: *mut pair_string_JsonValue,
        __args: *const pair_string_JsonValue,
    ) {
        __construct_at_432f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_4761(
        p1: allocator<pair_string_JsonValue>,
        __p: *mut pair_string_JsonValue,
        __args: *mut pair_string_JsonValue,
    ) {
        __construct_at_c6eb(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_1e53(
        p1: allocator<pair_string_JsonValue>,
        __p: *mut pair_string_JsonValue,
        __args: *mut basic_string<i8>,
        __args_4: *mut JsonValue,
    ) {
        __construct_at_a26b(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_pair_string_JsonValue_0(
        p1: allocator<pair_string_JsonValue>,
        __p: *mut pair_string_JsonValue,
    ) {
        __destroy_at_pair_string_JsonValue(__p);
    }
}

impl allocator_traits<allocator<pair_const_string_const_string>> {
    #[inline]
    pub unsafe fn construct_478f(
        p1: allocator<pair_const_string_const_string>,
        __p: *mut pair_const_string_const_string,
        __args: *const [i8; 7],
        __args_4: *const basic_string<i8>,
    ) {
        __construct_at_d6b9(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_81fb(
        p1: allocator<pair_const_string_const_string>,
        __p: *mut pair_const_string_const_string,
        __args: *const [i8; 9],
        __args_4: *mut basic_string<i8>,
    ) {
        __construct_at_d65b(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_bf7b(
        p1: allocator<pair_const_string_const_string>,
        __p: *mut pair_const_string_const_string,
        __args: *const i8,
        __args_4: *mut *const i8,
    ) {
        __construct_at_0864(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_5d00(
        p1: allocator<pair_const_string_const_string>,
        __p: *mut pair_const_string_const_string,
        __args: *const basic_string<i8>,
        __args_4: *mut basic_string<i8>,
    ) {
        __construct_at_b5d2(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_9085(
        p1: allocator<pair_const_string_const_string>,
        __p: *mut pair_const_string_const_string,
        __args: *const basic_string<i8>,
        __args_4: *mut basic_string<i8>,
    ) {
        __construct_at_2dac(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator_string_view> {
    #[inline]
    pub unsafe fn construct_string_view_i8_ptr_ref_0(
        p1: allocator_string_view,
        __p: *mut basic_string_view<i8, char_traits_i8>,
        __args: *const i8,
    ) {
        __construct_at_string_view_fecf(__p, __args);
    }
}

impl allocator_traits<allocator<thread>> {
    #[inline]
    pub unsafe fn construct_thread_Lambda_0(p1: allocator<thread>, __p: *mut thread, __args: *mut Harness_Run_Lambda) {
        __construct_at_thread_Lambda_thread_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_thread_thread_0(p1: allocator<thread>, __p: *mut thread, __args: *mut thread) {
        __construct_at_thread_thread_thread_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_vector_Statement_ptr_35b77>> {
    #[inline]
    pub unsafe fn construct_5d48(
        p1: allocator<__Cr_vector_Statement_ptr_35b77>,
        __p: *mut __Cr_vector_Statement_ptr_35b77,
        __args: *mut __Cr_vector_Statement_ptr_35b77,
    ) {
        __construct_at_69cd(__p, __args);
    }
}

impl allocator_traits<allocator<unique_ptr_Generator>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Generator_0(p1: allocator<unique_ptr_Generator>, __p: *mut unique_ptr_Generator) {
        __destroy_at_unique_ptr_Generator(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Mutator>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Mutator_0(p1: allocator<unique_ptr_Mutator>, __p: *mut unique_ptr_Mutator) {
        __destroy_at_unique_ptr_Mutator(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Reducer>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Reducer_0(p1: allocator<unique_ptr_Reducer>, __p: *mut unique_ptr_Reducer) {
        __destroy_at_unique_ptr_Reducer(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Worker>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Worker_0(p1: allocator<unique_ptr_Worker>, __p: *mut unique_ptr_Worker) {
        __destroy_at_unique_ptr_Worker(__p);
    }
}
