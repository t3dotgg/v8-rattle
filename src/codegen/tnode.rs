// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation, machine_semantic};
use crate::src::compiler::node::Node;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::debug_objects::{CoverageInfo, StackTraceInfo};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TrustedFixedArray, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::AsyncGeneratorRequest;
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::Map;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String_};
use crate::src::objects::struct_::ForInEnumeratorHolder;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::wasm::wasm_objects::{WasmCustomMapWrapper, WasmImportData, WasmStruct, WasmTrustedInstanceData};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntaggedT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegralT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordT {
    pub _empty: u8,
}

impl WordT {
    pub const kMachineRepresentation: MachineRepresentation = machine_representation::kWord64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawPtrT {
    pub _empty: u8,
}

impl RawPtrT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kNone };
}

/// A RawPtrT that is guaranteed to point into the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxedPtrT {
    pub _empty: u8,
}

impl SandboxedPtrT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kSandboxedPointer, semantic_: machine_semantic::kInt64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawPtr<To> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<To>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word32T {
    pub _empty: u8,
}

impl Word32T {
    pub const kMachineRepresentation: MachineRepresentation = machine_representation::kWord32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32T {
    pub _empty: u8,
}

impl Int32T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32T {
    pub _empty: u8,
}

impl Uint32T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int16T {
    pub _empty: u8,
}

impl Int16T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kInt32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint16T {
    pub _empty: [u8; 2],
}

impl Uint16T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int8T {
    pub _empty: u8,
}

impl Int8T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kInt32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8T {
    pub _empty: [u8; 3],
}

impl Uint8T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord8, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word64T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdditiveSafeIntegerT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64T {
    pub _empty: u8,
}

impl Int64T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint64T {
    pub _empty: u8,
}

impl Uint64T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kUint64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntPtrT {
    pub _empty: u8,
}

impl IntPtrT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UintPtrT {
    pub _empty: u8,
}

impl UintPtrT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kUint64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerHandleT {
    pub _empty: u8,
}

impl ExternalPointerHandleT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerHandleT {
    pub _empty: u8,
}

impl CppHeapPointerHandleT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerHandleT {
    pub _empty: u8,
}

impl TrustedPointerHandleT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandleT {
    pub _empty: u8,
}

impl JSDispatchHandleT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerT {
    pub _empty: u8,
}

impl ExternalPointerT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerT {
    pub _empty: u8,
}

impl CppHeapPointerT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float16RawBitsT {
    pub _empty: u8,
}

impl Float16RawBitsT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord16, semantic_: machine_semantic::kUint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32T {
    pub _empty: u8,
}

impl Float32T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64T {
    pub _empty: u8,
}

impl Float64T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber };
}

/// Result of a comparison operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoolT {
    pub _empty: u8,
}

impl BoolT {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 };
}

/// Value type of a Turbofan node with two results.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PairT<T1, T2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T1, T2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Simd128T {
    pub _empty: u8,
}

