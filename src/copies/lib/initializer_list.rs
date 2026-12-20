// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::lib::initializer_list::{initializer_list_const_i8_ptr, initializer_list_string_view};
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::vector::Vector_const_u8;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::TNode_Object;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{IsolateExecutionModeFlag, SpeculationMode};
use crate::src::compiler::backend::register_allocator::LiveRange;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::machine_operator::MachineOperatorBuilder_Flag;
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Any};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_Snapshot, SnapshotTable_8e6a_Snapshot, SnapshotTable_MapMaskAndOr_Snapshot,
    SnapshotTable_OpIndex_VariableData_Snapshot, SnapshotTable_ValueNode_ptr_Snapshot,
    SnapshotTable_ValueType_Snapshot, SnapshotTable_bool_Snapshot,
    turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086, turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
};
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::Value;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    pair_CompilationEvent_const_i8_ptr, pair_CompilationPhase_31b6, pair_InstanceType_2abb, pair_InstanceType_MapRef,
    pair_MachineType_Node_ptr, pair_OpIndex_MemoryRepresentation, pair_Tagged_String__i32,
    pair_span_const_u8_span_const_u8, pair_string_view_string_view,
};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::copies::lib::tuple::{
    tuple_InstanceType_Label_ptr_Distance, tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b, tuple_const_i8_ptr_a2e1,
};
use crate::src::execution::frames::StackFrame_Type;
use crate::src::handles::handles::DirectHandle_Object;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{UseRepresentation, ValueNode};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::maglev::maglev_reducer::{SubgraphBase_3fd1_Variable, SubgraphBase_56a2_Variable};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::js_date_time_format::{PatternItem, PatternMap};
use crate::src::objects::js_duration_format::JSDurationFormat_FieldStyle;
use crate::src::objects::tagged::{Tagged_Context, Tagged_String_};
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::compilation_environment::CompilationEvent;
use crate::src::wasm::function_body_decoder_impl::{ValueBase_FullValidationTag, ValueBase_NoValidationTag};
use crate::src::wasm::value_type::{ValueKind, ValueType, ValueTypeBase};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_FormatArgImpl {
    pub __begin_: *const FormatArgImpl,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_bool {
    pub __begin_: *const bool,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_u16 {
    pub __begin_: *const u16,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_i8 {
    pub __begin_: *const i8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_u8 {
    pub __begin_: *const u8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_CompilationDependency_ptr {
    pub __begin_: *const *const CompilationDependency,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_OpIndex {
    pub __begin_: *const OpIndex,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_ValueType {
    pub __begin_: *const ValueType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_f64 {
    pub __begin_: *const f64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_f32 {
    pub __begin_: *const f32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_i32 {
    pub __begin_: *const i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_span_const_u8_span_const_u8 {
    pub __begin_: *const pair_span_const_u8_span_const_u8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_pair_span_const_u8_member_d52b5 {
    pub __begin_: *const __Cr_pair_span_const_u8_member_5423f,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_pair_span_const_u8_member_d6240 {
    pub __begin_: *const __Cr_pair_span_const_u8_member_1a949,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_pair_span_const_u8_member_7e808 {
    pub __begin_: *const __Cr_pair_span_const_u8_member_f376f,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_pair_span_const_u8_member_c3f99 {
    pub __begin_: *const __Cr_pair_span_const_u8_member_220ec,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_pair_span_const_u8_member_d4336 {
    pub __begin_: *const __Cr_pair_span_const_u8_member_1bc98,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_pair_span_const_u8_member_fb88b {
    pub __begin_: *const __Cr_pair_span_const_u8_member_022b3,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_string_view_string_view {
    pub __begin_: *const pair_string_view_string_view,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_a159 {
    pub __begin_: *const pair_InstanceType_2abb,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_InstanceType_MapRef {
    pub __begin_: *const pair_InstanceType_MapRef,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_MachineType_Node_ptr {
    pub __begin_: *const pair_MachineType_Node_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_Tagged_String__i32 {
    pub __begin_: *const pair_Tagged_String__i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_eefb {
    pub __begin_: *const pair_OpIndex_MemoryRepresentation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_6935 {
    pub __begin_: *const pair_CompilationPhase_31b6,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_13e5 {
    pub __begin_: *const pair_CompilationEvent_const_i8_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_bc15 {
    pub __begin_: *const tuple_const_i8_ptr_601b,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_79bd {
    pub __begin_: *const tuple_const_i8_ptr_0dbc,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_429d {
    pub __begin_: *const tuple_const_i8_ptr_a2e1,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_34d4 {
    pub __begin_: *const tuple_InstanceType_Label_ptr_Distance,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_vector_u8 {
    pub __begin_: *const vector_u8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_u8 {
    pub __begin_: *const u8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_u32 {
    pub __begin_: *const u32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_usize {
    pub __begin_: *const usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_UseCounterFeature {
    pub __begin_: *const Isolate_UseCounterFeature,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_AddressRegion {
    pub __begin_: *const AddressRegion,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Vector_const_u8 {
    pub __begin_: *const Vector_const_u8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_PatternItem {
    pub __begin_: *const PatternItem,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_PatternMap {
    pub __begin_: *const PatternMap,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_DirectHandle_Object {
    pub __begin_: *const DirectHandle_Object,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ElementsKind {
    pub __begin_: *const ElementsKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_IsolateExecutionModeFlag {
    pub __begin_: *const IsolateExecutionModeFlag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_FieldStyle {
    pub __begin_: *const JSDurationFormat_FieldStyle,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_MachineRepresentation {
    pub __begin_: *const MachineRepresentation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_MachineType {
    pub __begin_: *const MachineType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Register_ptr {
    pub __begin_: *const *mut Register,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Register {
    pub __begin_: *const Register,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_SerializeEmbedderFieldsCallback {
    pub __begin_: *const SerializeEmbedderFieldsCallback,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_SpeculationMode {
    pub __begin_: *const SpeculationMode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Type_dbb81 {
    pub __begin_: *const StackFrame_Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_TNode_Object {
    pub __begin_: *const TNode_Object,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Tagged_Context {
    pub __begin_: *const Tagged_Context,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Tagged_String_ {
    pub __begin_: *const Tagged_String_,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_XMMRegister {
    pub __begin_: *const XMMRegister,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_LiveRange_ptr {
    pub __begin_: *const *mut LiveRange,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Flag {
    pub __begin_: *const MachineOperatorBuilder_Flag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_MapRef {
    pub __begin_: *const MapRef,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Node_ptr {
    pub __begin_: *const *mut Node,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Type_7e33d {
    pub __begin_: *const Type,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Block_ptr {
    pub __begin_: *const *mut Block,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_MemoryRepresentation {
    pub __begin_: *const MemoryRepresentation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_OpIndex {
    pub __begin_: *const OpIndex,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_RegisterRepresentation {
    pub __begin_: *const RegisterRepresentation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_a381a {
    pub __begin_: *const SnapshotTable_bool_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_947fb {
    pub __begin_: *const SnapshotTable_MapMaskAndOr_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_0004d {
    pub __begin_: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_cb2d3 {
    pub __begin_: *const SnapshotTable_OpIndex_VariableData_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_25195 {
    pub __begin_: *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_a8170 {
    pub __begin_: *const SnapshotTable_8e6a_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_7f4a8 {
    pub __begin_: *const SnapshotTable_ValueNode_ptr_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_5658b {
    pub __begin_: *const FieldValuesTable_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Snapshot_e85c6 {
    pub __begin_: *const SnapshotTable_ValueType_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_V_Any {
    pub __begin_: *const V_Any,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Value_08770 {
    pub __begin_: *const Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_BasicBlock_ptr {
    pub __begin_: *const *mut BasicBlock,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_NodeType {
    pub __begin_: *const NodeType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Variable_ptr_efc17 {
    pub __begin_: *const *mut SubgraphBase_3fd1_Variable,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Variable_ptr_ba084 {
    pub __begin_: *const *mut SubgraphBase_56a2_Variable,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_UseRepresentation {
    pub __begin_: *const UseRepresentation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ValueNode_ptr {
    pub __begin_: *const *mut ValueNode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_ValueNode_ptr {
    pub __begin_: *const *mut ValueNode,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct std__initializer_list_Value_e173b {
    pub __begin_: *const crate::src::wasm::turboshaft_graph_interface::Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_CompilationEvent {
    pub __begin_: *const CompilationEvent,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_LiftoffRegister {
    pub __begin_: *const LiftoffRegister,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_LiftoffVarState {
    pub __begin_: *const LiftoffVarState,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ValueBase_FullValidationTag {
    pub __begin_: *const ValueBase_FullValidationTag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ValueBase_NoValidationTag {
    pub __begin_: *const ValueBase_NoValidationTag,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ValueKind {
    pub __begin_: *const ValueKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ValueType {
    pub __begin_: *const ValueType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ValueTypeBase {
    pub __begin_: *const ValueTypeBase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_WasmInitExpr {
    pub __begin_: *const WasmInitExpr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_void_ptr {
    pub __begin_: *const *mut rt::c_void,
    pub __size_: usize,
}

impl initializer_list_const_CompilationDependency_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<*const CompilationDependency>(), __size_: 0 } }
}

impl initializer_list_const_OpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<OpIndex>(), __size_: 0 } }
}

impl initializer_list_DirectHandle_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<DirectHandle_Object>(), __size_: 0 } }
}

impl initializer_list_OpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<OpIndex>(), __size_: 0 } }
}

impl std__initializer_list_Snapshot_7f4a8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null::<SnapshotTable_ValueNode_ptr_Snapshot>(), __size_: 0 }
    }
}

impl std__initializer_list_Snapshot_e85c6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<SnapshotTable_ValueType_Snapshot>(), __size_: 0 } }
}

impl std__initializer_list_Variable_ptr_efc17 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<*mut SubgraphBase_3fd1_Variable>(), __size_: 0 } }
}

impl initializer_list_ValueNode_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<*mut ValueNode>(), __size_: 0 } }
}

impl initializer_list_LiftoffRegister {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<LiftoffRegister>(), __size_: 0 } }
}

impl initializer_list_LiftoffVarState {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<LiftoffVarState>(), __size_: 0 } }
}

impl initializer_list_FieldStyle {
    #[inline]
    pub unsafe fn data(self) -> *const JSDurationFormat_FieldStyle { self.__begin_ }
}

impl initializer_list_FormatArgImpl {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_bool {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_i8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_const_i8_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_const_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_const_CompilationDependency_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_f64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_f32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_span_const_u8_span_const_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_pair_span_const_u8_member_d52b5 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_pair_span_const_u8_member_d6240 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_pair_span_const_u8_member_7e808 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_pair_span_const_u8_member_c3f99 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_pair_span_const_u8_member_d4336 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_pair_span_const_u8_member_fb88b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_a159 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_InstanceType_MapRef {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_MachineType_Node_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_bc15 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_79bd {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_vector_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_u32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_usize {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_UseCounterFeature {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_AddressRegion {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_PatternItem {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_PatternMap {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_DirectHandle_Object {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_FieldStyle {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_MachineRepresentation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_SerializeEmbedderFieldsCallback {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_TNode_Object {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Tagged_Context {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Tagged_String_ {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_LiveRange_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_MapRef {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Type_7e33d {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Block_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_MemoryRepresentation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_OpIndex {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_RegisterRepresentation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_a381a {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_947fb {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_0004d {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_cb2d3 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_25195 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_a8170 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_7f4a8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_5658b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Snapshot_e85c6 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_V_Any {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Value_08770 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_BasicBlock_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Variable_ptr_efc17 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ValueNode_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl std__initializer_list_Value_e173b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_LiftoffVarState {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ValueBase_FullValidationTag {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ValueBase_NoValidationTag {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ValueType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ValueTypeBase {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_WasmInitExpr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_void_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_FormatArgImpl {
    #[inline]
    pub unsafe fn begin(self) -> *const FormatArgImpl { self.__begin_ }
}

impl initializer_list_bool {
    #[inline]
    pub unsafe fn begin(self) -> *const bool { self.__begin_ }
}

impl initializer_list_u16 {
    #[inline]
    pub unsafe fn begin(self) -> *const u16 { self.__begin_ }
}

impl initializer_list_i8 {
    #[inline]
    pub unsafe fn begin(self) -> *const i8 { self.__begin_ }
}

impl initializer_list_const_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *const u8 { self.__begin_ }
}

impl initializer_list_const_CompilationDependency_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *const CompilationDependency { self.__begin_ }
}

impl initializer_list_const_OpIndex {
    #[inline]
    pub unsafe fn begin(self) -> *const OpIndex { self.__begin_ }
}

impl initializer_list_const_ValueType {
    #[inline]
    pub unsafe fn begin(self) -> *const ValueType { self.__begin_ }
}

impl initializer_list_f64 {
    #[inline]
    pub unsafe fn begin(self) -> *const f64 { self.__begin_ }
}

impl initializer_list_f32 {
    #[inline]
    pub unsafe fn begin(self) -> *const f32 { self.__begin_ }
}

impl initializer_list_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const i32 { self.__begin_ }
}

impl initializer_list_pair_span_const_u8_span_const_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_span_const_u8_span_const_u8 { self.__begin_ }
}

impl std__initializer_list_pair_span_const_u8_member_d52b5 {
    #[inline]
    pub unsafe fn begin(self) -> *const __Cr_pair_span_const_u8_member_5423f { self.__begin_ }
}

impl std__initializer_list_pair_span_const_u8_member_d6240 {
    #[inline]
    pub unsafe fn begin(self) -> *const __Cr_pair_span_const_u8_member_1a949 { self.__begin_ }
}

impl std__initializer_list_pair_span_const_u8_member_7e808 {
    #[inline]
    pub unsafe fn begin(self) -> *const __Cr_pair_span_const_u8_member_f376f { self.__begin_ }
}

impl std__initializer_list_pair_span_const_u8_member_c3f99 {
    #[inline]
    pub unsafe fn begin(self) -> *const __Cr_pair_span_const_u8_member_220ec { self.__begin_ }
}

impl std__initializer_list_pair_span_const_u8_member_d4336 {
    #[inline]
    pub unsafe fn begin(self) -> *const __Cr_pair_span_const_u8_member_1bc98 { self.__begin_ }
}

impl std__initializer_list_pair_span_const_u8_member_fb88b {
    #[inline]
    pub unsafe fn begin(self) -> *const __Cr_pair_span_const_u8_member_022b3 { self.__begin_ }
}

impl initializer_list_a159 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_InstanceType_2abb { self.__begin_ }
}

impl initializer_list_pair_InstanceType_MapRef {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_InstanceType_MapRef { self.__begin_ }
}

impl initializer_list_pair_MachineType_Node_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_MachineType_Node_ptr { self.__begin_ }
}

impl initializer_list_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_Tagged_String__i32 { self.__begin_ }
}

impl initializer_list_eefb {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_OpIndex_MemoryRepresentation { self.__begin_ }
}

impl initializer_list_6935 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_CompilationPhase_31b6 { self.__begin_ }
}

impl initializer_list_13e5 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_CompilationEvent_const_i8_ptr { self.__begin_ }
}

impl initializer_list_string_view {
    #[inline]
    pub unsafe fn begin(self) -> *const string_view { self.__begin_ }
}

impl initializer_list_bc15 {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_const_i8_ptr_601b { self.__begin_ }
}

impl initializer_list_79bd {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_const_i8_ptr_0dbc { self.__begin_ }
}

impl initializer_list_429d {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_const_i8_ptr_a2e1 { self.__begin_ }
}

impl initializer_list_34d4 {
    #[inline]
    pub unsafe fn begin(self) -> *const tuple_InstanceType_Label_ptr_Distance { self.__begin_ }
}

impl initializer_list_vector_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *const vector_u8 { self.__begin_ }
}

impl initializer_list_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *const u8 { self.__begin_ }
}

impl initializer_list_u32 {
    #[inline]
    pub unsafe fn begin(self) -> *const u32 { self.__begin_ }
}

impl initializer_list_usize {
    #[inline]
    pub unsafe fn begin(self) -> *const usize { self.__begin_ }
}

impl initializer_list_UseCounterFeature {
    #[inline]
    pub unsafe fn begin(self) -> *const Isolate_UseCounterFeature { self.__begin_ }
}

impl initializer_list_AddressRegion {
    #[inline]
    pub unsafe fn begin(self) -> *const AddressRegion { self.__begin_ }
}

impl initializer_list_Vector_const_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *const Vector_const_u8 { self.__begin_ }
}

impl initializer_list_PatternItem {
    #[inline]
    pub unsafe fn begin(self) -> *const PatternItem { self.__begin_ }
}

impl initializer_list_PatternMap {
    #[inline]
    pub unsafe fn begin(self) -> *const PatternMap { self.__begin_ }
}

impl initializer_list_DirectHandle_Object {
    #[inline]
    pub unsafe fn begin(self) -> *const DirectHandle_Object { self.__begin_ }
}

impl initializer_list_ElementsKind {
    #[inline]
    pub unsafe fn begin(self) -> *const ElementsKind { self.__begin_ }
}

impl initializer_list_IsolateExecutionModeFlag {
    #[inline]
    pub unsafe fn begin(self) -> *const IsolateExecutionModeFlag { self.__begin_ }
}

impl initializer_list_MachineRepresentation {
    #[inline]
    pub unsafe fn begin(self) -> *const MachineRepresentation { self.__begin_ }
}

impl initializer_list_MachineType {
    #[inline]
    pub unsafe fn begin(self) -> *const MachineType { self.__begin_ }
}

impl initializer_list_Register_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Register { self.__begin_ }
}

impl initializer_list_Register {
    #[inline]
    pub unsafe fn begin(self) -> *const Register { self.__begin_ }
}

impl initializer_list_SerializeEmbedderFieldsCallback {
    #[inline]
    pub unsafe fn begin(self) -> *const SerializeEmbedderFieldsCallback { self.__begin_ }
}

impl initializer_list_SpeculationMode {
    #[inline]
    pub unsafe fn begin(self) -> *const SpeculationMode { self.__begin_ }
}

impl std__initializer_list_Type_dbb81 {
    #[inline]
    pub unsafe fn begin(self) -> *const StackFrame_Type { self.__begin_ }
}

impl initializer_list_TNode_Object {
    #[inline]
    pub unsafe fn begin(self) -> *const TNode_Object { self.__begin_ }
}

impl initializer_list_Tagged_Context {
    #[inline]
    pub unsafe fn begin(self) -> *const Tagged_Context { self.__begin_ }
}

impl initializer_list_Tagged_String_ {
    #[inline]
    pub unsafe fn begin(self) -> *const Tagged_String_ { self.__begin_ }
}

impl initializer_list_XMMRegister {
    #[inline]
    pub unsafe fn begin(self) -> *const XMMRegister { self.__begin_ }
}

impl initializer_list_LiveRange_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut LiveRange { self.__begin_ }
}

impl initializer_list_Flag {
    #[inline]
    pub unsafe fn begin(self) -> *const MachineOperatorBuilder_Flag { self.__begin_ }
}

impl initializer_list_MapRef {
    #[inline]
    pub unsafe fn begin(self) -> *const MapRef { self.__begin_ }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Node { self.__begin_ }
}

impl std__initializer_list_Type_7e33d {
    #[inline]
    pub unsafe fn begin(self) -> *const Type { self.__begin_ }
}

impl initializer_list_Block_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Block { self.__begin_ }
}

impl initializer_list_MemoryRepresentation {
    #[inline]
    pub unsafe fn begin(self) -> *const MemoryRepresentation { self.__begin_ }
}

impl initializer_list_OpIndex {
    #[inline]
    pub unsafe fn begin(self) -> *const OpIndex { self.__begin_ }
}

impl initializer_list_RegisterRepresentation {
    #[inline]
    pub unsafe fn begin(self) -> *const RegisterRepresentation { self.__begin_ }
}

impl std__initializer_list_Snapshot_a381a {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_bool_Snapshot { self.__begin_ }
}

impl std__initializer_list_Snapshot_947fb {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_MapMaskAndOr_Snapshot { self.__begin_ }
}

impl std__initializer_list_Snapshot_0004d {
    #[inline]
    pub unsafe fn begin(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_dc086 { self.__begin_ }
}

impl std__initializer_list_Snapshot_cb2d3 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_OpIndex_VariableData_Snapshot { self.__begin_ }
}

impl std__initializer_list_Snapshot_25195 {
    #[inline]
    pub unsafe fn begin(self) -> *const turboshaft_SnapshotTable_OpIndex_KeyData_Snapshot_f5172 { self.__begin_ }
}

impl std__initializer_list_Snapshot_a8170 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_8e6a_Snapshot { self.__begin_ }
}

impl std__initializer_list_Snapshot_7f4a8 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_ValueNode_ptr_Snapshot { self.__begin_ }
}

impl std__initializer_list_Snapshot_5658b {
    #[inline]
    pub unsafe fn begin(self) -> *const FieldValuesTable_Snapshot { self.__begin_ }
}

impl std__initializer_list_Snapshot_e85c6 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_ValueType_Snapshot { self.__begin_ }
}

impl initializer_list_V_Any {
    #[inline]
    pub unsafe fn begin(self) -> *const V_Any { self.__begin_ }
}

impl std__initializer_list_Value_08770 {
    #[inline]
    pub unsafe fn begin(self) -> *const Value { self.__begin_ }
}

impl initializer_list_BasicBlock_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut BasicBlock { self.__begin_ }
}

impl initializer_list_NodeType {
    #[inline]
    pub unsafe fn begin(self) -> *const NodeType { self.__begin_ }
}

impl std__initializer_list_Variable_ptr_efc17 {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut SubgraphBase_3fd1_Variable { self.__begin_ }
}

impl std__initializer_list_Variable_ptr_ba084 {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut SubgraphBase_56a2_Variable { self.__begin_ }
}

impl initializer_list_UseRepresentation {
    #[inline]
    pub unsafe fn begin(self) -> *const UseRepresentation { self.__begin_ }
}

impl initializer_list_ValueNode_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut ValueNode { self.__begin_ }
}

impl initializer_list_const_ValueNode_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut ValueNode { self.__begin_ }
}

impl std__initializer_list_Value_e173b {
    #[inline]
    pub unsafe fn begin(self) -> *const crate::src::wasm::turboshaft_graph_interface::Value { self.__begin_ }
}

impl initializer_list_CompilationEvent {
    #[inline]
    pub unsafe fn begin(self) -> *const CompilationEvent { self.__begin_ }
}

impl initializer_list_LiftoffRegister {
    #[inline]
    pub unsafe fn begin(self) -> *const LiftoffRegister { self.__begin_ }
}

impl initializer_list_LiftoffVarState {
    #[inline]
    pub unsafe fn begin(self) -> *const LiftoffVarState { self.__begin_ }
}

impl initializer_list_ValueBase_FullValidationTag {
    #[inline]
    pub unsafe fn begin(self) -> *const ValueBase_FullValidationTag { self.__begin_ }
}

impl initializer_list_ValueBase_NoValidationTag {
    #[inline]
    pub unsafe fn begin(self) -> *const ValueBase_NoValidationTag { self.__begin_ }
}

impl initializer_list_ValueKind {
    #[inline]
    pub unsafe fn begin(self) -> *const ValueKind { self.__begin_ }
}

impl initializer_list_ValueType {
    #[inline]
    pub unsafe fn begin(self) -> *const ValueType { self.__begin_ }
}

impl initializer_list_ValueTypeBase {
    #[inline]
    pub unsafe fn begin(self) -> *const ValueTypeBase { self.__begin_ }
}

impl initializer_list_WasmInitExpr {
    #[inline]
    pub unsafe fn begin(self) -> *const WasmInitExpr { self.__begin_ }
}

impl initializer_list_void_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut rt::c_void { self.__begin_ }
}

impl initializer_list_u16 {
    #[inline]
    pub unsafe fn end(self) -> *const u16 { self.__begin_.add(self.__size_) }
}

impl initializer_list_i8 {
    #[inline]
    pub unsafe fn end(self) -> *const i8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_const_CompilationDependency_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *const CompilationDependency { self.__begin_.add(self.__size_) }
}

impl initializer_list_const_OpIndex {
    #[inline]
    pub unsafe fn end(self) -> *const OpIndex { self.__begin_.add(self.__size_) }
}

impl initializer_list_const_ValueType {
    #[inline]
    pub unsafe fn end(self) -> *const ValueType { self.__begin_.add(self.__size_) }
}

impl initializer_list_f64 {
    #[inline]
    pub unsafe fn end(self) -> *const f64 { self.__begin_.add(self.__size_) }
}

impl initializer_list_f32 {
    #[inline]
    pub unsafe fn end(self) -> *const f32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_span_const_u8_span_const_u8 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_span_const_u8_span_const_u8 { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_pair_span_const_u8_member_d52b5 {
    #[inline]
    pub unsafe fn end(self) -> *const __Cr_pair_span_const_u8_member_5423f { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_pair_span_const_u8_member_d6240 {
    #[inline]
    pub unsafe fn end(self) -> *const __Cr_pair_span_const_u8_member_1a949 { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_pair_span_const_u8_member_7e808 {
    #[inline]
    pub unsafe fn end(self) -> *const __Cr_pair_span_const_u8_member_f376f { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_pair_span_const_u8_member_c3f99 {
    #[inline]
    pub unsafe fn end(self) -> *const __Cr_pair_span_const_u8_member_220ec { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_pair_span_const_u8_member_d4336 {
    #[inline]
    pub unsafe fn end(self) -> *const __Cr_pair_span_const_u8_member_1bc98 { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_pair_span_const_u8_member_fb88b {
    #[inline]
    pub unsafe fn end(self) -> *const __Cr_pair_span_const_u8_member_022b3 { self.__begin_.add(self.__size_) }
}

impl initializer_list_a159 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_InstanceType_2abb { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_InstanceType_MapRef {
    #[inline]
    pub unsafe fn end(self) -> *const pair_InstanceType_MapRef { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_MachineType_Node_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const pair_MachineType_Node_ptr { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_Tagged_String__i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_eefb {
    #[inline]
    pub unsafe fn end(self) -> *const pair_OpIndex_MemoryRepresentation { self.__begin_.add(self.__size_) }
}

impl initializer_list_6935 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_CompilationPhase_31b6 { self.__begin_.add(self.__size_) }
}

impl initializer_list_13e5 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_CompilationEvent_const_i8_ptr { self.__begin_.add(self.__size_) }
}

impl initializer_list_string_view {
    #[inline]
    pub unsafe fn end(self) -> *const string_view { self.__begin_.add(self.__size_) }
}

impl initializer_list_bc15 {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_const_i8_ptr_601b { self.__begin_.add(self.__size_) }
}

impl initializer_list_79bd {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_const_i8_ptr_0dbc { self.__begin_.add(self.__size_) }
}

impl initializer_list_429d {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_const_i8_ptr_a2e1 { self.__begin_.add(self.__size_) }
}

impl initializer_list_34d4 {
    #[inline]
    pub unsafe fn end(self) -> *const tuple_InstanceType_Label_ptr_Distance { self.__begin_.add(self.__size_) }
}

impl initializer_list_vector_u8 {
    #[inline]
    pub unsafe fn end(self) -> *const vector_u8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_u8 {
    #[inline]
    pub unsafe fn end(self) -> *const u8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_u32 {
    #[inline]
    pub unsafe fn end(self) -> *const u32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_usize {
    #[inline]
    pub unsafe fn end(self) -> *const usize { self.__begin_.add(self.__size_) }
}

impl initializer_list_AddressRegion {
    #[inline]
    pub unsafe fn end(self) -> *const AddressRegion { self.__begin_.add(self.__size_) }
}

impl initializer_list_Vector_const_u8 {
    #[inline]
    pub unsafe fn end(self) -> *const Vector_const_u8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_PatternItem {
    #[inline]
    pub unsafe fn end(self) -> *const PatternItem { self.__begin_.add(self.__size_) }
}

impl initializer_list_PatternMap {
    #[inline]
    pub unsafe fn end(self) -> *const PatternMap { self.__begin_.add(self.__size_) }
}

impl initializer_list_ElementsKind {
    #[inline]
    pub unsafe fn end(self) -> *const ElementsKind { self.__begin_.add(self.__size_) }
}

impl initializer_list_IsolateExecutionModeFlag {
    #[inline]
    pub unsafe fn end(self) -> *const IsolateExecutionModeFlag { self.__begin_.add(self.__size_) }
}

impl initializer_list_MachineRepresentation {
    #[inline]
    pub unsafe fn end(self) -> *const MachineRepresentation { self.__begin_.add(self.__size_) }
}

impl initializer_list_Register_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Register { self.__begin_.add(self.__size_) }
}

impl initializer_list_Register {
    #[inline]
    pub unsafe fn end(self) -> *const Register { self.__begin_.add(self.__size_) }
}

impl initializer_list_SerializeEmbedderFieldsCallback {
    #[inline]
    pub unsafe fn end(self) -> *const SerializeEmbedderFieldsCallback { self.__begin_.add(self.__size_) }
}

impl initializer_list_SpeculationMode {
    #[inline]
    pub unsafe fn end(self) -> *const SpeculationMode { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_Type_dbb81 {
    #[inline]
    pub unsafe fn end(self) -> *const StackFrame_Type { self.__begin_.add(self.__size_) }
}

impl initializer_list_TNode_Object {
    #[inline]
    pub unsafe fn end(self) -> *const TNode_Object { self.__begin_.add(self.__size_) }
}

impl initializer_list_Tagged_Context {
    #[inline]
    pub unsafe fn end(self) -> *const Tagged_Context { self.__begin_.add(self.__size_) }
}

impl initializer_list_Tagged_String_ {
    #[inline]
    pub unsafe fn end(self) -> *const Tagged_String_ { self.__begin_.add(self.__size_) }
}

impl initializer_list_XMMRegister {
    #[inline]
    pub unsafe fn end(self) -> *const XMMRegister { self.__begin_.add(self.__size_) }
}

impl initializer_list_LiveRange_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut LiveRange { self.__begin_.add(self.__size_) }
}

impl initializer_list_Flag {
    #[inline]
    pub unsafe fn end(self) -> *const MachineOperatorBuilder_Flag { self.__begin_.add(self.__size_) }
}

impl initializer_list_MapRef {
    #[inline]
    pub unsafe fn end(self) -> *const MapRef { self.__begin_.add(self.__size_) }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Node { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_Type_7e33d {
    #[inline]
    pub unsafe fn end(self) -> *const Type { self.__begin_.add(self.__size_) }
}

impl initializer_list_Block_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Block { self.__begin_.add(self.__size_) }
}

impl initializer_list_MemoryRepresentation {
    #[inline]
    pub unsafe fn end(self) -> *const MemoryRepresentation { self.__begin_.add(self.__size_) }
}

impl initializer_list_OpIndex {
    #[inline]
    pub unsafe fn end(self) -> *const OpIndex { self.__begin_.add(self.__size_) }
}

impl initializer_list_RegisterRepresentation {
    #[inline]
    pub unsafe fn end(self) -> *const RegisterRepresentation { self.__begin_.add(self.__size_) }
}

impl initializer_list_BasicBlock_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut BasicBlock { self.__begin_.add(self.__size_) }
}

impl initializer_list_NodeType {
    #[inline]
    pub unsafe fn end(self) -> *const NodeType { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_Variable_ptr_efc17 {
    #[inline]
    pub unsafe fn end(self) -> *const *mut SubgraphBase_3fd1_Variable { self.__begin_.add(self.__size_) }
}

impl std__initializer_list_Variable_ptr_ba084 {
    #[inline]
    pub unsafe fn end(self) -> *const *mut SubgraphBase_56a2_Variable { self.__begin_.add(self.__size_) }
}

impl initializer_list_UseRepresentation {
    #[inline]
    pub unsafe fn end(self) -> *const UseRepresentation { self.__begin_.add(self.__size_) }
}

impl initializer_list_ValueNode_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut ValueNode { self.__begin_.add(self.__size_) }
}

impl initializer_list_CompilationEvent {
    #[inline]
    pub unsafe fn end(self) -> *const CompilationEvent { self.__begin_.add(self.__size_) }
}

impl initializer_list_LiftoffRegister {
    #[inline]
    pub unsafe fn end(self) -> *const LiftoffRegister { self.__begin_.add(self.__size_) }
}

impl initializer_list_LiftoffVarState {
    #[inline]
    pub unsafe fn end(self) -> *const LiftoffVarState { self.__begin_.add(self.__size_) }
}

impl initializer_list_ValueType {
    #[inline]
    pub unsafe fn end(self) -> *const ValueType { self.__begin_.add(self.__size_) }
}

impl initializer_list_WasmInitExpr {
    #[inline]
    pub unsafe fn end(self) -> *const WasmInitExpr { self.__begin_.add(self.__size_) }
}
