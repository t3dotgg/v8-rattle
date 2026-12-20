//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::roundtrip_command::FileResult;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_node_2135, __hash_node_5706, __hash_node_Statement_ptr_void_ptr, __hash_node_b13c, __hash_node_base_022f,
    __hash_node_base_04d4, __hash_node_base_7f0f, __hash_node_base_95dd, __hash_node_base_b30a, __hash_node_base_da79,
    __hash_node_bf56, __hash_node_const_Identifier_ptr_void_ptr,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::{
    ProgramPtr, __shared_ptr_emplace_RarityState_a663, __shared_ptr_pointer_Program_ptr_214f,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker,
};
use crate::experimental::redline::copies::lib::__tree::{
    __tree_node_2050, __tree_node_2f8d, __tree_node_39d4, __tree_node_3dba, __tree_node_87f1, __tree_node_a8e6,
    __tree_node_baff, __tree_node_f73e,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_Slot_Statement_ptr, pair_d135, pair_string_JsonValue, pair_string_view_Expression_ptr, pair_string_view_bool,
    pair_string_view_i32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_ArgSpec, vector_Expression_ptr, vector_Statement_ptr,
};
use crate::experimental::redline::core_::builder::{
    Builder_MemberSlot, Builder_Slot, JsType, KnownKey, PrivateName, Variable,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, NativeFunction, OptionKey, OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::exec::coverage::{CoverageMap_Region, CoverageMap_WatchRun};
use crate::experimental::redline::fast::arena::{Arena_Destructor, Arena_Segment};
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::fast::parser::Parser_FunctionState;
use crate::experimental::redline::fast::printer::NodeSpan;
use crate::experimental::redline::fast::scope::{
    Binding, Scope, ScopeBuilder_AnnexBFunction, ScopeBuilder_PendingReference,
};
use crate::experimental::redline::generators::api_generators::{ApiGenerator, HostObject, Param};
use crate::experimental::redline::generators::codegen::CodeGen_BooleanMethodCall_Candidate;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{GenReturnOverride_Accessor, GenReturnOverride_Receiver};
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::experimental::redline::generators::values_generators::ViewInfo;
use crate::experimental::redline::generators::wasm_module::{WasmBuilder_Global, WasmSignature, WasmType};
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifier_Slot, Reducer};
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__utility::element_count::__element_count;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::src::copies::lib::__hash_table::{__hash_node_425e, __hash_node_base_8948};
use crate::src::copies::lib::__utility::pair::pair_string_view_string_view;

#[inline]
pub unsafe fn __libcpp_allocate_Accessor(__n: __element_count, __align: usize) -> *mut GenReturnOverride_Accessor {
    let size: usize = __n.wrapping_mul(size_of::<GenReturnOverride_Accessor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GenReturnOverride_Accessor;
    }
    rt::operator_new(size) as *mut GenReturnOverride_Accessor
}

#[inline]
pub unsafe fn __libcpp_allocate_Candidate(
    __n: __element_count,
    __align: usize,
) -> *mut CodeGen_BooleanMethodCall_Candidate {
    let size: usize = __n.wrapping_mul(size_of::<CodeGen_BooleanMethodCall_Candidate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CodeGen_BooleanMethodCall_Candidate;
    }
    rt::operator_new(size) as *mut CodeGen_BooleanMethodCall_Candidate
}

#[inline]
pub unsafe fn __libcpp_allocate_Receiver(__n: __element_count, __align: usize) -> *mut GenReturnOverride_Receiver {
    let size: usize = __n.wrapping_mul(size_of::<GenReturnOverride_Receiver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GenReturnOverride_Receiver;
    }
    rt::operator_new(size) as *mut GenReturnOverride_Receiver
}

