// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation, machine_semantic};
use crate::src::codegen::tnode::{
    BoolT, CppHeapPointerHandleT, CppHeapPointerT, ExternalPointerHandleT, ExternalPointerT, Float16RawBitsT, Int16T,
    Int32T, Int64T, Int8T, IntPtrT, JSDispatchHandleT, MachineRepresentationOf_ExternalReference, SandboxedPtrT,
    Simd128T, TNode_0ae0, TNode_Boolean, TNode_BytecodeArray, TNode_Code, TNode_Context, TNode_False,
    TNode_FeedbackCell, TNode_FixedArray, TNode_FixedArrayBase, TNode_Float64T, TNode_HeapNumber, TNode_HeapObject,
    TNode_Hole, TNode_Int32T, TNode_Int64T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSArray,
    TNode_JSDispatchHandleT, TNode_JSFunction, TNode_JSObject, TNode_JSPromise, TNode_JSTypedArray, TNode_Map,
    TNode_MaybeObject, TNode_Null, TNode_Number, TNode_Object, TNode_Oddball, TNode_PairT_Int32T_BoolT,
    TNode_PairT_IntPtrT_BoolT, TNode_PairT_Word32T_Word32T, TNode_RawPtrT, TNode_ScopeInfo, TNode_Smi, TNode_String_,
    TNode_TaggedIndex, TNode_True, TNode_Uint16T, TNode_Uint32T, TNode_Uint64T, TNode_Uint8T, TNode_UintPtrT,
    TNode_Undefined, TNode_Word32T, TNode_Word64T, TNode_WordT, TrustedPointerHandleT, Uint16T, Uint32T, Uint64T,
    Uint8T, UintPtrT, Word32T, WordT,
};
use crate::src::compiler::node::Node;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_BoolT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_CppHeapPointerHandleT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_CppHeapPointerT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ExternalPointerHandleT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ExternalPointerT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Float16RawBitsT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Int16T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Int32T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Int64T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Int8T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_IntPtrT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSDispatchHandleT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_SandboxedPtrT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Simd128T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_TrustedPointerHandleT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Uint16T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Uint32T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Uint64T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Uint8T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_UintPtrT {
    pub _empty: u8,
}

impl MachineTypeOf_BoolT {
    pub const value: MachineType = BoolT::kMachineType;
}

impl MachineTypeOf_CppHeapPointerHandleT {
    pub const value: MachineType = CppHeapPointerHandleT::kMachineType;
}

impl MachineTypeOf_CppHeapPointerT {
    pub const value: MachineType = CppHeapPointerT::kMachineType;
}

impl MachineTypeOf_ExternalPointerHandleT {
    pub const value: MachineType = ExternalPointerHandleT::kMachineType;
}

impl MachineTypeOf_ExternalPointerT {
    pub const value: MachineType = ExternalPointerT::kMachineType;
}

impl MachineTypeOf_Float16RawBitsT {
    pub const value: MachineType = Float16RawBitsT::kMachineType;
}

impl MachineTypeOf_Int16T {
    pub const value: MachineType = Int16T::kMachineType;
}

impl MachineTypeOf_Int32T {
    pub const value: MachineType = Int32T::kMachineType;
}

impl MachineTypeOf_Int64T {
    pub const value: MachineType = Int64T::kMachineType;
}

impl MachineTypeOf_Int8T {
    pub const value: MachineType = Int8T::kMachineType;
}

impl MachineTypeOf_IntPtrT {
    pub const value: MachineType = IntPtrT::kMachineType;
}

impl MachineTypeOf_JSDispatchHandleT {
    pub const value: MachineType = JSDispatchHandleT::kMachineType;
}

impl MachineTypeOf_SandboxedPtrT {
    pub const value: MachineType = SandboxedPtrT::kMachineType;
}

impl MachineTypeOf_Simd128T {
    pub const value: MachineType = Simd128T::kMachineType;
}

impl MachineTypeOf_TrustedPointerHandleT {
    pub const value: MachineType = TrustedPointerHandleT::kMachineType;
}

impl MachineTypeOf_Uint16T {
    pub const value: MachineType = Uint16T::kMachineType;
}

impl MachineTypeOf_Uint32T {
    pub const value: MachineType = Uint32T::kMachineType;
}

impl MachineTypeOf_Uint64T {
    pub const value: MachineType = Uint64T::kMachineType;
}

impl MachineTypeOf_Uint8T {
    pub const value: MachineType = Uint8T::kMachineType;
}