impl Simd128T {
    pub const kMachineType: MachineType =
        MachineType { representation_: machine_representation::kSimd128, semantic_: machine_semantic::kNone };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct I8x16T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MachineTypeOf_f5527<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

impl internal_MachineTypeOf_f5527<Float32T> {
    pub const internal_value_61762: MachineType = Float32T::kMachineType;
}

impl internal_MachineTypeOf_f5527<Float64T> {
    pub const internal_value_cc3df: MachineType = Float64T::kMachineType;
}

impl internal_MachineTypeOf_f5527<RawPtrT> {
    pub const internal_value_6e3e8: MachineType = RawPtrT::kMachineType;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Object {
    pub _empty: u8,
}

impl MachineTypeOf_Object {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_HeapObject {
    pub _empty: u8,
}

impl MachineTypeOf_HeapObject {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedPointer, semantic_: machine_semantic::kAny };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_Smi {
    pub _empty: u8,
}

impl MachineTypeOf_Smi {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kTaggedSigned, semantic_: machine_semantic::kInt32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MachineTypeOf_c47fd<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_ExternalReference {
    pub _empty: u8,
}

impl MachineTypeOf_ExternalReference {
    pub const value: MachineType =
        MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kNone };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MachineTypeOf_c7c93<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

pub type MachineTypeOf_Union_AccessCheckInfo_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<AccessCheckInfo, Undefined>>;

pub type MachineTypeOf_Union_ArrayList_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<ArrayList, Undefined>>;

pub type MachineTypeOf_a328 = internal_MachineTypeOf_c7c93<internal_Union_e13b5<AsyncGeneratorRequest, Undefined>>;

pub type MachineTypeOf_Union_ByteArray_FixedArray =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<ByteArray, FixedArray>>;

pub type MachineTypeOf_Union_ByteArray_Smi = internal_MachineTypeOf_c7c93<internal_Union_e13b5<ByteArray, Smi>>;

pub type MachineTypeOf_Union_Cell_Smi = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Cell, Smi>>;

pub type MachineTypeOf_Union_Cell_Undefined = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Cell, Undefined>>;

pub type MachineTypeOf_Union_Code_Smi = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Code, Smi>>;

pub type MachineTypeOf_Union_CoverageInfo_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<CoverageInfo, Undefined>>;

pub type MachineTypeOf_Union_CppGCManagedBase_Smi =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<CppGCManagedBase, Smi>>;

pub type MachineTypeOf_Union_DescriptorArray_WasmStruct =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<DescriptorArray, WasmStruct>>;

pub type MachineTypeOf_Union_FixedArray_Smi = internal_MachineTypeOf_c7c93<internal_Union_e13b5<FixedArray, Smi>>;

pub type MachineTypeOf_Union_FixedArray_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<FixedArray, Undefined>>;

pub type MachineTypeOf_Union_FixedDoubleArray_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<FixedDoubleArray, Undefined>>;

pub type MachineTypeOf_c0c5 = internal_MachineTypeOf_c7c93<internal_Union_e13b5<FunctionTemplateInfo, Undefined>>;

pub type MachineTypeOf_eaff = internal_MachineTypeOf_c7c93<internal_Union_e13b5<FunctionTemplateRareData, Undefined>>;

pub type MachineTypeOf_Union_HeapNumber_Smi = internal_MachineTypeOf_c7c93<internal_Union_e13b5<HeapNumber, Smi>>;

pub type MachineTypeOf_Union_InterceptorInfo_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<InterceptorInfo, Undefined>>;

pub type MachineTypeOf_Union_JSArrayBuffer_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSArrayBuffer, Undefined>>;

pub type MachineTypeOf_4837 = internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSFinalizationRegistry, Undefined>>;

pub type MachineTypeOf_Union_JSFunction_Smi = internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSFunction, Smi>>;

pub type MachineTypeOf_Union_JSFunction_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSFunction, Undefined>>;

pub type MachineTypeOf_0c7e = internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSModuleNamespace, Undefined>>;

pub type MachineTypeOf_Union_JSObject_TheHole = internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSObject, TheHole>>;

pub type MachineTypeOf_JSObjectOrUndefined = internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSObject, Undefined>>;

pub type MachineTypeOf_Union_JSPromise_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSPromise, Undefined>>;

pub type MachineTypeOf_Union_JSProxy_Null = internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSProxy, Null>>;

pub type MachineTypeOf_JSPrototype = internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSReceiver, Null>>;

pub type MachineTypeOf_Union_JSReceiver_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<JSReceiver, Undefined>>;

pub type MachineTypeOf_Union_LoadHandler_Smi = internal_MachineTypeOf_c7c93<internal_Union_e13b5<LoadHandler, Smi>>;

pub type MachineTypeOf_Union_Map_WeakArrayList = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Map, WeakArrayList>>;

pub type MachineTypeOf_Union_Name_Undefined = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Name, Undefined>>;

pub type MachineTypeOf_Union_Null_WasmCustomMapWrapper =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<Null, WasmCustomMapWrapper>>;

pub type MachineTypeOf_7851 = internal_MachineTypeOf_c7c93<internal_Union_e13b5<ObjectTemplateInfo, Undefined>>;

pub type MachineTypeOf_Union_PromiseReaction_Smi =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<PromiseReaction, Smi>>;

pub type MachineTypeOf_80f9 = internal_MachineTypeOf_c7c93<internal_Union_e13b5<PrototypeSharedClosureInfo, Undefined>>;

pub type MachineTypeOf_Union_ScopeInfo_Undefined =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<ScopeInfo, Undefined>>;

pub type MachineTypeOf_Union_Script_SharedFunctionInfo =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<Script, SharedFunctionInfo>>;

pub type MachineTypeOf_Union_Script_Undefined = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Script, Undefined>>;

pub type MachineTypeOf_Union_SharedFunctionInfo_Smi =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<SharedFunctionInfo, Smi>>;

pub type MachineTypeOf_f9b5 = internal_MachineTypeOf_c7c93<internal_Union_e13b5<SharedFunctionInfo, Undefined>>;

pub type MachineTypeOf_Number = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Smi, HeapNumber>>;

pub type MachineTypeOf_Union_Smi_TheHole = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Smi, TheHole>>;

pub type MachineTypeOf_Union_Smi_Undefined = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Smi, Undefined>>;

pub type MachineTypeOf_Union_Smi_WeakArrayList = internal_MachineTypeOf_c7c93<internal_Union_e13b5<Smi, WeakArrayList>>;

pub type MachineTypeOf_Union_SourceTextModule_TheHole =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<SourceTextModule, TheHole>>;

pub type MachineTypeOf_Union_StackTraceInfo_TheHole =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<StackTraceInfo, TheHole>>;

pub type MachineTypeOf_Union_String__Undefined = internal_MachineTypeOf_c7c93<internal_Union_e13b5<String_, Undefined>>;

pub type MachineTypeOf_Union_Undefined_WeakArrayList =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<Undefined, WeakArrayList>>;

pub type MachineTypeOf_Union_Undefined_WeakCell =
    internal_MachineTypeOf_c7c93<internal_Union_e13b5<Undefined, WeakCell>>;

pub type MachineTypeOf_cb82 = internal_MachineTypeOf_c7c93<internal_Union_e13b5<WeakArrayList, WeakFixedArray>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MachineRepresentationOf_4e7d9<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

/// If T defines kMachineType, then we take the machine representation from
/// there.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MachineRepresentationOf_8e5b1<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

pub const internal_value_159b2: MachineRepresentation = machine_representation::kWord64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MachineRepresentationOf_01265<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

pub type MachineRepresentationOf_Union_AccessCheckInfo_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<AccessCheckInfo, Undefined>>;

pub type MachineRepresentationOf_Union_ArrayList_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<ArrayList, Undefined>>;

pub type MachineRepresentationOf_7dc8 =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<AsyncGeneratorRequest, Undefined>>;

pub type MachineRepresentationOf_Union_ByteArray_FixedArray =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<ByteArray, FixedArray>>;

pub type MachineRepresentationOf_Union_ByteArray_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<ByteArray, Smi>>;

pub type MachineRepresentationOf_Union_Cell_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Cell, Smi>>;

pub type MachineRepresentationOf_Union_Cell_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Cell, Undefined>>;

pub type MachineRepresentationOf_Union_Code_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Code, Smi>>;

pub type MachineRepresentationOf_Union_CoverageInfo_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<CoverageInfo, Undefined>>;

pub type MachineRepresentationOf_Union_CppGCManagedBase_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<CppGCManagedBase, Smi>>;

pub type MachineRepresentationOf_Union_DescriptorArray_WasmStruct =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<DescriptorArray, WasmStruct>>;

pub type MachineRepresentationOf_ce83 =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<FixedArray, ForInEnumeratorHolder>>;

pub type MachineRepresentationOf_Union_FixedArray_PropertyArray =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<FixedArray, PropertyArray>>;

pub type MachineRepresentationOf_Union_FixedArray_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<FixedArray, Smi>>;

pub type MachineRepresentationOf_Union_FixedArray_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<FixedArray, Undefined>>;

pub type MachineRepresentationOf_0c0e =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<FunctionTemplateInfo, Undefined>>;

pub type MachineRepresentationOf_4b68 =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<FunctionTemplateRareData, Undefined>>;

pub type MachineRepresentationOf_Union_HeapNumber_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<HeapNumber, Smi>>;

pub type MachineRepresentationOf_Union_InterceptorInfo_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<InterceptorInfo, Undefined>>;

pub type MachineRepresentationOf_Union_JSArrayBuffer_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSArrayBuffer, Undefined>>;

pub type MachineRepresentationOf_add9 =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSFinalizationRegistry, Undefined>>;

pub type MachineRepresentationOf_Union_JSFunction_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSFunction, Smi>>;

pub type MachineRepresentationOf_Union_JSFunction_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSFunction, Undefined>>;

pub type MachineRepresentationOf_4a64 =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSModuleNamespace, Undefined>>;

pub type MachineRepresentationOf_Union_JSObject_TheHole =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSObject, TheHole>>;

pub type MachineRepresentationOf_JSObjectOrUndefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSObject, Undefined>>;

pub type MachineRepresentationOf_Union_JSPromise_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSPromise, Undefined>>;

pub type MachineRepresentationOf_Union_JSProxy_Null =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSProxy, Null>>;

pub type MachineRepresentationOf_JSPrototype =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSReceiver, Null>>;

pub type MachineRepresentationOf_Union_JSReceiver_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<JSReceiver, Undefined>>;

pub type MachineRepresentationOf_Union_LoadHandler_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<LoadHandler, Smi>>;

pub type MachineRepresentationOf_Union_Map_WeakArrayList =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Map, WeakArrayList>>;

pub type MachineRepresentationOf_Union_Null_JSArray =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Null, JSArray>>;

pub type MachineRepresentationOf_Union_Null_WasmCustomMapWrapper =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Null, WasmCustomMapWrapper>>;

pub type MachineRepresentationOf_72a5 =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<ObjectTemplateInfo, Undefined>>;

pub type MachineRepresentationOf_Union_PromiseReaction_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<PromiseReaction, Smi>>;

pub type MachineRepresentationOf_6986 =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<PrototypeSharedClosureInfo, Undefined>>;

pub type MachineRepresentationOf_Union_ScopeInfo_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<ScopeInfo, Undefined>>;

pub type MachineRepresentationOf_Union_Script_SharedFunctionInfo =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Script, SharedFunctionInfo>>;

pub type MachineRepresentationOf_Union_Script_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Script, Undefined>>;

pub type MachineRepresentationOf_Union_SharedFunctionInfo_Smi =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<SharedFunctionInfo, Smi>>;

pub type MachineRepresentationOf_9468 =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<SharedFunctionInfo, Undefined>>;

pub type MachineRepresentationOf_Number = internal_MachineRepresentationOf_01265<internal_Union_e13b5<Smi, HeapNumber>>;

pub type MachineRepresentationOf_Union_Smi_TheHole =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Smi, TheHole>>;

pub type MachineRepresentationOf_Union_Smi_Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Smi, Undefined>>;

pub type MachineRepresentationOf_Union_Smi_WeakArrayList =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Smi, WeakArrayList>>;

pub type MachineRepresentationOf_Union_SourceTextModule_TheHole =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<SourceTextModule, TheHole>>;

pub type MachineRepresentationOf_Union_StackTraceInfo_TheHole =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<StackTraceInfo, TheHole>>;

pub type MachineRepresentationOf_Union_String__Undefined =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<String_, Undefined>>;

pub type MachineRepresentationOf_Union_Undefined_JSObject =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Undefined, JSObject>>;

pub type MachineRepresentationOf_Union_Undefined_WeakArrayList =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Undefined, WeakArrayList>>;

pub type MachineRepresentationOf_Union_Undefined_WeakCell =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<Undefined, WeakCell>>;

pub type MachineRepresentationOf_dc95 =
    internal_MachineRepresentationOf_01265<internal_Union_e13b5<WeakArrayList, WeakFixedArray>>;

pub const internal_value_39b55: MachineRepresentation = machine_representation::kTaggedPointer;

pub const internal_value_ba666: MachineRepresentation = machine_representation::kTagged;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_ExternalReference {
    pub _empty: u8,
}

impl MachineRepresentationOf_ExternalReference {
    pub const value: MachineRepresentation = WordT::kMachineRepresentation;
}

pub const PhiMachineRepresentationOf: MachineRepresentation = machine_representation::kWord32;

pub const PhiMachineRepresentationOf_Boolean: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_Object: MachineRepresentation = internal_value_ba666;

pub const PhiMachineRepresentationOf_RawPtrT: MachineRepresentation = internal_value_159b2;

pub const PhiMachineRepresentationOf_String_: MachineRepresentation = internal_value_39b55;

pub const PhiMachineRepresentationOf_UintPtrT: MachineRepresentation = internal_value_159b2;

pub const PhiMachineRepresentationOf_JSAny: MachineRepresentation = internal_value_ba666;

pub const PhiMachineRepresentationOf_Number: MachineRepresentation = internal_value_ba666;

/// TNode<T> is an SSA value with the static type tag T, which is one of the
/// following:
///   - MaybeObject> represents the type of all tagged values, including weak
///     pointers.
///   - a subclass of internal::Object represents a non-weak tagged type.
///   - a subclass of internal::UntaggedT represents an untagged type
///   - ExternalReference
///   - PairT<T1, T2> for an operation returning two values, with types T1
///     and T2
///   - UnionOf<T1, T2, ...> represents a value of one of types T1, T2, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNode<T> {
    pub node_: *mut Node,
    pub _of: std::marker::PhantomData<T>,
}

pub type TNode_PairT_Int32T_BoolT = TNode<PairT<Int32T, BoolT>>;

pub type TNode_PairT_Int64T_BoolT = TNode<PairT<Int64T, BoolT>>;

pub type TNode_PairT_IntPtrT_BoolT = TNode<PairT<IntPtrT, BoolT>>;

pub type TNode_PairT_Object_Object = TNode<PairT<Object, Object>>;

pub type TNode_PairT_Object_Smi = TNode<PairT<Object, Smi>>;

pub type TNode_PairT_Word32T_Word32T = TNode<PairT<Word32T, Word32T>>;

pub type TNode_Union_AccessCheckInfo_Undefined = TNode<internal_Union_e13b5<AccessCheckInfo, Undefined>>;

pub type TNode_Union_ArrayList_Undefined = TNode<internal_Union_e13b5<ArrayList, Undefined>>;

pub type TNode_1747 = TNode<internal_Union_e13b5<AsyncGeneratorRequest, Undefined>>;

pub type TNode_Union_ByteArray_FixedArray = TNode<internal_Union_e13b5<ByteArray, FixedArray>>;

pub type TNode_Union_ByteArray_Smi = TNode<internal_Union_e13b5<ByteArray, Smi>>;

pub type TNode_Union_Cell_Smi = TNode<internal_Union_e13b5<Cell, Smi>>;

pub type TNode_Union_Cell_Undefined = TNode<internal_Union_e13b5<Cell, Undefined>>;

pub type TNode_Union_Code_Smi = TNode<internal_Union_e13b5<Code, Smi>>;

pub type TNode_Union_CoverageInfo_Undefined = TNode<internal_Union_e13b5<CoverageInfo, Undefined>>;

pub type TNode_Union_CppGCManagedBase_Smi = TNode<internal_Union_e13b5<CppGCManagedBase, Smi>>;

pub type TNode_Union_DescriptorArray_WasmStruct = TNode<internal_Union_e13b5<DescriptorArray, WasmStruct>>;

pub type TNode_Union_FeedbackVector_Undefined = TNode<internal_Union_e13b5<FeedbackVector, Undefined>>;

pub type TNode_51b6 = TNode<internal_Union_e13b5<FixedArray, ForInEnumeratorHolder>>;

pub type TNode_Union_FixedArray_PropertyArray = TNode<internal_Union_e13b5<FixedArray, PropertyArray>>;

pub type TNode_Union_FixedArray_Smi = TNode<internal_Union_e13b5<FixedArray, Smi>>;

pub type TNode_Union_FixedArray_Undefined = TNode<internal_Union_e13b5<FixedArray, Undefined>>;

pub type TNode_Union_FixedDoubleArray_Undefined = TNode<internal_Union_e13b5<FixedDoubleArray, Undefined>>;

pub type TNode_3794 = TNode<internal_Union_e13b5<FunctionTemplateInfo, Undefined>>;

pub type TNode_82bf = TNode<internal_Union_e13b5<FunctionTemplateRareData, Undefined>>;

pub type TNode_Union_HeapNumber_Smi = TNode<internal_Union_e13b5<HeapNumber, Smi>>;

pub type TNode_7ba5 = TNode<internal_Union_e13b5<HeapNumber, UninitializedHeapNumber>>;

pub type TNode_Union_HeapObject_TaggedIndex = TNode<internal_Union_e13b5<HeapObject, TaggedIndex>>;

pub type TNode_Union_InterceptorInfo_Undefined = TNode<internal_Union_e13b5<InterceptorInfo, Undefined>>;

pub type TNode_Union_JSArrayBuffer_Undefined = TNode<internal_Union_e13b5<JSArrayBuffer, Undefined>>;

pub type TNode_a011 = TNode<internal_Union_e13b5<JSFinalizationRegistry, Undefined>>;

pub type TNode_Union_JSFunction_Smi = TNode<internal_Union_e13b5<JSFunction, Smi>>;

pub type TNode_Union_JSFunction_Undefined = TNode<internal_Union_e13b5<JSFunction, Undefined>>;

pub type TNode_Union_JSMessageObject_TheHole = TNode<internal_Union_e13b5<JSMessageObject, TheHole>>;

pub type TNode_2846 = TNode<internal_Union_e13b5<JSModuleNamespace, Undefined>>;

pub type TNode_Union_JSObject_TheHole = TNode<internal_Union_e13b5<JSObject, TheHole>>;

pub type TNode_JSObjectOrUndefined = TNode<internal_Union_e13b5<JSObject, Undefined>>;

pub type TNode_Union_JSPromise_Undefined = TNode<internal_Union_e13b5<JSPromise, Undefined>>;

pub type TNode_Union_JSProxy_Null = TNode<internal_Union_e13b5<JSProxy, Null>>;

pub type TNode_JSPrototype = TNode<internal_Union_e13b5<JSReceiver, Null>>;

pub type TNode_Union_JSReceiver_Undefined = TNode<internal_Union_e13b5<JSReceiver, Undefined>>;

pub type TNode_Union_LoadHandler_Smi = TNode<internal_Union_e13b5<LoadHandler, Smi>>;

pub type TNode_Union_Map_WeakArrayList = TNode<internal_Union_e13b5<Map, WeakArrayList>>;

pub type TNode_Union_Name_Undefined = TNode<internal_Union_e13b5<Name, Undefined>>;

pub type TNode_Union_Null_JSArray = TNode<internal_Union_e13b5<Null, JSArray>>;

pub type TNode_Union_Null_JSReceiver = TNode<internal_Union_e13b5<Null, JSReceiver>>;

pub type TNode_Union_Null_WasmCustomMapWrapper = TNode<internal_Union_e13b5<Null, WasmCustomMapWrapper>>;

pub type TNode_915d = TNode<internal_Union_e13b5<ObjectTemplateInfo, Undefined>>;

pub type TNode_Union_PromiseReaction_Smi = TNode<internal_Union_e13b5<PromiseReaction, Smi>>;

pub type TNode_9fc7 = TNode<internal_Union_e13b5<PropertyDescriptorObject, Undefined>>;

pub type TNode_5144 = TNode<internal_Union_e13b5<PrototypeSharedClosureInfo, Undefined>>;

pub type TNode_Union_ScopeInfo_Undefined = TNode<internal_Union_e13b5<ScopeInfo, Undefined>>;

pub type TNode_Union_Script_SharedFunctionInfo = TNode<internal_Union_e13b5<Script, SharedFunctionInfo>>;

pub type TNode_Union_Script_Undefined = TNode<internal_Union_e13b5<Script, Undefined>>;

pub type TNode_Union_SeqOneByteString_String_ = TNode<internal_Union_e13b5<SeqOneByteString, String_>>;

pub type TNode_Union_SeqTwoByteString_String_ = TNode<internal_Union_e13b5<SeqTwoByteString, String_>>;

pub type TNode_Union_SharedFunctionInfo_Smi = TNode<internal_Union_e13b5<SharedFunctionInfo, Smi>>;

pub type TNode_4ac6 = TNode<internal_Union_e13b5<SharedFunctionInfo, Undefined>>;

pub type TNode_Union_Smi_Context = TNode<internal_Union_e13b5<Smi, Context>>;

pub type TNode_Number = TNode<internal_Union_e13b5<Smi, HeapNumber>>;

pub type TNode_Union_Smi_TheHole = TNode<internal_Union_e13b5<Smi, TheHole>>;

pub type TNode_Union_Smi_TrustedFixedArray = TNode<internal_Union_e13b5<Smi, TrustedFixedArray>>;

pub type TNode_Union_Smi_Undefined = TNode<internal_Union_e13b5<Smi, Undefined>>;

pub type TNode_Union_Smi_WeakArrayList = TNode<internal_Union_e13b5<Smi, WeakArrayList>>;

pub type TNode_Union_SourceTextModule_TheHole = TNode<internal_Union_e13b5<SourceTextModule, TheHole>>;

pub type TNode_Union_StackTraceInfo_TheHole = TNode<internal_Union_e13b5<StackTraceInfo, TheHole>>;

pub type TNode_Union_String__Undefined = TNode<internal_Union_e13b5<String_, Undefined>>;

pub type TNode_Union_TheHole_JSMessageObject = TNode<internal_Union_e13b5<TheHole, JSMessageObject>>;

pub type TNode_Union_Undefined_FeedbackVector = TNode<internal_Union_e13b5<Undefined, FeedbackVector>>;

pub type TNode_Union_Undefined_JSObject = TNode<internal_Union_e13b5<Undefined, JSObject>>;

pub type TNode_Union_Undefined_WeakArrayList = TNode<internal_Union_e13b5<Undefined, WeakArrayList>>;

pub type TNode_Union_Undefined_WeakCell = TNode<internal_Union_e13b5<Undefined, WeakCell>>;

pub type TNode_71d7 = TNode<internal_Union_e13b5<WasmImportData, WasmTrustedInstanceData>>;

pub type TNode_b1e8 = TNode<internal_Union_e13b5<WeakArrayList, WeakFixedArray>>;

impl<T: Copy> TNode<T> {
    #[inline]
    pub unsafe fn new_T<U: Copy>(other: TNode<U>) -> Self { Self { node_: other.node_, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new() -> Self { Self { node_: std::ptr::null_mut::<Node>(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.node_.is_null() }

    #[inline]
    pub unsafe fn UncheckedCast(node: *mut Node) -> Self { Self::new_Node_ptr(node) }

    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { node_: node, _of: std::marker::PhantomData } }
}

/// SloppyTNode<T> is a variant of TNode<T> and allows implicit casts from
/// Node*. It is intended for function arguments as long as some call sites
/// still use untyped Node* arguments.
/// TODO(turbofan): Delete this class once transition is finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyTNode<T> {
    pub base: TNode<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> SloppyTNode<T> {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        Self { base: TNode::<T>::new_Node_ptr(node), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_new_T_456_79adf(other: TNode<T>) -> Self {
        Self { base: other, _of: std::marker::PhantomData }
    }
}

impl SloppyTNode<Word32T> {
    #[inline]
    pub unsafe fn internal_new_T_456_7f2cd<U: Copy>(other: TNode<U>) -> Self {
        Self { base: TNode::<Word32T>::new_T::<U>(other), _of: std::marker::PhantomData }
    }
}