#[inline]
pub unsafe fn __libcpp_allocate_const_ViewInfo_ptr(__n: __element_count, __align: usize) -> *mut *const ViewInfo {
    let size: usize = __n.wrapping_mul(size_of::<*const ViewInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const ViewInfo;
    }
    rt::operator_new(size) as *mut *const ViewInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_const_BuiltinGlobal_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const BuiltinGlobal {
    let size: usize = __n.wrapping_mul(size_of::<*const BuiltinGlobal>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const BuiltinGlobal;
    }
    rt::operator_new(size) as *mut *const BuiltinGlobal
}

#[inline]
pub unsafe fn __libcpp_allocate_const_Component_ptr(__n: __element_count, __align: usize) -> *mut *const Component {
    let size: usize = __n.wrapping_mul(size_of::<*const Component>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const Component;
    }
    rt::operator_new(size) as *mut *const Component
}

#[inline]
pub unsafe fn __libcpp_allocate_const_KnownKey_ptr(__n: __element_count, __align: usize) -> *mut *const KnownKey {
    let size: usize = __n.wrapping_mul(size_of::<*const KnownKey>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const KnownKey;
    }
    rt::operator_new(size) as *mut *const KnownKey
}

#[inline]
pub unsafe fn __libcpp_allocate_const_PrivateName_ptr(__n: __element_count, __align: usize) -> *mut *const PrivateName {
    let size: usize = __n.wrapping_mul(size_of::<*const PrivateName>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const PrivateName;
    }
    rt::operator_new(size) as *mut *const PrivateName
}

#[inline]
pub unsafe fn __libcpp_allocate_const_Program_ptr(__n: __element_count, __align: usize) -> *mut *const Program {
    let size: usize = __n.wrapping_mul(size_of::<*const Program>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const Program;
    }
    rt::operator_new(size) as *mut *const Program
}

#[inline]
pub unsafe fn __libcpp_allocate_const_Tunable_ptr(__n: __element_count, __align: usize) -> *mut *const Tunable {
    let size: usize = __n.wrapping_mul(size_of::<*const Tunable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const Tunable;
    }
    rt::operator_new(size) as *mut *const Tunable
}

#[inline]
pub unsafe fn __libcpp_allocate_const_Variable_ptr(__n: __element_count, __align: usize) -> *mut *const Variable {
    let size: usize = __n.wrapping_mul(size_of::<*const Variable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const Variable;
    }
    rt::operator_new(size) as *mut *const Variable
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Slot___element_count_usize_35_751dc(
    __n: __element_count,
    __align: usize,
) -> *mut ExpressionSimplifier_Slot {
    let size: usize = __n.wrapping_mul(size_of::<ExpressionSimplifier_Slot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ExpressionSimplifier_Slot;
    }
    rt::operator_new(size) as *mut ExpressionSimplifier_Slot
}

#[inline]
pub unsafe fn __libcpp_allocate_FakeComponent_ptr(__n: __element_count, __align: usize) -> *mut *mut FakeComponent {
    let size: usize = __n.wrapping_mul(size_of::<*mut FakeComponent>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut FakeComponent;
    }
    rt::operator_new(size) as *mut *mut FakeComponent
}

#[inline]
pub unsafe fn __libcpp_allocate_FileResult(__n: __element_count, __align: usize) -> *mut FileResult {
    let size: usize = __n.wrapping_mul(size_of::<FileResult>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut FileResult;
    }
    rt::operator_new(size) as *mut FileResult
}

#[inline]
pub unsafe fn __libcpp_allocate_Hit(__n: __element_count, __align: usize) -> *mut Hit {
    let size: usize = __n.wrapping_mul(size_of::<Hit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Hit;
    }
    rt::operator_new(size) as *mut Hit
}

#[inline]
pub unsafe fn __libcpp_allocate_HostObject(__n: __element_count, __align: usize) -> *mut HostObject {
    let size: usize = __n.wrapping_mul(size_of::<HostObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut HostObject;
    }
    rt::operator_new(size) as *mut HostObject
}

#[inline]
pub unsafe fn __libcpp_allocate_Param(__n: __element_count, __align: usize) -> *mut Param {
    let size: usize = __n.wrapping_mul(size_of::<Param>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Param;
    }
    rt::operator_new(size) as *mut Param
}

#[inline]
pub unsafe fn __libcpp_allocate_Entry(__n: __element_count, __align: usize) -> *mut RarityState_Entry {
    let size: usize = __n.wrapping_mul(size_of::<RarityState_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RarityState_Entry;
    }
    rt::operator_new(size) as *mut RarityState_Entry
}

#[inline]
pub unsafe fn __libcpp_allocate_Rule(__n: __element_count, __align: usize) -> *mut Rule {
    let size: usize = __n.wrapping_mul(size_of::<Rule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Rule;
    }
    rt::operator_new(size) as *mut Rule
}

#[inline]
pub unsafe fn __libcpp_allocate_ViewInfo(__n: __element_count, __align: usize) -> *mut ViewInfo {
    let size: usize = __n.wrapping_mul(size_of::<ViewInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ViewInfo;
    }
    rt::operator_new(size) as *mut ViewInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_Global(__n: __element_count, __align: usize) -> *mut WasmBuilder_Global {
    let size: usize = __n.wrapping_mul(size_of::<WasmBuilder_Global>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmBuilder_Global;
    }
    rt::operator_new(size) as *mut WasmBuilder_Global
}

#[inline]
pub unsafe fn __libcpp_allocate_AmplifyStrategyInfo(__n: __element_count, __align: usize) -> *mut AmplifyStrategyInfo {
    let size: usize = __n.wrapping_mul(size_of::<AmplifyStrategyInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AmplifyStrategyInfo;
    }
    rt::operator_new(size) as *mut AmplifyStrategyInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_ApiGenerator(__n: __element_count, __align: usize) -> *mut ApiGenerator {
    let size: usize = __n.wrapping_mul(size_of::<ApiGenerator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ApiGenerator;
    }
    rt::operator_new(size) as *mut ApiGenerator
}

#[inline]
pub unsafe fn __libcpp_allocate_ArgSpec(__n: __element_count, __align: usize) -> *mut ArgSpec {
    let size: usize = __n.wrapping_mul(size_of::<ArgSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ArgSpec;
    }
    rt::operator_new(size) as *mut ArgSpec
}

#[inline]
pub unsafe fn __libcpp_allocate_MemberSlot(__n: __element_count, __align: usize) -> *mut Builder_MemberSlot {
    let size: usize = __n.wrapping_mul(size_of::<Builder_MemberSlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Builder_MemberSlot;
    }
    rt::operator_new(size) as *mut Builder_MemberSlot
}

#[inline]
pub unsafe fn __Cr___libcpp_allocate_Slot___element_count_usize_35_2c083(
    __n: __element_count,
    __align: usize,
) -> *mut Builder_Slot {
    let size: usize = __n.wrapping_mul(size_of::<Builder_Slot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Builder_Slot;
    }
    rt::operator_new(size) as *mut Builder_Slot
}

#[inline]
pub unsafe fn __libcpp_allocate_BuiltinFunction(__n: __element_count, __align: usize) -> *mut BuiltinFunction {
    let size: usize = __n.wrapping_mul(size_of::<BuiltinFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BuiltinFunction;
    }
    rt::operator_new(size) as *mut BuiltinFunction
}

#[inline]
pub unsafe fn __libcpp_allocate_BuiltinGlobal(__n: __element_count, __align: usize) -> *mut BuiltinGlobal {
    let size: usize = __n.wrapping_mul(size_of::<BuiltinGlobal>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BuiltinGlobal;
    }
    rt::operator_new(size) as *mut BuiltinGlobal
}

#[inline]
pub unsafe fn __libcpp_allocate_BuiltinType(__n: __element_count, __align: usize) -> *mut BuiltinType {
    let size: usize = __n.wrapping_mul(size_of::<BuiltinType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut BuiltinType;
    }
    rt::operator_new(size) as *mut BuiltinType
}

#[inline]
pub unsafe fn __libcpp_allocate_CaptureTrigger(__n: __element_count, __align: usize) -> *mut CaptureTrigger {
    let size: usize = __n.wrapping_mul(size_of::<CaptureTrigger>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CaptureTrigger;
    }
    rt::operator_new(size) as *mut CaptureTrigger
}

#[inline]
pub unsafe fn __libcpp_allocate_Member(__n: __element_count, __align: usize) -> *mut ClassMemberPlan_Member {
    let size: usize = __n.wrapping_mul(size_of::<ClassMemberPlan_Member>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ClassMemberPlan_Member;
    }
    rt::operator_new(size) as *mut ClassMemberPlan_Member
}

#[inline]
pub unsafe fn __libcpp_allocate_Region(__n: __element_count, __align: usize) -> *mut CoverageMap_Region {
    let size: usize = __n.wrapping_mul(size_of::<CoverageMap_Region>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CoverageMap_Region;
    }
    rt::operator_new(size) as *mut CoverageMap_Region
}

#[inline]
pub unsafe fn __libcpp_allocate_WatchRun(__n: __element_count, __align: usize) -> *mut CoverageMap_WatchRun {
    let size: usize = __n.wrapping_mul(size_of::<CoverageMap_WatchRun>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut CoverageMap_WatchRun;
    }
    rt::operator_new(size) as *mut CoverageMap_WatchRun
}

#[inline]
pub unsafe fn __libcpp_allocate_DiscoveredApi(__n: __element_count, __align: usize) -> *mut DiscoveredApi {
    let size: usize = __n.wrapping_mul(size_of::<DiscoveredApi>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DiscoveredApi;
    }
    rt::operator_new(size) as *mut DiscoveredApi
}

#[inline]
pub unsafe fn __libcpp_allocate_DiscoveredMember(__n: __element_count, __align: usize) -> *mut DiscoveredMember {
    let size: usize = __n.wrapping_mul(size_of::<DiscoveredMember>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DiscoveredMember;
    }
    rt::operator_new(size) as *mut DiscoveredMember
}

#[inline]
pub unsafe fn __libcpp_allocate_EnumList(__n: __element_count, __align: usize) -> *mut EnumList {
    let size: usize = __n.wrapping_mul(size_of::<EnumList>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EnumList;
    }
    rt::operator_new(size) as *mut EnumList
}

#[inline]
pub unsafe fn __libcpp_allocate_DiscoveredSignatureEntry(
    __n: __element_count,
    __align: usize,
) -> *mut Environment_DiscoveredSignatureEntry {
    let size: usize = __n.wrapping_mul(size_of::<Environment_DiscoveredSignatureEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Environment_DiscoveredSignatureEntry;
    }
    rt::operator_new(size) as *mut Environment_DiscoveredSignatureEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_ExploreArg(__n: __element_count, __align: usize) -> *mut ExploreArg {
    let size: usize = __n.wrapping_mul(size_of::<ExploreArg>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ExploreArg;
    }
    rt::operator_new(size) as *mut ExploreArg
}

#[inline]
pub unsafe fn __libcpp_allocate_ExploreProbe(__n: __element_count, __align: usize) -> *mut ExploreProbe {
    let size: usize = __n.wrapping_mul(size_of::<ExploreProbe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ExploreProbe;
    }
    rt::operator_new(size) as *mut ExploreProbe
}

#[inline]
pub unsafe fn __libcpp_allocate_TargetFlagEntry(__n: __element_count, __align: usize) -> *mut Fuzzer_TargetFlagEntry {
    let size: usize = __n.wrapping_mul(size_of::<Fuzzer_TargetFlagEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Fuzzer_TargetFlagEntry;
    }
    rt::operator_new(size) as *mut Fuzzer_TargetFlagEntry
}

#[inline]
pub unsafe fn __libcpp_allocate_GenContext(__n: __element_count, __align: usize) -> *mut GenContext {
    let size: usize = __n.wrapping_mul(size_of::<GenContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut GenContext;
    }
    rt::operator_new(size) as *mut GenContext
}

#[inline]
pub unsafe fn __libcpp_allocate_Generator_ptr(__n: __element_count, __align: usize) -> *mut *mut Generator {
    let size: usize = __n.wrapping_mul(size_of::<*mut Generator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Generator;
    }
    rt::operator_new(size) as *mut *mut Generator
}

#[inline]
pub unsafe fn __libcpp_allocate_JsType(__n: __element_count, __align: usize) -> *mut JsType {
    let size: usize = __n.wrapping_mul(size_of::<JsType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JsType;
    }
    rt::operator_new(size) as *mut JsType
}

#[inline]
pub unsafe fn __libcpp_allocate_JsonValue(__n: __element_count, __align: usize) -> *mut JsonValue {
    let size: usize = __n.wrapping_mul(size_of::<JsonValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut JsonValue;
    }
    rt::operator_new(size) as *mut JsonValue
}

#[inline]
pub unsafe fn __libcpp_allocate_KnownKey(__n: __element_count, __align: usize) -> *mut KnownKey {
    let size: usize = __n.wrapping_mul(size_of::<KnownKey>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut KnownKey;
    }
    rt::operator_new(size) as *mut KnownKey
}

#[inline]
pub unsafe fn __libcpp_allocate_Mutator_ptr(__n: __element_count, __align: usize) -> *mut *mut Mutator {
    let size: usize = __n.wrapping_mul(size_of::<*mut Mutator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Mutator;
    }
    rt::operator_new(size) as *mut *mut Mutator
}

#[inline]
pub unsafe fn __libcpp_allocate_NativeFunction(__n: __element_count, __align: usize) -> *mut NativeFunction {
    let size: usize = __n.wrapping_mul(size_of::<NativeFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NativeFunction;
    }
    rt::operator_new(size) as *mut NativeFunction
}

#[inline]
pub unsafe fn __libcpp_allocate_OptionKey(__n: __element_count, __align: usize) -> *mut OptionKey {
    let size: usize = __n.wrapping_mul(size_of::<OptionKey>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut OptionKey;
    }
    rt::operator_new(size) as *mut OptionKey
}

#[inline]
pub unsafe fn __libcpp_allocate_OptionsBag(__n: __element_count, __align: usize) -> *mut OptionsBag {
    let size: usize = __n.wrapping_mul(size_of::<OptionsBag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut OptionsBag;
    }
    rt::operator_new(size) as *mut OptionsBag
}

#[inline]
pub unsafe fn __libcpp_allocate_ParamSpec(__n: __element_count, __align: usize) -> *mut ParamSpec {
    let size: usize = __n.wrapping_mul(size_of::<ParamSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ParamSpec;
    }
    rt::operator_new(size) as *mut ParamSpec
}

#[inline]
pub unsafe fn __libcpp_allocate_PrivateName(__n: __element_count, __align: usize) -> *mut PrivateName {
    let size: usize = __n.wrapping_mul(size_of::<PrivateName>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PrivateName;
    }
    rt::operator_new(size) as *mut PrivateName
}

#[inline]
pub unsafe fn __libcpp_allocate_Reducer_ptr(__n: __element_count, __align: usize) -> *mut *mut Reducer {
    let size: usize = __n.wrapping_mul(size_of::<*mut Reducer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Reducer;
    }
    rt::operator_new(size) as *mut *mut Reducer
}

#[inline]
pub unsafe fn __libcpp_allocate_ShapesGenerator(__n: __element_count, __align: usize) -> *mut ShapesGenerator {
    let size: usize = __n.wrapping_mul(size_of::<ShapesGenerator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ShapesGenerator;
    }
    rt::operator_new(size) as *mut ShapesGenerator
}

#[inline]
pub unsafe fn __libcpp_allocate_Tunable_ptr(__n: __element_count, __align: usize) -> *mut *mut Tunable {
    let size: usize = __n.wrapping_mul(size_of::<*mut Tunable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Tunable;
    }
    rt::operator_new(size) as *mut *mut Tunable
}

#[inline]
pub unsafe fn __libcpp_allocate_Variable(__n: __element_count, __align: usize) -> *mut Variable {
    let size: usize = __n.wrapping_mul(size_of::<Variable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Variable;
    }
    rt::operator_new(size) as *mut Variable
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmSignature(__n: __element_count, __align: usize) -> *mut WasmSignature {
    let size: usize = __n.wrapping_mul(size_of::<WasmSignature>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmSignature;
    }
    rt::operator_new(size) as *mut WasmSignature
}

#[inline]
pub unsafe fn __libcpp_allocate_WasmType(__n: __element_count, __align: usize) -> *mut WasmType {
    let size: usize = __n.wrapping_mul(size_of::<WasmType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut WasmType;
    }
    rt::operator_new(size) as *mut WasmType
}

#[inline]
pub unsafe fn __libcpp_allocate_Destructor(__n: __element_count, __align: usize) -> *mut Arena_Destructor {
    let size: usize = __n.wrapping_mul(size_of::<Arena_Destructor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Arena_Destructor;
    }
    rt::operator_new(size) as *mut Arena_Destructor
}

#[inline]
pub unsafe fn __libcpp_allocate_Segment(__n: __element_count, __align: usize) -> *mut Arena_Segment {
    let size: usize = __n.wrapping_mul(size_of::<Arena_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Arena_Segment;
    }
    rt::operator_new(size) as *mut Arena_Segment
}

#[inline]
pub unsafe fn __libcpp_allocate_Binding_ptr(__n: __element_count, __align: usize) -> *mut *mut Binding {
    let size: usize = __n.wrapping_mul(size_of::<*mut Binding>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Binding;
    }
    rt::operator_new(size) as *mut *mut Binding
}

#[inline]
pub unsafe fn __libcpp_allocate_Binding(__n: __element_count, __align: usize) -> *mut Binding {
    let size: usize = __n.wrapping_mul(size_of::<Binding>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Binding;
    }
    rt::operator_new(size) as *mut Binding
}

#[inline]
pub unsafe fn __libcpp_allocate_Expression_ptr(__n: __element_count, __align: usize) -> *mut *mut Expression {
    let size: usize = __n.wrapping_mul(size_of::<*mut Expression>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Expression;
    }
    rt::operator_new(size) as *mut *mut Expression
}

#[inline]
pub unsafe fn __libcpp_allocate_Identifier_ptr(__n: __element_count, __align: usize) -> *mut *mut Identifier {
    let size: usize = __n.wrapping_mul(size_of::<*mut Identifier>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Identifier;
    }
    rt::operator_new(size) as *mut *mut Identifier
}

#[inline]
pub unsafe fn __libcpp_allocate_Node_ptr(__n: __element_count, __align: usize) -> *mut *mut Node {
    let size: usize = __n.wrapping_mul(size_of::<*mut Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Node;
    }
    rt::operator_new(size) as *mut *mut Node
}

#[inline]
pub unsafe fn __libcpp_allocate_NodeSpan(__n: __element_count, __align: usize) -> *mut NodeSpan {
    let size: usize = __n.wrapping_mul(size_of::<NodeSpan>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut NodeSpan;
    }
    rt::operator_new(size) as *mut NodeSpan
}

#[inline]
pub unsafe fn __libcpp_allocate_FunctionState(__n: __element_count, __align: usize) -> *mut Parser_FunctionState {
    let size: usize = __n.wrapping_mul(size_of::<Parser_FunctionState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Parser_FunctionState;
    }
    rt::operator_new(size) as *mut Parser_FunctionState
}

#[inline]
pub unsafe fn __libcpp_allocate_Scope_ptr(__n: __element_count, __align: usize) -> *mut *mut Scope {
    let size: usize = __n.wrapping_mul(size_of::<*mut Scope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Scope;
    }
    rt::operator_new(size) as *mut *mut Scope
}

#[inline]
pub unsafe fn __libcpp_allocate_Scope(__n: __element_count, __align: usize) -> *mut Scope {
    let size: usize = __n.wrapping_mul(size_of::<Scope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Scope;
    }
    rt::operator_new(size) as *mut Scope
}

#[inline]
pub unsafe fn __libcpp_allocate_AnnexBFunction(
    __n: __element_count,
    __align: usize,
) -> *mut ScopeBuilder_AnnexBFunction {
    let size: usize = __n.wrapping_mul(size_of::<ScopeBuilder_AnnexBFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ScopeBuilder_AnnexBFunction;
    }
    rt::operator_new(size) as *mut ScopeBuilder_AnnexBFunction
}

#[inline]
pub unsafe fn __libcpp_allocate_PendingReference(
    __n: __element_count,
    __align: usize,
) -> *mut ScopeBuilder_PendingReference {
    let size: usize = __n.wrapping_mul(size_of::<ScopeBuilder_PendingReference>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ScopeBuilder_PendingReference;
    }
    rt::operator_new(size) as *mut ScopeBuilder_PendingReference
}

#[inline]
pub unsafe fn __libcpp_allocate_Statement_ptr(__n: __element_count, __align: usize) -> *mut *mut Statement {
    let size: usize = __n.wrapping_mul(size_of::<*mut Statement>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Statement;
    }
    rt::operator_new(size) as *mut *mut Statement
}

#[inline]
pub unsafe fn __libcpp_allocate_SwitchCase_ptr(__n: __element_count, __align: usize) -> *mut *mut SwitchCase {
    let size: usize = __n.wrapping_mul(size_of::<*mut SwitchCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut SwitchCase;
    }
    rt::operator_new(size) as *mut *mut SwitchCase
}

#[inline]
pub unsafe fn __libcpp_allocate_TemplateElement_ptr(__n: __element_count, __align: usize) -> *mut *mut TemplateElement {
    let size: usize = __n.wrapping_mul(size_of::<*mut TemplateElement>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TemplateElement;
    }
    rt::operator_new(size) as *mut *mut TemplateElement
}

#[inline]
pub unsafe fn __libcpp_allocate_VariableDeclarator_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut VariableDeclarator {
    let size: usize = __n.wrapping_mul(size_of::<*mut VariableDeclarator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut VariableDeclarator;
    }
    rt::operator_new(size) as *mut *mut VariableDeclarator
}

#[inline]
pub unsafe fn __libcpp_allocate_c4fb(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_const_Identifier_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_Identifier_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_const_Identifier_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_const_Identifier_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_c30d(__n: __element_count, __align: usize) -> *mut __hash_node_Statement_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Statement_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_Statement_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_Statement_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_00b7(__n: __element_count, __align: usize) -> *mut __hash_node_2135 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2135>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_2135;
    }
    rt::operator_new(size) as *mut __hash_node_2135
}

#[inline]
pub unsafe fn __libcpp_allocate_8d00(__n: __element_count, __align: usize) -> *mut __hash_node_bf56 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_bf56>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_bf56;
    }
    rt::operator_new(size) as *mut __hash_node_bf56
}

#[inline]
pub unsafe fn __libcpp_allocate_444e(__n: __element_count, __align: usize) -> *mut __hash_node_425e {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_425e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_425e;
    }
    rt::operator_new(size) as *mut __hash_node_425e
}

#[inline]
pub unsafe fn __libcpp_allocate_edce(__n: __element_count, __align: usize) -> *mut __hash_node_b13c {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b13c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_b13c;
    }
    rt::operator_new(size) as *mut __hash_node_b13c
}

#[inline]
pub unsafe fn __libcpp_allocate_a7de(__n: __element_count, __align: usize) -> *mut __hash_node_5706 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5706>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_5706;
    }
    rt::operator_new(size) as *mut __hash_node_5706
}