impl MachineTypeOf_UintPtrT {
    pub const value: MachineType = UintPtrT::kMachineType;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_AsyncGeneratorRequest {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Boolean {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ByteArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_BytecodeWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Cell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ClosureFeedbackCellArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Context {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_CppGCManagedBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_DescriptorArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_EnumCache {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_FeedbackCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_FixedArrayBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Foreign {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_InterceptorInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_InternalizedString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSArrayBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSFinalizationRegistry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSGeneratorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSGlobalProxy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSPromise {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSReceiver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Name {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_NameToIndexHashTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_NativeContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ObjectBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ObjectHashTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_OrderedHashMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_OrderedHashSet {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_PreparseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_PromiseCapability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_RegExpDataWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_RegExpMatchInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Script {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_SharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_StackTraceInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_TurbofanType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_WasmCustomMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_WasmFuncRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_WasmModuleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_WasmStackObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_WeakArrayList {
    pub _empty: u8,
}

impl MachineTypeOf_ArrayList {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_AsyncGeneratorRequest {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Boolean {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_ByteArray {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_BytecodeWrapper {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Cell {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_ClosureFeedbackCellArray {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Context {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_CppGCManagedBase {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_DescriptorArray {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_EnumCache {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_FeedbackCell {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_FixedArray {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_FixedArrayBase {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Foreign {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_InterceptorInfo {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_InternalizedString {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSArray {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSArrayBuffer {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSFinalizationRegistry {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSFunction {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSGeneratorObject {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSGlobalProxy {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSObject {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSPromise {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSReceiver {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Map {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Module {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Name {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_NameToIndexHashTable {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_NativeContext {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_ObjectBoilerplateDescription {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_ObjectHashTable {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_OrderedHashMap {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_OrderedHashSet {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_PreparseData {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_PromiseCapability {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_RegExpDataWrapper {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_RegExpMatchInfo {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_ScopeInfo {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Script {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_SharedFunctionInfo {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_StackTraceInfo {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_String_ {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_TurbofanType {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_WasmCustomMap {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_WasmFuncRef {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_WasmModuleObject {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_WasmStackObject {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_WeakArrayList {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_AccessCheckInfo_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_6340 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_ArrayList_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_a328 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_3c6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_8627 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_3107 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_3005 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_258f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ebb3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_1344 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_ByteArray_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_ByteArray_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Cell_Smi_Weak_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Cell_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Cell_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_17e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Code_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_CoverageInfo_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_CppGCManagedBase_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_DescriptorArray_WasmStruct {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_fcb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_b499 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_FixedArray_Smi_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_FixedArray_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_FixedArray_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_c59b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_FixedDoubleArray_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Foreign_Smi_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_c0c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_eaff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_HeapNumber_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_f92a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_efa2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_InterceptorInfo_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_JSArrayBuffer_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_6e26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_b1e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSCallable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_4837 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ba44 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_JSFunction_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_JSFunction_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_0c7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_JSObject_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSObjectOrUndefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_8182 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_JSPromise_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_JSProxy_Null {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSPrototype {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_472d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_JSReceiver_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_LoadHandler_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_b23c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Map_WeakArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Name_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Null_WasmCustomMapWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Null_Weak_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_7851 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_PromiseReaction_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_80f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_ScopeInfo_Smi_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_ScopeInfo_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Script_SharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Script_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_SharedFunctionInfo_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_f9b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_JSAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Number {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_MaybeObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_f0a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Smi_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Smi_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Smi_WeakArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_SourceTextModule_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_StackTraceInfo_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_String__Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Undefined_WeakArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Union_Undefined_WeakCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_cb82 {
    pub _empty: u8,
}

impl MachineTypeOf_Union_AccessCheckInfo_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_6340 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_ArrayList_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_a328 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_3c6f {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_8627 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_3107 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_3005 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_258f {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_ebb3 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_1344 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_ByteArray_FixedArray {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_ByteArray_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Cell_Smi_Weak_HeapObject {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Cell_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Cell_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_17e9 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Code_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_CoverageInfo_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_CppGCManagedBase_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_DescriptorArray_WasmStruct {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_fcb2 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_b499 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_FixedArray_Smi_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_FixedArray_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_FixedArray_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_c59b {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_FixedDoubleArray_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Foreign_Smi_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_c0c5 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_eaff {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_HeapNumber_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_f92a {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_efa2 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_InterceptorInfo_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_JSArrayBuffer_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_6e26 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_b1e5 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSCallable {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_4837 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_ba44 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_JSFunction_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_JSFunction_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_0c7e {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_JSObject_TheHole {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSObjectOrUndefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_8182 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_JSPromise_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_JSProxy_Null {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSPrototype {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_472d {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_JSReceiver_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_LoadHandler_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_b23c {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Map_WeakArrayList {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Name_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Null_WasmCustomMapWrapper {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Null_Weak_HeapObject {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_7851 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_PromiseReaction_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_80f9 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_ScopeInfo_Smi_String_ {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_ScopeInfo_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Script_SharedFunctionInfo {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Script_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_SharedFunctionInfo_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_f9b5 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_JSAny {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Number {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_MaybeObject {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_f0a8 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Smi_TheHole {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Smi_Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Smi_WeakArrayList {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_SourceTextModule_TheHole {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_StackTraceInfo_TheHole {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_String__Undefined {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Undefined_WeakArrayList {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_Union_Undefined_WeakCell {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

impl MachineTypeOf_cb82 {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Word32T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_WordT {
    pub _empty: u8,
}

impl MachineRepresentationOf_Word32T {
    pub const value: MachineRepresentation = Word32T::kMachineRepresentation;
}

impl MachineRepresentationOf_WordT {
    pub const value: MachineRepresentation = WordT::kMachineRepresentation;
}

// If T defines kMachineType, then we take the machine representation from
// there.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_BoolT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_CppHeapPointerT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ExternalPointerHandleT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ExternalPointerT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Float32T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Float64T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Int16T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Int32T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_IntPtrT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSDispatchHandleT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_SandboxedPtrT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_TrustedPointerHandleT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Uint16T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Uint32T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Uint64T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Uint8T {
    pub _empty: u8,
}

impl MachineRepresentationOf_BoolT {
    pub const value: MachineRepresentation = machine_representation::kWord32;
}

impl MachineRepresentationOf_CppHeapPointerT {
    pub const value: MachineRepresentation = machine_representation::kWord32;
}

impl MachineRepresentationOf_ExternalPointerHandleT {
    pub const value: MachineRepresentation = machine_representation::kWord32;
}

impl MachineRepresentationOf_ExternalPointerT {
    pub const value: MachineRepresentation = machine_representation::kWord32;
}

impl MachineRepresentationOf_Float32T {
    pub const value: MachineRepresentation = machine_representation::kFloat32;
}

impl MachineRepresentationOf_Float64T {
    pub const value: MachineRepresentation = machine_representation::kFloat64;
}

impl MachineRepresentationOf_Int16T {
    pub const value: MachineRepresentation = machine_representation::kWord16;
}

impl MachineRepresentationOf_Int32T {
    pub const value: MachineRepresentation = machine_representation::kWord32;
}

impl MachineRepresentationOf_IntPtrT {
    pub const value: MachineRepresentation = machine_representation::kWord64;
}

impl MachineRepresentationOf_JSDispatchHandleT {
    pub const value: MachineRepresentation = machine_representation::kWord32;
}

impl MachineRepresentationOf_SandboxedPtrT {
    pub const value: MachineRepresentation = machine_representation::kSandboxedPointer;
}

impl MachineRepresentationOf_TrustedPointerHandleT {
    pub const value: MachineRepresentation = machine_representation::kWord32;
}

impl MachineRepresentationOf_Uint16T {
    pub const value: MachineRepresentation = machine_representation::kWord16;
}

impl MachineRepresentationOf_Uint32T {
    pub const value: MachineRepresentation = machine_representation::kWord32;
}

impl MachineRepresentationOf_Uint64T {
    pub const value: MachineRepresentation = machine_representation::kWord64;
}

impl MachineRepresentationOf_Uint8T {
    pub const value: MachineRepresentation = machine_representation::kWord8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_AllocationSite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_BigInt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ByteArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_BytecodeArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_BytecodeWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Cell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ClosureFeedbackCellArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Code {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Context {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_CppGCManagedBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_DescriptorArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_EnumCache {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_FeedbackCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_FixedArrayBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Foreign {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_InterceptorInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_InternalizedString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSArrayBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSFinalizationRegistry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSGeneratorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSGlobalProxy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSPromise {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSReceiver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSRegExp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Name {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_NameToIndexHashTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_NativeContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ObjectBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ObjectHashTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Oddball {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_OrderedHashMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_OrderedHashSet {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_PreparseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ReadOnly_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_RegExpDataWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_RegExpMatchInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Script {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_SharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_StackTraceInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_TurbofanType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_AccessCheckInfo_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_ArrayList_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_7dc8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_dcbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_c7a4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_a933 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_b16e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_26f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_c66a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_d7ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_ByteArray_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_ByteArray_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Cell_Smi_Weak_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Cell_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Cell_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_4dce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Code_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_CoverageInfo_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_CppGCManagedBase_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_DescriptorArray_WasmStruct {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_f009 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ce83 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_FixedArray_PropertyArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_e8c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_FixedArray_Smi_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_FixedArray_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_FixedArray_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_6700 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Foreign_Smi_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_0c0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_4b68 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSAnyNotSmi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_HeapNumber_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_0920 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_66bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_InterceptorInfo_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_JSArrayBuffer_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_65ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_0025 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSCallable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_add9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_e95d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_JSFunction_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_JSFunction_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_4a64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_JSObject_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSObjectOrUndefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_f278 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_JSPromise_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_JSProxy_Null {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_JSPrototype {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_5775 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_JSReceiver_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_LoadHandler_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_59b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Map_WeakArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Null_JSArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Null_WasmCustomMapWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Null_Weak_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_72a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_PromiseReaction_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_6986 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_ScopeInfo_Smi_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_ScopeInfo_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Script_SharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Script_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_SharedFunctionInfo_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_9468 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_5dda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Numeric {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_MaybeObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Smi_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Smi_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Smi_WeakArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_SourceTextModule_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_StackTraceInfo_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_String__Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Undefined_JSObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Undefined_WeakArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_Union_Undefined_WeakCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_dc95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_WasmCustomMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_WasmFuncRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_WasmModuleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_WasmStackObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_WeakArrayList {
    pub _empty: u8,
}

impl MachineRepresentationOf_AllocationSite {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_ArrayList {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_BigInt {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_ByteArray {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_BytecodeArray {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_BytecodeWrapper {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Cell {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_ClosureFeedbackCellArray {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Code {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Context {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_CppGCManagedBase {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_DescriptorArray {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_EnumCache {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_FeedbackCell {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_FixedArray {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_FixedArrayBase {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Foreign {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_HeapObject {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_InterceptorInfo {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_InternalizedString {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSArray {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSArrayBuffer {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSFinalizationRegistry {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSFunction {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSGeneratorObject {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSGlobalProxy {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSObject {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSPromise {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSReceiver {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSRegExp {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Map {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Module {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Name {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_NameToIndexHashTable {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_NativeContext {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_ObjectBoilerplateDescription {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_ObjectHashTable {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Oddball {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_OrderedHashMap {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_OrderedHashSet {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_PreparseData {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_ReadOnly_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_RegExpDataWrapper {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_RegExpMatchInfo {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_ScopeInfo {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Script {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_SharedFunctionInfo {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Smi {
    pub const value: MachineRepresentation = machine_representation::kTaggedSigned;
}

impl MachineRepresentationOf_StackTraceInfo {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_TheHole {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_TurbofanType {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_AccessCheckInfo_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_ArrayList_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_7dc8 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_dcbe {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_c7a4 {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_a933 {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_b16e {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_26f8 {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_c66a {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_d7ce {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_ByteArray_FixedArray {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_ByteArray_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_Cell_Smi_Weak_HeapObject {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_Cell_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_Cell_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_4dce {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_Code_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_CoverageInfo_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_CppGCManagedBase_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_DescriptorArray_WasmStruct {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_f009 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_ce83 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_FixedArray_PropertyArray {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_e8c6 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_FixedArray_Smi_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_FixedArray_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_FixedArray_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_6700 {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_Foreign_Smi_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_0c0e {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_4b68 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSAnyNotSmi {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_HeapNumber_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_0920 {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_66bc {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_InterceptorInfo_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_JSArrayBuffer_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_65ba {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_0025 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSCallable {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_add9 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_e95d {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_JSFunction_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_JSFunction_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_4a64 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_JSObject_TheHole {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSObjectOrUndefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_f278 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_JSPromise_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_JSProxy_Null {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_JSPrototype {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_5775 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_JSReceiver_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_LoadHandler_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_59b8 {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_Map_WeakArrayList {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_Null_JSArray {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_Null_WasmCustomMapWrapper {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_Null_Weak_HeapObject {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_72a5 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_PromiseReaction_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_6986 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_ScopeInfo_Smi_String_ {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_ScopeInfo_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_Script_SharedFunctionInfo {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_Script_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_SharedFunctionInfo_Smi {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_9468 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_5dda {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Numeric {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_MaybeObject {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_Smi_TheHole {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_Smi_Undefined {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_Smi_WeakArrayList {
    pub const value: MachineRepresentation = machine_representation::kTagged;
}

impl MachineRepresentationOf_Union_SourceTextModule_TheHole {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_StackTraceInfo_TheHole {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_String__Undefined {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_Undefined_JSObject {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_Undefined_WeakArrayList {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_Union_Undefined_WeakCell {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_dc95 {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_WasmCustomMap {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_WasmFuncRef {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_WasmModuleObject {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_WasmStackObject {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

impl MachineRepresentationOf_WeakArrayList {
    pub const value: MachineRepresentation = machine_representation::kTaggedPointer;
}

pub const PhiMachineRepresentationOf_AllocationSite: MachineRepresentation =
    MachineRepresentationOf_AllocationSite::value;

pub const PhiMachineRepresentationOf_ArrayList: MachineRepresentation = MachineRepresentationOf_ArrayList::value;

pub const PhiMachineRepresentationOf_BigInt: MachineRepresentation = MachineRepresentationOf_BigInt::value;

pub const PhiMachineRepresentationOf_BoolT: MachineRepresentation = machine_representation::kWord32;

pub const PhiMachineRepresentationOf_BytecodeArray: MachineRepresentation =
    MachineRepresentationOf_BytecodeArray::value;

pub const PhiMachineRepresentationOf_Code: MachineRepresentation = MachineRepresentationOf_Code::value;

pub const PhiMachineRepresentationOf_Context: MachineRepresentation = MachineRepresentationOf_Context::value;

pub const PhiMachineRepresentationOf_DescriptorArray: MachineRepresentation =
    MachineRepresentationOf_DescriptorArray::value;

pub const PhiMachineRepresentationOf_ExternalReference: MachineRepresentation =
    MachineRepresentationOf_ExternalReference::value;

pub const PhiMachineRepresentationOf_FixedArray: MachineRepresentation = MachineRepresentationOf_FixedArray::value;

pub const PhiMachineRepresentationOf_FixedArrayBase: MachineRepresentation =
    MachineRepresentationOf_FixedArrayBase::value;

pub const PhiMachineRepresentationOf_Float16RawBitsT: MachineRepresentation = machine_representation::kWord32;

pub const PhiMachineRepresentationOf_Float32T: MachineRepresentation = MachineRepresentationOf_Float32T::value;

pub const PhiMachineRepresentationOf_Float64T: MachineRepresentation = MachineRepresentationOf_Float64T::value;

pub const PhiMachineRepresentationOf_HeapObject: MachineRepresentation = MachineRepresentationOf_HeapObject::value;

pub const PhiMachineRepresentationOf_Int32T: MachineRepresentation = machine_representation::kWord32;

pub const PhiMachineRepresentationOf_IntPtrT: MachineRepresentation = MachineRepresentationOf_IntPtrT::value;

pub const PhiMachineRepresentationOf_JSArray: MachineRepresentation = MachineRepresentationOf_JSArray::value;

pub const PhiMachineRepresentationOf_JSFunction: MachineRepresentation = MachineRepresentationOf_JSFunction::value;

pub const PhiMachineRepresentationOf_JSObject: MachineRepresentation = MachineRepresentationOf_JSObject::value;

pub const PhiMachineRepresentationOf_JSReceiver: MachineRepresentation = MachineRepresentationOf_JSReceiver::value;

pub const PhiMachineRepresentationOf_JSRegExp: MachineRepresentation = MachineRepresentationOf_JSRegExp::value;

pub const PhiMachineRepresentationOf_Map: MachineRepresentation = MachineRepresentationOf_Map::value;

pub const PhiMachineRepresentationOf_Name: MachineRepresentation = MachineRepresentationOf_Name::value;

pub const PhiMachineRepresentationOf_NativeContext: MachineRepresentation =
    MachineRepresentationOf_NativeContext::value;

pub const PhiMachineRepresentationOf_OrderedHashMap: MachineRepresentation =
    MachineRepresentationOf_OrderedHashMap::value;

pub const PhiMachineRepresentationOf_OrderedHashSet: MachineRepresentation =
    MachineRepresentationOf_OrderedHashSet::value;

pub const PhiMachineRepresentationOf_RegExpMatchInfo: MachineRepresentation =
    MachineRepresentationOf_RegExpMatchInfo::value;

pub const PhiMachineRepresentationOf_Smi: MachineRepresentation = MachineRepresentationOf_Smi::value;

pub const PhiMachineRepresentationOf_TrustedPointerHandleT: MachineRepresentation = machine_representation::kWord32;

pub const PhiMachineRepresentationOf_Uint16T: MachineRepresentation = machine_representation::kWord32;

pub const PhiMachineRepresentationOf_Uint32T: MachineRepresentation = machine_representation::kWord32;

pub const PhiMachineRepresentationOf_Uint8T: MachineRepresentation = machine_representation::kWord32;

pub const PhiMachineRepresentationOf_34a7: MachineRepresentation = MachineRepresentationOf_ce83::value;

pub const PhiMachineRepresentationOf_Union_FixedArray_PropertyArray: MachineRepresentation =
    MachineRepresentationOf_Union_FixedArray_PropertyArray::value;

pub const PhiMachineRepresentationOf_JSAnyNotSmi: MachineRepresentation = MachineRepresentationOf_JSAnyNotSmi::value;

pub const PhiMachineRepresentationOf_Union_Null_JSArray: MachineRepresentation =
    MachineRepresentationOf_Union_Null_JSArray::value;

pub const PhiMachineRepresentationOf_ed91: MachineRepresentation = MachineRepresentationOf_5dda::value;

pub const PhiMachineRepresentationOf_Numeric: MachineRepresentation = MachineRepresentationOf_Numeric::value;

pub const PhiMachineRepresentationOf_MaybeObject: MachineRepresentation = MachineRepresentationOf_MaybeObject::value;

pub const PhiMachineRepresentationOf_Union_Undefined_JSObject: MachineRepresentation =
    MachineRepresentationOf_Union_Undefined_JSObject::value;

pub const PhiMachineRepresentationOf_WordT: MachineRepresentation = MachineRepresentationOf_WordT::value;

// TNode<T> is an SSA value with the static type tag T, which is one of the
// following:
//   - MaybeObject> represents the type of all tagged values, including weak
//     pointers.
//   - a subclass of internal::Object represents a non-weak tagged type.
//   - a subclass of internal::UntaggedT represents an untagged type
//   - ExternalReference
//   - PairT<T1, T2> for an operation returning two values, with types T1
//     and T2
//   - UnionOf<T1, T2, ...> represents a value of one of types T1, T2, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_AccessCheckInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_AccessorInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_AccessorPair {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_AdditiveSafeIntegerT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_AliasedArgumentsEntry {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_AllocationSite {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ArrayBoilerplateDescription {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ArrayList {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_AsyncGeneratorRequest {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_AsyncResumeTask {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_AtomRegExpData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_BigInt {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_BreakPoint {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_BreakPointInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ByteArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_BytecodeWrapper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_CallSiteInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_CallableTask {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_CallbackTask {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Cell {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ClassBoilerplate {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ClearedWeakValue {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ClosureFeedbackCellArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_CodeWrapper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ConsString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ContextCell {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_CoverageInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_CppGCManagedBase {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_CppHeapExternalObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_CppHeapPointerHandleT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_CppHeapPointerT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_DataHandler {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_DebugInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_DebugScriptScopeInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_DescriptorArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_DictionaryTemplateInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_DoubleStringCache {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_EmbedderDataArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_EnumCache {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_EphemeronHashTable {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ErrorStackData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ExposedTrustedObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ExtendedMap {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ExternalOneByteString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ExternalPointerHandleT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ExternalPointerT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ExternalString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ExternalTwoByteString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_FeedbackMetadata {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_FeedbackVector {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_FixedDoubleArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ForInEnumeratorHolder {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Foreign {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_FunctionTemplateInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_FunctionTemplateRareData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_GlobalDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_HashTableBase {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Int16T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Int8T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_InterceptorInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_InternalizedString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_InterpreterData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_IrRegExpData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSAPIObjectWithEmbedderSlots {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSArgumentsObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSArrayBuffer {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSArrayIterator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSAsyncFromSyncIterator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSAsyncFunctionObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSAsyncGeneratorObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSBoundFunction {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSCollator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSCollection {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSCollectionIterator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSDataViewOrRabGsabDataView {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSDate {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSDateTimeFormat {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSDisplayNames {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSDisposableStackBase {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSDurationFormat {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSExternalObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSFinalizationRegistry {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSFunctionWithPrototype {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSGeneratorObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSGlobalObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSGlobalProxy {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSInterceptorMap {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorConcatHelper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorDropHelper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorFilterHelper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorFlatMapHelper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorHelper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorHelperSimple {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorMapHelper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorTakeHelper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorZipHelper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSIteratorZipKeyedHelper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSListFormat {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSLocale {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSMap {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSMapIterator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSMessageObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSModuleNamespace {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSNumberFormat {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSPluralRules {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSPrimitiveWrapper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSProxy {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSReceiver {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSRegExp {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSRegExpResult {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSRegExpResultIndices {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSRegExpStringIterator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSRelativeTimeFormat {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSSegmentDataObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_7a97 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSSegmentIterator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSSegmenter {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSSegments {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSSet {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSSetIterator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSShadowRealm {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSSpecialObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSStringIterator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSTemporalDuration {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSTemporalInstant {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSTemporalPlainDate {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSTemporalPlainDateTime {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSTemporalPlainMonthDay {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSTemporalPlainTime {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSTemporalPlainYearMonth {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSTemporalZonedDateTime {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSV8BreakIterator {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSValidIteratorWrapper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSWeakCollection {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSWeakMap {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSWeakRef {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSWeakSet {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSWrappedFunction {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_MegaDomHandler {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Microtask {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Module {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ModuleRequest {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Name {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_NameDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_NameToIndexHashTable {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_NativeContext {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_NumberDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ObjectBoilerplateDescription {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ObjectHashTable {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ObjectTemplateInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_OnHeapBasicBlockProfilerData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_OrderedHashMap {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_OrderedHashSet {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_OrderedNameDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PairT_Object_Object {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PairT_Object_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PreparseData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PromiseCapability {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PromiseHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PromiseReaction {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PromiseReactionJobTask {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PromiseResolveThenableJobTask {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PropertyArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PropertyCell {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PropertyDescriptorObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ProtectedFixedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ProtectedWeakFixedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PrototypeInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_PrototypeSharedClosureInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_RawPtr_Uint16T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_RawPtr_Uint64T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_RawPtr_Uint8T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_ArrayList {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_ByteArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_ContextCell {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_False {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_FixedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_HashTableHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_HeapNumber {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_InternalizedString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_Map {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_NameDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_Null {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_NumberDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_OrderedHashSet {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_OrderedNameDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_PromiseHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_PropertyCellHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_ScopeInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_StaleRegister {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_SwissNameDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_Symbol {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_TdzHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_TheHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_True {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_UninitializedHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_WasmNull {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ReadOnly_WeakArrayList {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_RegExpBoilerplateDescription {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_RegExpData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_RegExpDataWrapper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_RegExpMatchInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SandboxedPtrT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Script {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ScriptContextTable {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ScriptOrModule {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SeqOneByteString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SeqTwoByteString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SharedFunctionInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SharedFunctionInfoWrapper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Simd128T {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SimpleNameDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SlicedString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SloppyArgumentsElements {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SmallOrderedHashMap {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SmallOrderedHashSet {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SmallOrderedNameDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SmiStringCache {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SortState {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SourceTextModule {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SourceTextModuleInfoEntry {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_StackFrameInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_StackTraceInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_StoreHandler {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SwissNameDictionary {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Symbol {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_SyntheticModule {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TdzHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TemplateInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TemplateInfoWithProperties {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TemplateLiteralObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TemplateObjectDescription {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TheHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_ThinString {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TransitionArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TrustedByteArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TrustedFixedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TrustedFixedArrayBase {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TrustedForeign {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TrustedObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TrustedPointerHandleT {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TrustedWeakFixedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurbofanBitsetType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurbofanHeapConstantType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurbofanOtherNumberConstantType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurbofanRangeType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurbofanType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurbofanUnionType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurboshaftFloat64RangeType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurboshaftFloat64SetType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurboshaftFloat64Type {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurboshaftWord32RangeType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurboshaftWord32SetType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurboshaftWord64RangeType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_TurboshaftWord64SetType {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_UncompiledData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_UncompiledDataWithPreparseData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_fecd {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_98f4 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_UninitializedHeapNumber {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_AccessCheckInfo_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_1bba {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_ArrayList_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_1747 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_78c1 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_3a06 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_36bc {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_9d0c {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_7b04 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_9250 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_741b {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_7b30 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_e31f {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_3537 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_0bb9 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_ByteArray_FixedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_ByteArray_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Cell_Smi_Weak_HeapObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Cell_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Cell_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_4989 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Code_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_9b26 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_CoverageInfo_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_CppGCManagedBase_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_DescriptorArray_WasmStruct {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_3a19 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_FeedbackVector_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_51b6 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_b447 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_99aa {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_FixedArray_PropertyArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_231a {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_FixedArray_Smi_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_FixedArray_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_FixedArray_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_f673 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_FixedDoubleArray_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Foreign_Smi_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_3794 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_82bf {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSAnyNotSmi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_HeapNumber_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_7ba5 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_1df1 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_HeapObject_TaggedIndex {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_HeapObjectReference {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_9acf {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_InterceptorInfo_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_JSArrayBuffer_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_edde {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_86fa {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSCallable {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_a011 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_7419 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_JSFunction_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_JSFunction_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_JSMessageObject_TheHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_2846 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_JSObject_TheHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSObjectOrUndefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_d8df {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_JSPromise_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_JSProxy_Null {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_9c01 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_616a {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSPrototype {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_809c {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_JSReceiver_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_LoadHandler_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_2fbf {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Map_WeakArrayList {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Name_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Null_JSArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Null_JSReceiver {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Null_WasmCustomMapWrapper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Null_Weak_HeapObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_915d {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_PromiseReaction_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_9fc7 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_5144 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_ScopeInfo_Smi_String_ {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_ScopeInfo_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Script_SharedFunctionInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Script_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_SeqOneByteString_String_ {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_SeqTwoByteString_String_ {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_SharedFunctionInfo_Smi {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_4ac6 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Smi_Context {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_5217 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_JSAnyOrSharedFunctionInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_e828 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Numeric {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Smi_TheHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Smi_TrustedFixedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Smi_Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Smi_WeakArrayList {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_SourceTextModule_TheHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_StackTraceInfo_TheHole {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_String__Undefined {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_TheHole_JSMessageObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Undefined_FeedbackVector {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Undefined_JSObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Undefined_WeakArrayList {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Union_Undefined_WeakCell {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_71d7 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_b1e8 {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmCapiFunctionData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmContinuationObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmCustomMap {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmCustomMapWrapper {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmExceptionTag {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmExportedFunctionData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmFastApiCallData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmFuncRef {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmFunctionData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmGlobalObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmImportData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmInstanceObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmInternalFunction {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmMemoryObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmModuleObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmNull {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmResumeData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmStackObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmStringViewIter {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmSuspenderObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmSuspendingObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmTableObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmTagObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmTrustedInstanceData {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WasmTypeInfo {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_Weak_HeapObject {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WeakArrayList {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WeakCell {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WeakFixedArray {
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode_WeakHomomorphicFixedArray {
    pub node_: *mut Node,
}

impl TNode_ArrayList {
    #[inline]
    pub unsafe fn new_ReadOnly_ArrayList(other: TNode_ReadOnly_ArrayList) -> Self { Self { node_: other.node_ } }
}

impl TNode_Boolean {
    #[inline]
    pub unsafe fn new_ReadOnly_False(other: TNode_ReadOnly_False) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_True(other: TNode_ReadOnly_True) -> Self { Self { node_: other.node_ } }
}

impl TNode_ByteArray {
    #[inline]
    pub unsafe fn new_ReadOnly_ByteArray(other: TNode_ReadOnly_ByteArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_Context {
    #[inline]
    pub unsafe fn new_NativeContext(other: TNode_NativeContext) -> Self { Self { node_: other.node_ } }
}

impl TNode_ContextCell {
    #[inline]
    pub unsafe fn new_ReadOnly_ContextCell(other: TNode_ReadOnly_ContextCell) -> Self { Self { node_: other.node_ } }
}

impl TNode_DataHandler {
    #[inline]
    pub unsafe fn new_StoreHandler(other: TNode_StoreHandler) -> Self { Self { node_: other.node_ } }
}

impl TNode_ExposedTrustedObject {
    #[inline]
    pub unsafe fn new_RegExpData(other: TNode_RegExpData) -> Self { Self { node_: other.node_ } }
}

impl TNode_ExternalString {
    #[inline]
    pub unsafe fn new_ExternalOneByteString(other: TNode_ExternalOneByteString) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ExternalTwoByteString(other: TNode_ExternalTwoByteString) -> Self { Self { node_: other.node_ } }
}

impl TNode_False {
    #[inline]
    pub unsafe fn new_ReadOnly_False(other: TNode_ReadOnly_False) -> Self { Self { node_: other.node_ } }
}

impl TNode_FixedArray {
    #[inline]
    pub unsafe fn new_EphemeronHashTable(other: TNode_EphemeronHashTable) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_GlobalDictionary(other: TNode_GlobalDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HashTableBase(other: TNode_HashTableBase) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_NameDictionary(other: TNode_NameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_NameToIndexHashTable(other: TNode_NameToIndexHashTable) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_NumberDictionary(other: TNode_NumberDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ObjectHashTable(other: TNode_ObjectHashTable) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_OrderedHashMap(other: TNode_OrderedHashMap) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_OrderedHashSet(other: TNode_OrderedHashSet) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_OrderedNameDictionary(other: TNode_OrderedNameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_FixedArray(other: TNode_ReadOnly_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SimpleNameDictionary(other: TNode_SimpleNameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SmiStringCache(other: TNode_SmiStringCache) -> Self { Self { node_: other.node_ } }
}

impl TNode_FixedArrayBase {
    #[inline]
    pub unsafe fn new_FixedArray(other: TNode_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FixedDoubleArray(other: TNode_FixedDoubleArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_NameDictionary(other: TNode_NameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_FixedArray(other: TNode_ReadOnly_FixedArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_HeapNumber {
    #[inline]
    pub unsafe fn new_ReadOnly_HeapNumber(other: TNode_ReadOnly_HeapNumber) -> Self { Self { node_: other.node_ } }
}

impl TNode_HeapObject {
    #[inline]
    pub unsafe fn new_AccessorPair(other: TNode_AccessorPair) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_AllocationSite(other: TNode_AllocationSite) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ArrayList(other: TNode_ArrayList) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_AsyncGeneratorRequest(other: TNode_AsyncGeneratorRequest) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_BigInt(other: TNode_BigInt) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ByteArray(other: TNode_ByteArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_BytecodeArray(other: TNode_BytecodeArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_CallableTask(other: TNode_CallableTask) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Cell(other: TNode_Cell) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ClosureFeedbackCellArray(other: TNode_ClosureFeedbackCellArray) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_Code(other: TNode_Code) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_CodeWrapper(other: TNode_CodeWrapper) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ContextCell(other: TNode_ContextCell) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_DataHandler(other: TNode_DataHandler) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_DescriptorArray(other: TNode_DescriptorArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_DoubleStringCache(other: TNode_DoubleStringCache) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_EnumCache(other: TNode_EnumCache) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_EphemeronHashTable(other: TNode_EphemeronHashTable) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ExternalString(other: TNode_ExternalString) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FeedbackCell(other: TNode_FeedbackCell) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FeedbackVector(other: TNode_FeedbackVector) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FixedDoubleArray(other: TNode_FixedDoubleArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ForInEnumeratorHolder(other: TNode_ForInEnumeratorHolder) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FunctionTemplateInfo(other: TNode_FunctionTemplateInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_GlobalDictionary(other: TNode_GlobalDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapNumber(other: TNode_HeapNumber) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAPIObjectWithEmbedderSlots(other: TNode_JSAPIObjectWithEmbedderSlots) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_JSArgumentsObject(other: TNode_JSArgumentsObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSArrayBuffer(other: TNode_JSArrayBuffer) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSArrayIterator(other: TNode_JSArrayIterator) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAsyncFromSyncIterator(other: TNode_JSAsyncFromSyncIterator) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_JSAsyncFunctionObject(other: TNode_JSAsyncFunctionObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAsyncGeneratorObject(other: TNode_JSAsyncGeneratorObject) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_JSBoundFunction(other: TNode_JSBoundFunction) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSDate(other: TNode_JSDate) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSFunction(other: TNode_JSFunction) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSGeneratorObject(other: TNode_JSGeneratorObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSMap(other: TNode_JSMap) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSMapIterator(other: TNode_JSMapIterator) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSPrimitiveWrapper(other: TNode_JSPrimitiveWrapper) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSPromise(other: TNode_JSPromise) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSProxy(other: TNode_JSProxy) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSReceiver(other: TNode_JSReceiver) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSRegExp(other: TNode_JSRegExp) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSRegExpResult(other: TNode_JSRegExpResult) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSSet(other: TNode_JSSet) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSSetIterator(other: TNode_JSSetIterator) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSTypedArray(other: TNode_JSTypedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSWeakCollection(other: TNode_JSWeakCollection) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSWrappedFunction(other: TNode_JSWrappedFunction) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Microtask(other: TNode_Microtask) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Module(other: TNode_Module) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Name(other: TNode_Name) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_NameDictionary(other: TNode_NameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_OrderedHashMap(other: TNode_OrderedHashMap) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_OrderedHashSet(other: TNode_OrderedHashSet) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_PropertyArray(other: TNode_PropertyArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_PropertyCell(other: TNode_PropertyCell) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_PropertyDescriptorObject(other: TNode_PropertyDescriptorObject) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_PrototypeInfo(other: TNode_PrototypeInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_FixedArray(other: TNode_ReadOnly_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_NameDictionary(other: TNode_ReadOnly_NameDictionary) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_Null(other: TNode_ReadOnly_Null) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_Undefined(other: TNode_ReadOnly_Undefined) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_RegExpBoilerplateDescription(other: TNode_RegExpBoilerplateDescription) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_RegExpData(other: TNode_RegExpData) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_RegExpMatchInfo(other: TNode_RegExpMatchInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ScriptContextTable(other: TNode_ScriptContextTable) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SharedFunctionInfo(other: TNode_SharedFunctionInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SimpleNameDictionary(other: TNode_SimpleNameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SourceTextModule(other: TNode_SourceTextModule) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_StoreHandler(other: TNode_StoreHandler) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_String_(other: TNode_String_) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SwissNameDictionary(other: TNode_SwissNameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Symbol(other: TNode_Symbol) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_TrustedFixedArray(other: TNode_TrustedFixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_294a(other: TNode_741b) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_edde(other: TNode_7b30) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_FeedbackVector_Undefined(other: TNode_Union_FeedbackVector_Undefined) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_3379(other: TNode_b447) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_1785(other: TNode_99aa) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_FixedArray_PropertyArray(other: TNode_Union_FixedArray_PropertyArray) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_JSAnyNotSmi(other: TNode_JSAnyNotSmi) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_2fe5(other: TNode_7ba5) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_bb95(other: TNode_616a) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSPrototype(other: TNode_JSPrototype) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_TheHole_JSMessageObject(other: TNode_Union_TheHole_JSMessageObject) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_WasmFuncRef(other: TNode_WasmFuncRef) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_WasmImportData(other: TNode_WasmImportData) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_WasmInstanceObject(other: TNode_WasmInstanceObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_WasmTrustedInstanceData(other: TNode_WasmTrustedInstanceData) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_WeakFixedArray(other: TNode_WeakFixedArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_Hole {
    #[inline]
    pub unsafe fn new_ReadOnly_TheHole(other: TNode_ReadOnly_TheHole) -> Self { Self { node_: other.node_ } }
}

impl TNode_Int32T {
    #[inline]
    pub unsafe fn new_Int16T(other: TNode_Int16T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Int8T(other: TNode_Int8T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Uint16T(other: TNode_Uint16T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Uint8T(other: TNode_Uint8T) -> Self { Self { node_: other.node_ } }
}

impl TNode_IntegralT {
    #[inline]
    pub unsafe fn new_Int32T(other: TNode_Int32T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Uint32T(other: TNode_Uint32T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_UintPtrT(other: TNode_UintPtrT) -> Self { Self { node_: other.node_ } }
}

impl TNode_JSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn new_JSArrayBuffer(other: TNode_JSArrayBuffer) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSTypedArray(other: TNode_JSTypedArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_JSArray {
    #[inline]
    pub unsafe fn new_JSRegExpResult(other: TNode_JSRegExpResult) -> Self { Self { node_: other.node_ } }
}

impl TNode_JSFunction {
    #[inline]
    pub unsafe fn new_JSFunctionWithPrototype(other: TNode_JSFunctionWithPrototype) -> Self {
        Self { node_: other.node_ }
    }
}

impl TNode_JSGeneratorObject {
    #[inline]
    pub unsafe fn new_JSAsyncFunctionObject(other: TNode_JSAsyncFunctionObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAsyncGeneratorObject(other: TNode_JSAsyncGeneratorObject) -> Self {
        Self { node_: other.node_ }
    }
}

impl TNode_JSObject {
    #[inline]
    pub unsafe fn new_JSArgumentsObject(other: TNode_JSArgumentsObject) -> Self { Self { node_: other.node_ } }
}

impl TNode_JSReceiver {
    #[inline]
    pub unsafe fn new_JSArray(other: TNode_JSArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSArrayIterator(other: TNode_JSArrayIterator) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSGeneratorObject(other: TNode_JSGeneratorObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSGlobalProxy(other: TNode_JSGlobalProxy) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSObject(other: TNode_JSObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSTypedArray(other: TNode_JSTypedArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_JSWeakCollection {
    #[inline]
    pub unsafe fn new_JSWeakMap(other: TNode_JSWeakMap) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSWeakSet(other: TNode_JSWeakSet) -> Self { Self { node_: other.node_ } }
}

impl TNode_Map {
    #[inline]
    pub unsafe fn new_ReadOnly_Map(other: TNode_ReadOnly_Map) -> Self { Self { node_: other.node_ } }
}

impl TNode_Name {
    #[inline]
    pub unsafe fn new_ReadOnly_InternalizedString(other: TNode_ReadOnly_InternalizedString) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_Symbol(other: TNode_ReadOnly_Symbol) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_String_(other: TNode_String_) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Symbol(other: TNode_Symbol) -> Self { Self { node_: other.node_ } }
}

impl TNode_Null {
    #[inline]
    pub unsafe fn new_ReadOnly_Null(other: TNode_ReadOnly_Null) -> Self { Self { node_: other.node_ } }
}

impl TNode_NumberDictionary {
    #[inline]
    pub unsafe fn new_ReadOnly_NumberDictionary(other: TNode_ReadOnly_NumberDictionary) -> Self {
        Self { node_: other.node_ }
    }
}

impl TNode_Object {
    #[inline]
    pub unsafe fn new_AccessorInfo(other: TNode_AccessorInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_AllocationSite(other: TNode_AllocationSite) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ArrayBoilerplateDescription(other: TNode_ArrayBoilerplateDescription) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ArrayList(other: TNode_ArrayList) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_AsyncGeneratorRequest(other: TNode_AsyncGeneratorRequest) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_BigInt(other: TNode_BigInt) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ByteArray(other: TNode_ByteArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ClosureFeedbackCellArray(other: TNode_ClosureFeedbackCellArray) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_Code(other: TNode_Code) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_DescriptorArray(other: TNode_DescriptorArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FeedbackCell(other: TNode_FeedbackCell) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FeedbackVector(other: TNode_FeedbackVector) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FixedDoubleArray(other: TNode_FixedDoubleArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapNumber(other: TNode_HeapNumber) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_InterceptorInfo(other: TNode_InterceptorInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_InternalizedString(other: TNode_InternalizedString) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSArrayBuffer(other: TNode_JSArrayBuffer) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSArrayIterator(other: TNode_JSArrayIterator) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAsyncFunctionObject(other: TNode_JSAsyncFunctionObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSFunction(other: TNode_JSFunction) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSGeneratorObject(other: TNode_JSGeneratorObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSListFormat(other: TNode_JSListFormat) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSMap(other: TNode_JSMap) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSModuleNamespace(other: TNode_JSModuleNamespace) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSObject(other: TNode_JSObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSProxy(other: TNode_JSProxy) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSReceiver(other: TNode_JSReceiver) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSRegExp(other: TNode_JSRegExp) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSRegExpResultIndices(other: TNode_JSRegExpResultIndices) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSTypedArray(other: TNode_JSTypedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSWeakCollection(other: TNode_JSWeakCollection) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Microtask(other: TNode_Microtask) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Name(other: TNode_Name) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_NameDictionary(other: TNode_NameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_NativeContext(other: TNode_NativeContext) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ObjectBoilerplateDescription(other: TNode_ObjectBoilerplateDescription) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_OrderedHashMap(other: TNode_OrderedHashMap) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_OrderedHashSet(other: TNode_OrderedHashSet) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_OrderedNameDictionary(other: TNode_OrderedNameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_PropertyArray(other: TNode_PropertyArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_ByteArray(other: TNode_ReadOnly_ByteArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_ContextCell(other: TNode_ReadOnly_ContextCell) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_False(other: TNode_ReadOnly_False) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_FixedArray(other: TNode_ReadOnly_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_HashTableHole(other: TNode_ReadOnly_HashTableHole) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_HeapNumber(other: TNode_ReadOnly_HeapNumber) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_InternalizedString(other: TNode_ReadOnly_InternalizedString) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_Map(other: TNode_ReadOnly_Map) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_Null(other: TNode_ReadOnly_Null) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_StaleRegister(other: TNode_ReadOnly_StaleRegister) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_Symbol(other: TNode_ReadOnly_Symbol) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_TdzHole(other: TNode_ReadOnly_TdzHole) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_TheHole(other: TNode_ReadOnly_TheHole) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_True(other: TNode_ReadOnly_True) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_Undefined(other: TNode_ReadOnly_Undefined) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_RegExpData(other: TNode_RegExpData) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_RegExpMatchInfo(other: TNode_RegExpMatchInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ScopeInfo(other: TNode_ScopeInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ScriptContextTable(other: TNode_ScriptContextTable) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SharedFunctionInfo(other: TNode_SharedFunctionInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SimpleNameDictionary(other: TNode_SimpleNameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SwissNameDictionary(other: TNode_SwissNameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_TaggedIndex(other: TNode_TaggedIndex) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_TransitionArray(other: TNode_TransitionArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_TrustedFixedArray(other: TNode_TrustedFixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_TrustedObject(other: TNode_TrustedObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_UninitializedHeapNumber(other: TNode_UninitializedHeapNumber) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_795c(other: TNode_e31f) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_FeedbackVector_Undefined(other: TNode_Union_FeedbackVector_Undefined) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_0613(other: TNode_51b6) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_275c(other: TNode_f673) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAnyNotSmi(other: TNode_JSAnyNotSmi) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_HeapObject_TaggedIndex(other: TNode_Union_HeapObject_TaggedIndex) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_7a61(other: TNode_616a) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSPrototype(other: TNode_JSPrototype) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_Null_JSReceiver(other: TNode_Union_Null_JSReceiver) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_Smi_Context(other: TNode_Union_Smi_Context) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_40be(other: TNode_5217) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAnyOrSharedFunctionInfo(other: TNode_JSAnyOrSharedFunctionInfo) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_3cff(other: TNode_e828) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Numeric(other: TNode_Numeric) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_TheHole_JSMessageObject(other: TNode_Union_TheHole_JSMessageObject) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_WeakFixedArray(other: TNode_WeakFixedArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_Oddball {
    #[inline]
    pub unsafe fn new_Boolean(other: TNode_Boolean) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_Undefined(other: TNode_ReadOnly_Undefined) -> Self { Self { node_: other.node_ } }
}

impl TNode_PromiseHole {
    #[inline]
    pub unsafe fn new_ReadOnly_PromiseHole(other: TNode_ReadOnly_PromiseHole) -> Self { Self { node_: other.node_ } }
}

impl TNode_RawPtrT {
    #[inline]
    pub unsafe fn new_IntPtrT(other: TNode_IntPtrT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_RawPtr_Uint16T(other: TNode_RawPtr_Uint16T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_RawPtr_Uint64T(other: TNode_RawPtr_Uint64T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_RawPtr_Uint8T(other: TNode_RawPtr_Uint8T) -> Self { Self { node_: other.node_ } }
}

impl TNode_ScopeInfo {
    #[inline]
    pub unsafe fn new_ReadOnly_ScopeInfo(other: TNode_ReadOnly_ScopeInfo) -> Self { Self { node_: other.node_ } }
}

impl TNode_String_ {
    #[inline]
    pub unsafe fn new_InternalizedString(other: TNode_InternalizedString) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_InternalizedString(other: TNode_ReadOnly_InternalizedString) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_SeqOneByteString(other: TNode_SeqOneByteString) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_SeqTwoByteString(other: TNode_SeqTwoByteString) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_SeqOneByteString_String_(other: TNode_Union_SeqOneByteString_String_) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_Union_SeqTwoByteString_String_(other: TNode_Union_SeqTwoByteString_String_) -> Self {
        Self { node_: other.node_ }
    }
}

impl TNode_Symbol {
    #[inline]
    pub unsafe fn new_ReadOnly_Symbol(other: TNode_ReadOnly_Symbol) -> Self { Self { node_: other.node_ } }
}

impl TNode_TdzHole {
    #[inline]
    pub unsafe fn new_ReadOnly_TdzHole(other: TNode_ReadOnly_TdzHole) -> Self { Self { node_: other.node_ } }
}

impl TNode_TheHole {
    #[inline]
    pub unsafe fn new_ReadOnly_TheHole(other: TNode_ReadOnly_TheHole) -> Self { Self { node_: other.node_ } }
}

impl TNode_True {
    #[inline]
    pub unsafe fn new_ReadOnly_True(other: TNode_ReadOnly_True) -> Self { Self { node_: other.node_ } }
}

impl TNode_TrustedObject {
    #[inline]
    pub unsafe fn new_BytecodeArray(other: TNode_BytecodeArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Code(other: TNode_Code) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_InterpreterData(other: TNode_InterpreterData) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_RegExpData(other: TNode_RegExpData) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_WasmFunctionData(other: TNode_WasmFunctionData) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_WasmInternalFunction(other: TNode_WasmInternalFunction) -> Self { Self { node_: other.node_ } }
}

impl TNode_Uint16T {
    #[inline]
    pub unsafe fn new_Uint8T(other: TNode_Uint8T) -> Self { Self { node_: other.node_ } }
}

impl TNode_Uint32T {
    #[inline]
    pub unsafe fn new_CppHeapPointerHandleT(other: TNode_CppHeapPointerHandleT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ExternalPointerHandleT(other: TNode_ExternalPointerHandleT) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_JSDispatchHandleT(other: TNode_JSDispatchHandleT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_TrustedPointerHandleT(other: TNode_TrustedPointerHandleT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Uint16T(other: TNode_Uint16T) -> Self { Self { node_: other.node_ } }
}

impl TNode_Undefined {
    #[inline]
    pub unsafe fn new_ReadOnly_Undefined(other: TNode_ReadOnly_Undefined) -> Self { Self { node_: other.node_ } }
}

impl TNode_36bc {
    #[inline]
    pub unsafe fn new_f564(other: TNode_e828) -> Self { Self { node_: other.node_ } }
}

impl TNode_741b {
    #[inline]
    pub unsafe fn new_JSAnyNotSmi(other: TNode_JSAnyNotSmi) -> Self { Self { node_: other.node_ } }
}

impl TNode_Union_ByteArray_Smi {
    #[inline]
    pub unsafe fn new_ByteArray(other: TNode_ByteArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_Union_FeedbackVector_Undefined {
    #[inline]
    pub unsafe fn new_FeedbackVector(other: TNode_FeedbackVector) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_Undefined_FeedbackVector(other: TNode_Union_Undefined_FeedbackVector) -> Self {
        Self { node_: other.node_ }
    }
}

impl TNode_51b6 {
    #[inline]
    pub unsafe fn new_FixedArray(other: TNode_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ForInEnumeratorHolder(other: TNode_ForInEnumeratorHolder) -> Self { Self { node_: other.node_ } }
}

impl TNode_99aa {
    #[inline]
    pub unsafe fn new_FixedArrayBase(other: TNode_FixedArrayBase) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapObject(other: TNode_HeapObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_PropertyArray(other: TNode_PropertyArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_Union_FixedArray_PropertyArray {
    #[inline]
    pub unsafe fn new_FixedArray(other: TNode_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_PropertyArray(other: TNode_PropertyArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_FixedArray(other: TNode_ReadOnly_FixedArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_f673 {
    #[inline]
    pub unsafe fn new_NameDictionary(other: TNode_NameDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_FixedArray_PropertyArray(other: TNode_Union_FixedArray_PropertyArray) -> Self {
        Self { node_: other.node_ }
    }
}

impl TNode_JSAnyNotSmi {
    #[inline]
    pub unsafe fn new_JSObject(other: TNode_JSObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSReceiver(other: TNode_JSReceiver) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSPrototype(other: TNode_JSPrototype) -> Self { Self { node_: other.node_ } }
}

impl TNode_7ba5 {
    #[inline]
    pub unsafe fn new_HeapNumber(other: TNode_HeapNumber) -> Self { Self { node_: other.node_ } }
}

impl TNode_1df1 {
    #[inline]
    pub unsafe fn new_MaybeObject(other: TNode_MaybeObject) -> Self { Self { node_: other.node_ } }
}

impl TNode_HeapObjectReference {
    #[inline]
    pub unsafe fn new_Weak_HeapObject(other: TNode_Weak_HeapObject) -> Self { Self { node_: other.node_ } }
}

impl TNode_Union_JSMessageObject_TheHole {
    #[inline]
    pub unsafe fn new_Union_TheHole_JSMessageObject(other: TNode_Union_TheHole_JSMessageObject) -> Self {
        Self { node_: other.node_ }
    }
}

impl TNode_9c01 {
    #[inline]
    pub unsafe fn new_4934(other: TNode_616a) -> Self { Self { node_: other.node_ } }
}

impl TNode_616a {
    #[inline]
    pub unsafe fn new_4136(other: TNode_9c01) -> Self { Self { node_: other.node_ } }
}

impl TNode_Union_Null_JSArray {
    #[inline]
    pub unsafe fn new_JSArray(other: TNode_JSArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_Null(other: TNode_ReadOnly_Null) -> Self { Self { node_: other.node_ } }
}

impl TNode_e828 {
    #[inline]
    pub unsafe fn new_ReadOnly_TheHole(other: TNode_ReadOnly_TheHole) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAny(other: TNode_JSAny) -> Self { Self { node_: other.node_ } }
}

impl TNode_JSAny {
    #[inline]
    pub unsafe fn new_Boolean(other: TNode_Boolean) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapNumber(other: TNode_HeapNumber) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSArray(other: TNode_JSArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSFunction(other: TNode_JSFunction) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSGlobalProxy(other: TNode_JSGlobalProxy) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSObject(other: TNode_JSObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSPromise(other: TNode_JSPromise) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSReceiver(other: TNode_JSReceiver) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSRegExp(other: TNode_JSRegExp) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSTypedArray(other: TNode_JSTypedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_False(other: TNode_ReadOnly_False) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_Undefined(other: TNode_ReadOnly_Undefined) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Smi(other: TNode_Smi) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_String_(other: TNode_String_) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAnyNotSmi(other: TNode_JSAnyNotSmi) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSPrototype(other: TNode_JSPrototype) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_Null_JSArray(other: TNode_Union_Null_JSArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_Null_JSReceiver(other: TNode_Union_Null_JSReceiver) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Number(other: TNode_Number) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_Undefined_JSObject(other: TNode_Union_Undefined_JSObject) -> Self {
        Self { node_: other.node_ }
    }
}

impl TNode_Numeric {
    #[inline]
    pub unsafe fn new_BigInt(other: TNode_BigInt) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapNumber(other: TNode_HeapNumber) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Smi(other: TNode_Smi) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Number(other: TNode_Number) -> Self { Self { node_: other.node_ } }
}

impl TNode_Number {
    #[inline]
    pub unsafe fn new_HeapNumber(other: TNode_HeapNumber) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_HeapNumber(other: TNode_ReadOnly_HeapNumber) -> Self { Self { node_: other.node_ } }
}

impl TNode_MaybeObject {
    #[inline]
    pub unsafe fn new_ClearedWeakValue(other: TNode_ClearedWeakValue) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapObject(other: TNode_HeapObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Object(other: TNode_Object) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Smi(other: TNode_Smi) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_d3f1(other: TNode_1df1) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapObjectReference(other: TNode_HeapObjectReference) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAnyOrSharedFunctionInfo(other: TNode_JSAnyOrSharedFunctionInfo) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_JSAny(other: TNode_JSAny) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Numeric(other: TNode_Numeric) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Number(other: TNode_Number) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_6275(other: TNode_0ae0) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Weak_HeapObject(other: TNode_Weak_HeapObject) -> Self { Self { node_: other.node_ } }
}

impl TNode_0ae0 {
    #[inline]
    pub unsafe fn new_Boolean(other: TNode_Boolean) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ClearedWeakValue(other: TNode_ClearedWeakValue) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Context(other: TNode_Context) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FixedArray(other: TNode_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_FixedArrayBase(other: TNode_FixedArrayBase) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapObject(other: TNode_HeapObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSFunction(other: TNode_JSFunction) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSReceiver(other: TNode_JSReceiver) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Map(other: TNode_Map) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Name(other: TNode_Name) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_NativeContext(other: TNode_NativeContext) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_NumberDictionary(other: TNode_NumberDictionary) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_OrderedHashMap(other: TNode_OrderedHashMap) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_PropertyCell(other: TNode_PropertyCell) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_ArrayList(other: TNode_ReadOnly_ArrayList) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_ByteArray(other: TNode_ReadOnly_ByteArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_ContextCell(other: TNode_ReadOnly_ContextCell) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_False(other: TNode_ReadOnly_False) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_FixedArray(other: TNode_ReadOnly_FixedArray) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_HashTableHole(other: TNode_ReadOnly_HashTableHole) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_HeapNumber(other: TNode_ReadOnly_HeapNumber) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_InternalizedString(other: TNode_ReadOnly_InternalizedString) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_Map(other: TNode_ReadOnly_Map) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_NameDictionary(other: TNode_ReadOnly_NameDictionary) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_Null(other: TNode_ReadOnly_Null) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_NumberDictionary(other: TNode_ReadOnly_NumberDictionary) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_OrderedHashSet(other: TNode_ReadOnly_OrderedHashSet) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_OrderedNameDictionary(other: TNode_ReadOnly_OrderedNameDictionary) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_PromiseHole(other: TNode_ReadOnly_PromiseHole) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_PropertyCellHole(other: TNode_ReadOnly_PropertyCellHole) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_ScopeInfo(other: TNode_ReadOnly_ScopeInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_StaleRegister(other: TNode_ReadOnly_StaleRegister) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_SwissNameDictionary(other: TNode_ReadOnly_SwissNameDictionary) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_Symbol(other: TNode_ReadOnly_Symbol) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_TdzHole(other: TNode_ReadOnly_TdzHole) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_TheHole(other: TNode_ReadOnly_TheHole) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_True(other: TNode_ReadOnly_True) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_Undefined(other: TNode_ReadOnly_Undefined) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_UninitializedHole(other: TNode_ReadOnly_UninitializedHole) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_ReadOnly_WasmNull(other: TNode_ReadOnly_WasmNull) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_WeakArrayList(other: TNode_ReadOnly_WeakArrayList) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_SharedFunctionInfo(other: TNode_SharedFunctionInfo) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Smi(other: TNode_Smi) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_String_(other: TNode_String_) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Symbol(other: TNode_Symbol) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_TaggedIndex(other: TNode_TaggedIndex) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_TheHole(other: TNode_TheHole) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_True(other: TNode_True) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Undefined(other: TNode_Undefined) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_f636(other: TNode_9b26) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_3a36(other: TNode_1df1) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_HeapObjectReference(other: TNode_HeapObjectReference) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSPrototype(other: TNode_JSPrototype) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_JSAny(other: TNode_JSAny) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Number(other: TNode_Number) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_MaybeObject(other: TNode_MaybeObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_Smi_TrustedFixedArray(other: TNode_Union_Smi_TrustedFixedArray) -> Self {
        Self { node_: other.node_ }
    }

    #[inline]
    pub unsafe fn new_Weak_HeapObject(other: TNode_Weak_HeapObject) -> Self { Self { node_: other.node_ } }
}

impl TNode_Union_TheHole_JSMessageObject {
    #[inline]
    pub unsafe fn new_ReadOnly_TheHole(other: TNode_ReadOnly_TheHole) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Union_JSMessageObject_TheHole(other: TNode_Union_JSMessageObject_TheHole) -> Self {
        Self { node_: other.node_ }
    }
}

impl TNode_Union_Undefined_FeedbackVector {
    #[inline]
    pub unsafe fn new_FeedbackVector(other: TNode_FeedbackVector) -> Self { Self { node_: other.node_ } }
}

impl TNode_Union_Undefined_JSObject {
    #[inline]
    pub unsafe fn new_JSObject(other: TNode_JSObject) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_ReadOnly_Undefined(other: TNode_ReadOnly_Undefined) -> Self { Self { node_: other.node_ } }
}

impl TNode_WasmNull {
    #[inline]
    pub unsafe fn new_ReadOnly_WasmNull(other: TNode_ReadOnly_WasmNull) -> Self { Self { node_: other.node_ } }
}

impl TNode_WeakFixedArray {
    #[inline]
    pub unsafe fn new_TransitionArray(other: TNode_TransitionArray) -> Self { Self { node_: other.node_ } }
}

impl TNode_Word32T {
    #[inline]
    pub unsafe fn new_Int8T(other: TNode_Int8T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_TrustedPointerHandleT(other: TNode_TrustedPointerHandleT) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Uint16T(other: TNode_Uint16T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Uint8T(other: TNode_Uint8T) -> Self { Self { node_: other.node_ } }
}

impl TNode_Word64T {
    #[inline]
    pub unsafe fn new_Int64T(other: TNode_Int64T) -> Self { Self { node_: other.node_ } }

    #[inline]
    pub unsafe fn new_Uint64T(other: TNode_Uint64T) -> Self { Self { node_: other.node_ } }
}

impl TNode_WordT {
    #[inline]
    pub unsafe fn new_SandboxedPtrT(other: TNode_SandboxedPtrT) -> Self { Self { node_: other.node_ } }
}

impl TNode_Boolean {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Context {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_FixedArray {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_FixedArrayBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Float64T {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_HeapObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Int32T {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_IntPtrT {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_JSArray {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_JSDispatchHandleT {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_JSReceiver {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Map {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_MegaDomHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_OrderedHashMap {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_OrderedHashSet {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_RawPtrT {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_SimpleNameDictionary {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Smi {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_TaggedIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Uint16T {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_UintPtrT {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_51b6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_HeapObjectReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_MaybeObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_0ae0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_Word32T {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_WordT {
    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>() } }
}

impl TNode_AccessCheckInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_AccessorInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_AliasedArgumentsEntry {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_AllocationSite {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ArrayList {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_AsyncGeneratorRequest {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_AsyncResumeTask {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_AtomRegExpData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_BigInt {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_BreakPoint {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_BreakPointInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ByteArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_BytecodeWrapper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_CallSiteInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_CallableTask {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_CallbackTask {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Cell {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ClassBoilerplate {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ConsString {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ContextCell {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_CoverageInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_CppGCManagedBase {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_CppHeapExternalObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_CppHeapPointerT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_DataHandler {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_DebugInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_DebugScriptScopeInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_DescriptorArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_DictionaryTemplateInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_EmbedderDataArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_EnumCache {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_EphemeronHashTable {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ErrorStackData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ExposedTrustedObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ExtendedMap {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ExternalOneByteString {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ExternalPointerHandleT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ExternalPointerT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ExternalString {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ExternalTwoByteString {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_FeedbackMetadata {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_FeedbackVector {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_FixedDoubleArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ForInEnumeratorHolder {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Foreign {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_FunctionTemplateInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_FunctionTemplateRareData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Int16T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_InterceptorInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_InternalizedString {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_InterpreterData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_IrRegExpData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSArgumentsObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSArrayBuffer {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSArrayIterator {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSAsyncFunctionObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSBoundFunction {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSCollator {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSCollection {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSCollectionIterator {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSDate {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSDateTimeFormat {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSDisplayNames {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSDisposableStackBase {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSDurationFormat {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSExternalObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSFinalizationRegistry {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSFunctionWithPrototype {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSGeneratorObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSGlobalObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSGlobalProxy {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSInterceptorMap {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorConcatHelper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorDropHelper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorFilterHelper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorFlatMapHelper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorHelper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorHelperSimple {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorMapHelper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorTakeHelper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorZipHelper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSIteratorZipKeyedHelper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSListFormat {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSLocale {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSMessageObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSModuleNamespace {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSNumberFormat {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSPluralRules {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSProxy {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSReceiver {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSRegExp {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSRegExpResult {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSRegExpStringIterator {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSRelativeTimeFormat {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSSegmentDataObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_7a97 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSSegmentIterator {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSSegmenter {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSSegments {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSShadowRealm {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSSpecialObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSStringIterator {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSTemporalDuration {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSTemporalInstant {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSTemporalPlainDate {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSTemporalPlainTime {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSTypedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSV8BreakIterator {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSValidIteratorWrapper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSWeakCollection {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSWeakMap {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSWeakRef {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSWrappedFunction {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_MegaDomHandler {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Microtask {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Module {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ModuleRequest {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Name {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_NameDictionary {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_NameToIndexHashTable {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_NativeContext {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ObjectHashTable {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ObjectTemplateInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Oddball {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_OnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_OrderedHashMap {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_OrderedHashSet {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PairT_Int32T_BoolT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PairT_IntPtrT_BoolT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PairT_Object_Object {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PairT_Object_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PairT_Word32T_Word32T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PreparseData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PromiseCapability {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PromiseHole {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PromiseReaction {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PromiseReactionJobTask {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PropertyArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PropertyCell {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PropertyDescriptorObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ProtectedFixedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PrototypeInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ReadOnly_False {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ReadOnly_Map {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ReadOnly_True {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ReadOnly_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_RegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_RegExpData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_RegExpDataWrapper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_RegExpMatchInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SandboxedPtrT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ScopeInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Script {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ScriptContextTable {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ScriptOrModule {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SeqOneByteString {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SeqTwoByteString {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SharedFunctionInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Simd128T {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SlicedString {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SloppyArgumentsElements {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SmiStringCache {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SortState {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SourceTextModule {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_StackFrameInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_StackTraceInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SwissNameDictionary {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Symbol {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_SyntheticModule {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TaggedIndex {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TdzHole {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TemplateInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TemplateInfoWithProperties {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TemplateLiteralObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TemplateObjectDescription {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TheHole {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_ThinString {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TransitionArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TrustedByteArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TrustedFixedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TrustedFixedArrayBase {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TrustedForeign {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TrustedObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TrustedPointerHandleT {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TrustedWeakFixedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurbofanBitsetType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurbofanHeapConstantType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurbofanOtherNumberConstantType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurbofanRangeType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurbofanType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurbofanUnionType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurboshaftFloat64Type {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurboshaftWord32SetType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_TurboshaftWord64SetType {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_UncompiledData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_UncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_fecd {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_98f4 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_UninitializedHeapNumber {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_AccessCheckInfo_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_1bba {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_1747 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_78c1 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_3a06 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_36bc {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_9d0c {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_7b04 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_9250 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_741b {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_3537 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_0bb9 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_ByteArray_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Cell_Smi_Weak_HeapObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Cell_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_4989 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Code_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_CppGCManagedBase_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_3a19 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_FeedbackVector_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_51b6 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_FixedArray_PropertyArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_231a {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_FixedArray_Smi_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_FixedArray_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_FixedArray_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_f673 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_FixedDoubleArray_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Foreign_Smi_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_3794 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_82bf {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSAnyNotSmi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_HeapNumber_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_1df1 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_HeapObjectReference {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_9acf {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_InterceptorInfo_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_edde {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_86fa {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSCallable {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_a011 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_7419 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_JSMessageObject_TheHole {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_2846 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_JSObject_TheHole {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_d8df {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_JSProxy_Null {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_9c01 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_616a {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSPrototype {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_809c {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_LoadHandler_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_2fbf {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Map_WeakArrayList {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Name_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Null_JSArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Null_WasmCustomMapWrapper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Null_Weak_HeapObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_915d {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_PromiseReaction_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_9fc7 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_5144 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_ScopeInfo_Smi_String_ {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Script_SharedFunctionInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Script_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_SeqOneByteString_String_ {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_SharedFunctionInfo_Smi {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_4ac6 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_5217 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_JSAnyOrSharedFunctionInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_e828 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Numeric {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Smi_TheHole {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Smi_TrustedFixedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Smi_Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_String__Undefined {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Undefined_JSObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Undefined_WeakArrayList {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Union_Undefined_WeakCell {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_71d7 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_b1e8 {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmCapiFunctionData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmContinuationObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmCustomMap {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmCustomMapWrapper {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmExceptionTag {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmExportedFunctionData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmFastApiCallData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmFuncRef {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmFunctionData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmGlobalObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmImportData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmInstanceObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmInternalFunction {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmMemoryObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmModuleObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmNull {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmResumeData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmStackObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmStringViewIter {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmSuspenderObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmSuspendingObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmTableObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmTagObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WasmTypeInfo {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Weak_HeapObject {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WeakArrayList {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WeakCell {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WeakFixedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_WeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }
}

impl TNode_Object {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.node_.is_null() }
}

impl TNode_Uint32T {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.node_.is_null() }
}

impl TNode_AccessorInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_AccessorPair {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_AdditiveSafeIntegerT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_AllocationSite {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ArrayList {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_AsyncGeneratorRequest {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_AtomRegExpData {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_BigInt {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ByteArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_BytecodeArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_BytecodeWrapper {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_CallableTask {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Cell {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ClearedWeakValue {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_CodeWrapper {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ContextCell {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_CppGCManagedBase {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_CppHeapPointerHandleT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_CppHeapPointerT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_DataHandler {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_DescriptorArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_DoubleStringCache {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_EnumCache {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_EphemeronHashTable {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ExternalOneByteString {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ExternalPointerHandleT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ExternalPointerT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ExternalString {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ExternalTwoByteString {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_FeedbackVector {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_FixedDoubleArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ForInEnumeratorHolder {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Foreign {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_FunctionTemplateInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_GlobalDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_HashTableBase {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Int16T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Int8T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_InterceptorInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_InternalizedString {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_InterpreterData {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_IrRegExpData {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSArgumentsObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSArrayBuffer {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSArrayIterator {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSAsyncFunctionObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSBoundFunction {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSDate {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSFinalizationRegistry {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSFunctionWithPrototype {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSGeneratorObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSGlobalObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSGlobalProxy {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSListFormat {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSMap {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSMapIterator {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSModuleNamespace {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSProxy {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSReceiver {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_JSRegExp {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSRegExpResult {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSRegExpResultIndices {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSSet {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSSetIterator {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSWeakCollection {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSWeakMap {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSWeakSet {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSWrappedFunction {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_MegaDomHandler {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Microtask {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Module {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Name {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_NameDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_NameToIndexHashTable {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_NativeContext {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_NumberDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ObjectHashTable {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_OrderedHashMap {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_OrderedHashSet {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_OrderedNameDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PairT_Object_Object {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PairT_Object_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PreparseData {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PromiseCapability {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PropertyArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PropertyCell {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PropertyDescriptorObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PrototypeInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_RawPtr_Uint16T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_RawPtr_Uint64T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_RawPtr_Uint8T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_ArrayList {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_ByteArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_ContextCell {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_False {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_FixedArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_HashTableHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_HeapNumber {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_InternalizedString {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_Map {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_NameDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_Null {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_NumberDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_OrderedHashSet {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_OrderedNameDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_PromiseHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_PropertyCellHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_ScopeInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_StaleRegister {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_SwissNameDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_Symbol {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_TdzHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_TheHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_True {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_UninitializedHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_WasmNull {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ReadOnly_WeakArrayList {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_RegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_RegExpData {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_RegExpDataWrapper {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_RegExpMatchInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_SandboxedPtrT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Script {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_ScriptContextTable {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_SeqOneByteString {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_SeqTwoByteString {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_SharedFunctionInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Simd128T {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_SimpleNameDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_SmiStringCache {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_SourceTextModule {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_StackTraceInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_StoreHandler {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_SwissNameDictionary {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Symbol {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_TransitionArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_TrustedFixedArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_TrustedObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_TrustedPointerHandleT {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_TurbofanType {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_UninitializedHeapNumber {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_AccessCheckInfo_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_1bba {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_1747 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_78c1 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_3a06 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_9d0c {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_7b04 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_9250 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_741b {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_7b30 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_e31f {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_3537 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_0bb9 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_ByteArray_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Cell_Smi_Weak_HeapObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Cell_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_4989 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Code_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_9b26 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_CppGCManagedBase_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_3a19 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_FeedbackVector_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_51b6 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_b447 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_FixedArray_PropertyArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_231a {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_FixedArray_Smi_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_FixedArray_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_FixedArray_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_f673 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_FixedDoubleArray_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Foreign_Smi_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_3794 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_82bf {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSAnyNotSmi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_HeapNumber_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_7ba5 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_1df1 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_HeapObject_TaggedIndex {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_HeapObjectReference {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_9acf {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_InterceptorInfo_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_edde {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_86fa {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSCallable {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_a011 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_7419 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_JSMessageObject_TheHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_2846 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_JSObject_TheHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_d8df {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_JSProxy_Null {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_9c01 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_616a {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSPrototype {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_809c {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_LoadHandler_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_2fbf {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Map_WeakArrayList {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Name_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Null_JSArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Null_JSReceiver {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Null_WasmCustomMapWrapper {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Null_Weak_HeapObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_915d {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_PromiseReaction_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_9fc7 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_5144 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_ScopeInfo_Smi_String_ {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Script_SharedFunctionInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Script_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_SeqOneByteString_String_ {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_SeqTwoByteString_String_ {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_SharedFunctionInfo_Smi {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_4ac6 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Smi_Context {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_5217 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_JSAnyOrSharedFunctionInfo {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_e828 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Numeric {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_MaybeObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_0ae0 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }
}

impl TNode_Union_Smi_TheHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Smi_TrustedFixedArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Smi_Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_String__Undefined {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_TheHole_JSMessageObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Undefined_JSObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Undefined_WeakArrayList {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Union_Undefined_WeakCell {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_71d7 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_b1e8 {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WasmCustomMap {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WasmExportedFunctionData {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WasmFuncRef {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WasmFunctionData {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WasmImportData {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WasmInternalFunction {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WasmModuleObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WasmStackObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_Weak_HeapObject {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WeakArrayList {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WeakFixedArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_WeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new(node) }
}

impl TNode_AccessorInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_AccessorPair {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_AdditiveSafeIntegerT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_AllocationSite {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ArrayList {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_AsyncGeneratorRequest {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_AtomRegExpData {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_BigInt {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ByteArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_BytecodeArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_BytecodeWrapper {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_CallableTask {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Cell {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ClearedWeakValue {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_CodeWrapper {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ContextCell {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_CppGCManagedBase {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_CppHeapPointerHandleT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_CppHeapPointerT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_DataHandler {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_DescriptorArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_DoubleStringCache {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_EnumCache {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_EphemeronHashTable {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ExternalOneByteString {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ExternalPointerHandleT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ExternalPointerT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ExternalString {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ExternalTwoByteString {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_FeedbackVector {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_FixedDoubleArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ForInEnumeratorHolder {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Foreign {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_FunctionTemplateInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_GlobalDictionary {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_HashTableBase {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Int16T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Int8T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_InterceptorInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_InternalizedString {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_InterpreterData {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_IrRegExpData {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSArgumentsObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSArrayBuffer {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSArrayIterator {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSAsyncFunctionObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSBoundFunction {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSDate {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSFinalizationRegistry {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSFunctionWithPrototype {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSGeneratorObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSGlobalObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSGlobalProxy {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSListFormat {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSMap {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSMapIterator {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSModuleNamespace {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSProxy {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSReceiver {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSRegExp {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSRegExpResult {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSRegExpResultIndices {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSSet {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSSetIterator {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSWeakCollection {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSWeakMap {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSWeakSet {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSWrappedFunction {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_MegaDomHandler {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Microtask {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Module {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Name {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_NameDictionary {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_NameToIndexHashTable {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_NativeContext {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_NumberDictionary {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ObjectHashTable {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_OrderedHashMap {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_OrderedHashSet {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_OrderedNameDictionary {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PairT_Object_Object {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PairT_Object_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PreparseData {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PromiseCapability {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PropertyArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PropertyCell {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PropertyDescriptorObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PrototypeInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_RawPtr_Uint16T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_RawPtr_Uint64T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_RawPtr_Uint8T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_ArrayList {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_ByteArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_ContextCell {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_False {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_FixedArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_HashTableHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_HeapNumber {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_InternalizedString {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_Map {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_NameDictionary {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_Null {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_NumberDictionary {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_OrderedHashSet {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_OrderedNameDictionary {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_PromiseHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_PropertyCellHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_ScopeInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_StaleRegister {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_SwissNameDictionary {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_Symbol {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_TdzHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_TheHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_True {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_UninitializedHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_WasmNull {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ReadOnly_WeakArrayList {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_RegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_RegExpData {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_RegExpDataWrapper {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_RegExpMatchInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_SandboxedPtrT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Script {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_ScriptContextTable {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_SeqOneByteString {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_SeqTwoByteString {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_SharedFunctionInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Simd128T {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_SimpleNameDictionary {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_SmiStringCache {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_SourceTextModule {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_StackTraceInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_StoreHandler {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_SwissNameDictionary {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Symbol {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_TransitionArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_TrustedFixedArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_TrustedObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_TrustedPointerHandleT {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_TurbofanType {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_UninitializedHeapNumber {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_AccessCheckInfo_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_1bba {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_1747 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_78c1 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_3a06 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_9d0c {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_7b04 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_9250 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_741b {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_7b30 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_e31f {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_3537 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_0bb9 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_ByteArray_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Cell_Smi_Weak_HeapObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Cell_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_4989 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Code_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_9b26 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_CppGCManagedBase_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_3a19 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_FeedbackVector_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_51b6 {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_b447 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_FixedArray_PropertyArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_231a {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_FixedArray_Smi_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_FixedArray_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_FixedArray_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_f673 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_FixedDoubleArray_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Foreign_Smi_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_3794 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_82bf {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSAnyNotSmi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_HeapNumber_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_7ba5 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_1df1 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_HeapObject_TaggedIndex {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_HeapObjectReference {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_9acf {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_InterceptorInfo_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_edde {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_86fa {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSCallable {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_a011 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_7419 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_JSMessageObject_TheHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_2846 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_JSObject_TheHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_d8df {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_JSProxy_Null {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_9c01 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_616a {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSPrototype {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_809c {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_LoadHandler_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_2fbf {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Map_WeakArrayList {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Name_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Null_JSArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Null_JSReceiver {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Null_WasmCustomMapWrapper {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Null_Weak_HeapObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_915d {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_PromiseReaction_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_9fc7 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_5144 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_ScopeInfo_Smi_String_ {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Script_SharedFunctionInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Script_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_SeqOneByteString_String_ {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_SeqTwoByteString_String_ {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_SharedFunctionInfo_Smi {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_4ac6 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Smi_Context {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_5217 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_JSAnyOrSharedFunctionInfo {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_e828 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Numeric {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_MaybeObject {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_0ae0 {
    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Smi_TheHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Smi_TrustedFixedArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Smi_Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_String__Undefined {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_TheHole_JSMessageObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Undefined_JSObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Undefined_WeakArrayList {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Union_Undefined_WeakCell {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_71d7 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_b1e8 {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WasmCustomMap {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WasmExportedFunctionData {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WasmFuncRef {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WasmFunctionData {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WasmImportData {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WasmInternalFunction {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WasmModuleObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WasmStackObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_Weak_HeapObject {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WeakArrayList {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WeakFixedArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl TNode_WeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}