#[inline]
pub unsafe fn __libcpp_allocate_c56a(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_022f {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_022f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_022f;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_022f
}

#[inline]
pub unsafe fn __libcpp_allocate_f960(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_04d4 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_04d4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_04d4;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_04d4
}

#[inline]
pub unsafe fn __libcpp_allocate_bcd1(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_7f0f {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7f0f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_7f0f;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_7f0f
}

#[inline]
pub unsafe fn __libcpp_allocate_11a9(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_95dd {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_95dd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_95dd;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_95dd
}

#[inline]
pub unsafe fn __libcpp_allocate_b29b(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_8948 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8948>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_8948;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_8948
}

#[inline]
pub unsafe fn __libcpp_allocate_dcc9(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_da79 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_da79>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_da79;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_da79
}

#[inline]
pub unsafe fn __libcpp_allocate_ec7f(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_b30a {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b30a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_b30a;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_b30a
}

#[inline]
pub unsafe fn __libcpp_allocate_a994(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_RarityState_a663 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_RarityState_a663>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_RarityState_a663;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_RarityState_a663
}

#[inline]
pub unsafe fn __libcpp_allocate_1a9e(__n: __element_count, __align: usize) -> *mut __tree_node_3dba {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3dba>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_3dba;
    }
    rt::operator_new(size) as *mut __tree_node_3dba
}

#[inline]
pub unsafe fn __libcpp_allocate_207c(__n: __element_count, __align: usize) -> *mut __tree_node_a8e6 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a8e6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_a8e6;
    }
    rt::operator_new(size) as *mut __tree_node_a8e6
}

#[inline]
pub unsafe fn __libcpp_allocate_9aec(__n: __element_count, __align: usize) -> *mut __tree_node_39d4 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_39d4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_39d4;
    }
    rt::operator_new(size) as *mut __tree_node_39d4
}

#[inline]
pub unsafe fn __libcpp_allocate_2d05(__n: __element_count, __align: usize) -> *mut __tree_node_baff {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_baff>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_baff;
    }
    rt::operator_new(size) as *mut __tree_node_baff
}

#[inline]
pub unsafe fn __libcpp_allocate_88e9(__n: __element_count, __align: usize) -> *mut __tree_node_2050 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2050>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_2050;
    }
    rt::operator_new(size) as *mut __tree_node_2050
}

#[inline]
pub unsafe fn __libcpp_allocate_3e41(__n: __element_count, __align: usize) -> *mut __tree_node_f73e {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f73e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_f73e;
    }
    rt::operator_new(size) as *mut __tree_node_f73e
}

#[inline]
pub unsafe fn __libcpp_allocate_d765(__n: __element_count, __align: usize) -> *mut __tree_node_87f1 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_87f1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_87f1;
    }
    rt::operator_new(size) as *mut __tree_node_87f1
}

#[inline]
pub unsafe fn __libcpp_allocate_d342(__n: __element_count, __align: usize) -> *mut __tree_node_2f8d {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2f8d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_2f8d;
    }
    rt::operator_new(size) as *mut __tree_node_2f8d
}

#[inline]
pub unsafe fn __libcpp_allocate_95f6(__n: __element_count, __align: usize) -> *mut pair_d135 {
    let size: usize = __n.wrapping_mul(size_of::<pair_d135>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_d135;
    }
    rt::operator_new(size) as *mut pair_d135
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_Slot_Statement_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_Slot_Statement_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_Slot_Statement_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_Slot_Statement_ptr;
    }
    rt::operator_new(size) as *mut pair_Slot_Statement_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_JsonValue(
    __n: __element_count,
    __align: usize,
) -> *mut pair_string_JsonValue {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_JsonValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_JsonValue;
    }
    rt::operator_new(size) as *mut pair_string_JsonValue
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_view_bool(
    __n: __element_count,
    __align: usize,
) -> *mut pair_string_view_bool {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_view_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_view_bool;
    }
    rt::operator_new(size) as *mut pair_string_view_bool
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_view_i32(
    __n: __element_count,
    __align: usize,
) -> *mut pair_string_view_i32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_view_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_view_i32;
    }
    rt::operator_new(size) as *mut pair_string_view_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_view_Expression_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut pair_string_view_Expression_ptr {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_view_Expression_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_view_Expression_ptr;
    }
    rt::operator_new(size) as *mut pair_string_view_Expression_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_string_view_string_view(
    __n: __element_count,
    __align: usize,
) -> *mut pair_string_view_string_view {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_view_string_view>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_string_view_string_view;
    }
    rt::operator_new(size) as *mut pair_string_view_string_view
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_u32_f64(__n: __element_count, __align: usize) -> *mut pair_u32_f64 {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_u32_f64;
    }
    rt::operator_new(size) as *mut pair_u32_f64
}

#[inline]
pub unsafe fn __libcpp_allocate_ProgramPtr(__n: __element_count, __align: usize) -> *mut ProgramPtr {
    let size: usize = __n.wrapping_mul(size_of::<ProgramPtr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut ProgramPtr;
    }
    rt::operator_new(size) as *mut ProgramPtr
}

#[inline]
pub unsafe fn __libcpp_allocate_string_ptr(__n: __element_count, __align: usize) -> *mut *mut string {
    let size: usize = __n.wrapping_mul(size_of::<*mut string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut string;
    }
    rt::operator_new(size) as *mut *mut string
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Generator(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_Generator {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Generator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Generator;
    }
    rt::operator_new(size) as *mut unique_ptr_Generator
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Mutator(__n: __element_count, __align: usize) -> *mut unique_ptr_Mutator {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Mutator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Mutator;
    }
    rt::operator_new(size) as *mut unique_ptr_Mutator
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Reducer(__n: __element_count, __align: usize) -> *mut unique_ptr_Reducer {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Reducer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Reducer;
    }
    rt::operator_new(size) as *mut unique_ptr_Reducer
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_Worker(__n: __element_count, __align: usize) -> *mut unique_ptr_Worker {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Worker>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_Worker;
    }
    rt::operator_new(size) as *mut unique_ptr_Worker
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_ArgSpec_ptr(__n: __element_count, __align: usize) -> *mut *mut vector_ArgSpec {
    let size: usize = __n.wrapping_mul(size_of::<*mut vector_ArgSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut vector_ArgSpec;
    }
    rt::operator_new(size) as *mut *mut vector_ArgSpec
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_ArgSpec(__n: __element_count, __align: usize) -> *mut vector_ArgSpec {
    let size: usize = __n.wrapping_mul(size_of::<vector_ArgSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_ArgSpec;
    }
    rt::operator_new(size) as *mut vector_ArgSpec
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_Expression_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut vector_Expression_ptr {
    let size: usize = __n.wrapping_mul(size_of::<vector_Expression_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_Expression_ptr;
    }
    rt::operator_new(size) as *mut vector_Expression_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_Statement_ptr_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut vector_Statement_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut vector_Statement_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut vector_Statement_ptr;
    }
    rt::operator_new(size) as *mut *mut vector_Statement_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_Statement_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut vector_Statement_ptr {
    let size: usize = __n.wrapping_mul(size_of::<vector_Statement_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_Statement_ptr;
    }
    rt::operator_new(size) as *mut vector_Statement_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_usize(__n: __element_count, __align: usize) -> *mut vector_usize {
    let size: usize = __n.wrapping_mul(size_of::<vector_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_usize;
    }
    rt::operator_new(size) as *mut vector_usize
}

#[inline]
pub unsafe fn __libcpp_deallocate_Accessor(
    __ptr: *mut GenReturnOverride_Accessor,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<GenReturnOverride_Accessor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Candidate(
    __ptr: *mut CodeGen_BooleanMethodCall_Candidate,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<CodeGen_BooleanMethodCall_Candidate>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Receiver(
    __ptr: *mut GenReturnOverride_Receiver,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<GenReturnOverride_Receiver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_ViewInfo_ptr(
    __ptr: *mut *const ViewInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const ViewInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_BuiltinGlobal_ptr(
    __ptr: *mut *const BuiltinGlobal,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const BuiltinGlobal>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_Component_ptr(
    __ptr: *mut *const Component,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const Component>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_KnownKey_ptr(
    __ptr: *mut *const KnownKey,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const KnownKey>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_PrivateName_ptr(
    __ptr: *mut *const PrivateName,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const PrivateName>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_Program_ptr(__ptr: *mut *const Program, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*const Program>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_Tunable_ptr(__ptr: *mut *const Tunable, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*const Tunable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_Variable_ptr(
    __ptr: *mut *const Variable,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const Variable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Slot_Slot_ptr___element_count_usize_53_52c35(
    __ptr: *mut ExpressionSimplifier_Slot,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ExpressionSimplifier_Slot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FakeComponent_ptr(
    __ptr: *mut *mut FakeComponent,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut FakeComponent>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FileResult(__ptr: *mut FileResult, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<FileResult>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Hit(__ptr: *mut Hit, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Hit>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_HostObject(__ptr: *mut HostObject, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<HostObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Param(__ptr: *mut Param, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Param>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Entry(__ptr: *mut RarityState_Entry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<RarityState_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Rule(__ptr: *mut Rule, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Rule>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ViewInfo(__ptr: *mut ViewInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ViewInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global(__ptr: *mut WasmBuilder_Global, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmBuilder_Global>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AmplifyStrategyInfo(
    __ptr: *mut AmplifyStrategyInfo,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<AmplifyStrategyInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ApiGenerator(__ptr: *mut ApiGenerator, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ApiGenerator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ArgSpec(__ptr: *mut ArgSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ArgSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MemberSlot(__ptr: *mut Builder_MemberSlot, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Builder_MemberSlot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __Cr___libcpp_deallocate_Slot_Slot_ptr___element_count_usize_53_c28a6(
    __ptr: *mut Builder_Slot,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Builder_Slot>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BuiltinFunction(__ptr: *mut BuiltinFunction, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BuiltinFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BuiltinGlobal(__ptr: *mut BuiltinGlobal, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BuiltinGlobal>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_BuiltinType(__ptr: *mut BuiltinType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<BuiltinType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_CaptureTrigger(__ptr: *mut CaptureTrigger, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CaptureTrigger>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Member(__ptr: *mut ClassMemberPlan_Member, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ClassMemberPlan_Member>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Region(__ptr: *mut CoverageMap_Region, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CoverageMap_Region>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WatchRun(__ptr: *mut CoverageMap_WatchRun, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<CoverageMap_WatchRun>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DiscoveredApi(__ptr: *mut DiscoveredApi, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<DiscoveredApi>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DiscoveredMember(__ptr: *mut DiscoveredMember, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<DiscoveredMember>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EnumList(__ptr: *mut EnumList, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<EnumList>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DiscoveredSignatureEntry(
    __ptr: *mut Environment_DiscoveredSignatureEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Environment_DiscoveredSignatureEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ExploreArg(__ptr: *mut ExploreArg, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ExploreArg>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ExploreProbe(__ptr: *mut ExploreProbe, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ExploreProbe>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TargetFlagEntry(
    __ptr: *mut Fuzzer_TargetFlagEntry,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Fuzzer_TargetFlagEntry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_GenContext(__ptr: *mut GenContext, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<GenContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Generator_ptr(__ptr: *mut *mut Generator, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Generator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_JsType(__ptr: *mut JsType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<JsType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_JsonValue(__ptr: *mut JsonValue, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<JsonValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_KnownKey(__ptr: *mut KnownKey, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<KnownKey>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Mutator_ptr(__ptr: *mut *mut Mutator, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Mutator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NativeFunction(__ptr: *mut NativeFunction, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<NativeFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_OptionKey(__ptr: *mut OptionKey, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<OptionKey>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_OptionsBag(__ptr: *mut OptionsBag, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<OptionsBag>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ParamSpec(__ptr: *mut ParamSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ParamSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PrivateName(__ptr: *mut PrivateName, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<PrivateName>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Reducer_ptr(__ptr: *mut *mut Reducer, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Reducer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ShapesGenerator(__ptr: *mut ShapesGenerator, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ShapesGenerator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Tunable_ptr(__ptr: *mut *mut Tunable, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Tunable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Variable(__ptr: *mut Variable, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Variable>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmSignature(__ptr: *mut WasmSignature, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmSignature>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_WasmType(__ptr: *mut WasmType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<WasmType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Destructor(__ptr: *mut Arena_Destructor, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Arena_Destructor>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Segment(__ptr: *mut Arena_Segment, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Arena_Segment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Binding_ptr(__ptr: *mut *mut Binding, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Binding>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Binding(__ptr: *mut Binding, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Binding>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Expression_ptr(__ptr: *mut *mut Expression, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Expression>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Identifier_ptr(__ptr: *mut *mut Identifier, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Identifier>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Node_ptr(__ptr: *mut *mut Node, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Node>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_NodeSpan(__ptr: *mut NodeSpan, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<NodeSpan>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_FunctionState(
    __ptr: *mut Parser_FunctionState,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<Parser_FunctionState>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Scope_ptr(__ptr: *mut *mut Scope, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Scope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Scope(__ptr: *mut Scope, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Scope>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AnnexBFunction(
    __ptr: *mut ScopeBuilder_AnnexBFunction,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ScopeBuilder_AnnexBFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PendingReference(
    __ptr: *mut ScopeBuilder_PendingReference,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<ScopeBuilder_PendingReference>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Statement_ptr(__ptr: *mut *mut Statement, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Statement>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SwitchCase_ptr(__ptr: *mut *mut SwitchCase, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut SwitchCase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TemplateElement_ptr(
    __ptr: *mut *mut TemplateElement,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TemplateElement>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_VariableDeclarator_ptr(
    __ptr: *mut *mut VariableDeclarator,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut VariableDeclarator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_786f(
    __ptr: *mut __hash_node_const_Identifier_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_const_Identifier_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7194(
    __ptr: *mut __hash_node_Statement_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_Statement_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_332c(__ptr: *mut __hash_node_2135, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_2135>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bd04(__ptr: *mut __hash_node_bf56, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_bf56>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8da1(__ptr: *mut __hash_node_425e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_425e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ee3f(__ptr: *mut __hash_node_b13c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b13c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6882(__ptr: *mut __hash_node_5706, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5706>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6a80(__ptr: *mut *mut __hash_node_base_022f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_022f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c1ed(__ptr: *mut *mut __hash_node_base_04d4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_04d4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_41b1(__ptr: *mut *mut __hash_node_base_7f0f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_7f0f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dabd(__ptr: *mut *mut __hash_node_base_95dd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_95dd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3e10(__ptr: *mut *mut __hash_node_base_8948, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_8948>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5c7b(__ptr: *mut *mut __hash_node_base_da79, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_da79>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_b2fd(__ptr: *mut *mut __hash_node_base_b30a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_b30a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_dda3(
    __ptr: *mut __shared_ptr_emplace_RarityState_a663,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_RarityState_a663>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_49ba(
    __ptr: *mut __shared_ptr_pointer_Program_ptr_214f,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_Program_ptr_214f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ba7b(__ptr: *mut __tree_node_3dba, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_3dba>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2393(__ptr: *mut __tree_node_a8e6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a8e6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_418b(__ptr: *mut __tree_node_39d4, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_39d4>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_452b(__ptr: *mut __tree_node_baff, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_baff>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9f14(__ptr: *mut __tree_node_2050, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2050>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8079(__ptr: *mut __tree_node_f73e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_f73e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c1b9(__ptr: *mut __tree_node_87f1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_87f1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9973(__ptr: *mut __tree_node_2f8d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2f8d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_164b(__ptr: *mut pair_d135, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_d135>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_Slot_Statement_ptr(
    __ptr: *mut pair_Slot_Statement_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_Slot_Statement_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_JsonValue(
    __ptr: *mut pair_string_JsonValue,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_JsonValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_view_bool(
    __ptr: *mut pair_string_view_bool,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_view_bool>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_view_i32(
    __ptr: *mut pair_string_view_i32,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_view_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_view_Expression_ptr(
    __ptr: *mut pair_string_view_Expression_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_view_Expression_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_view_string_view(
    __ptr: *mut pair_string_view_string_view,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_view_string_view>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_u32_f64(__ptr: *mut pair_u32_f64, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ProgramPtr(__ptr: *mut ProgramPtr, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<ProgramPtr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_string_ptr(__ptr: *mut *mut string, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Generator(
    __ptr: *mut unique_ptr_Generator,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Generator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Mutator(
    __ptr: *mut unique_ptr_Mutator,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Mutator>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Reducer(
    __ptr: *mut unique_ptr_Reducer,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Reducer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_Worker(
    __ptr: *mut unique_ptr_Worker,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_Worker>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_ArgSpec_ptr(
    __ptr: *mut *mut vector_ArgSpec,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut vector_ArgSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_ArgSpec(__ptr: *mut vector_ArgSpec, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_ArgSpec>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_Expression_ptr(
    __ptr: *mut vector_Expression_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_Expression_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_Statement_ptr_ptr(
    __ptr: *mut *mut vector_Statement_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut vector_Statement_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_Statement_ptr(
    __ptr: *mut vector_Statement_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<vector_Statement_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_usize(__ptr: *mut vector_usize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_pair_Slot_Statement_ptr(__ptr: *mut pair_Slot_Statement_ptr, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_u32(__ptr: *mut u32, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
