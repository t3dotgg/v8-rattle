// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::compiler::node::Node;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
use crate::src::objects::arguments::JSArgumentsObject;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext, ScriptContextTable};
use crate::src::objects::debug_objects::{CoverageInfo, StackTraceInfo};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{GlobalDictionary, NameDictionary, NumberDictionary, SimpleNameDictionary};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TrustedFixedArray, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::hash_table::{EphemeronHashTable, HashTableBase, NameToIndexHashTable};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{HashTableHole, Hole, StaleRegister, TdzHole, TheHole};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_collection::{JSMap, JSWeakCollection};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{
    AsyncGeneratorRequest, JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject,
};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_objects::{JSGlobalProxy, JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpResult, RegExpData};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::Microtask;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, Oddball, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::struct_::ForInEnumeratorHolder;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{ClearedWeakValue, ReadOnly, Weak};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{
    Union, UnionBigInt_2, UnionHeapNumberBigInt, UnionHeapNumberBigInt_4, UnionHeapNumberSharedFunctionInfo,
    UnionHeapNumberTheHole, UnionHeapObject, UnionHeapObjectWeakHeapObject, UnionMapTheHole, UnionNameDictionary,
    UnionSmiHeapObject,
};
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
    pub const MACHINE_REPRESENTATION: MachineRepresentation = MachineRepresentation::Word64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawPtrT {
    pub _empty: u8,
}

impl RawPtrT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::None };
}

/// A RawPtrT that is guaranteed to point into the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxedPtrT {
    pub _empty: u8,
}

impl SandboxedPtrT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::SandboxedPointer, semantic: MachineSemantic::Int64 };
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
    pub const MACHINE_REPRESENTATION: MachineRepresentation = MachineRepresentation::Word32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32T {
    pub _empty: u8,
}

impl Int32T {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32T {
    pub _empty: u8,
}

impl Uint32T {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int16T {
    pub _empty: u8,
}

impl Int16T {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Int32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint16T {
    pub _empty: [u8; 2],
}

impl Uint16T {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Uint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int8T {
    pub _empty: u8,
}

impl Int8T {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Int32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8T {
    pub _empty: [u8; 3],
}

impl Uint8T {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Uint32 };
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
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint64T {
    pub _empty: u8,
}

impl Uint64T {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Uint64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntPtrT {
    pub _empty: u8,
}

impl IntPtrT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UintPtrT {
    pub _empty: u8,
}

impl UintPtrT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Uint64 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerHandleT {
    pub _empty: u8,
}

impl ExternalPointerHandleT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerHandleT {
    pub _empty: u8,
}

impl CppHeapPointerHandleT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerHandleT {
    pub _empty: u8,
}

impl TrustedPointerHandleT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandleT {
    pub _empty: u8,
}

impl JSDispatchHandleT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerT {
    pub _empty: u8,
}

impl ExternalPointerT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerT {
    pub _empty: u8,
}

impl CppHeapPointerT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float16RawBitsT {
    pub _empty: u8,
}

impl Float16RawBitsT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Uint32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32T {
    pub _empty: u8,
}

impl Float32T {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64T {
    pub _empty: u8,
}

impl Float64T {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number };
}

/// Result of a comparison operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoolT {
    pub _empty: u8,
}

impl BoolT {
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 };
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
    pub const MACHINE_TYPE: MachineType =
        MachineType { representation: MachineRepresentation::Simd128, semantic: MachineSemantic::None };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct I8x16T {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_2<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

impl MachineTypeOf_2<Float32T> {
    pub const VALUE: MachineType = Float32T::MACHINE_TYPE;
}

impl MachineTypeOf_2<Float64T> {
    pub const VALUE: MachineType = Float64T::MACHINE_TYPE;
}

impl MachineTypeOf_2<RawPtrT> {
    pub const VALUE: MachineType = RawPtrT::MACHINE_TYPE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOfObject {
    pub _empty: u8,
}

impl MachineTypeOfObject {
    pub const VALUE: MachineType =
        MachineType { representation: MachineRepresentation::Tagged, semantic: MachineSemantic::Any };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOfHeapObject {
    pub _empty: u8,
}

impl MachineTypeOfHeapObject {
    pub const VALUE: MachineType =
        MachineType { representation: MachineRepresentation::TaggedPointer, semantic: MachineSemantic::Any };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOfSmi {
    pub _empty: u8,
}

impl MachineTypeOfSmi {
    pub const VALUE: MachineType =
        MachineType { representation: MachineRepresentation::TaggedSigned, semantic: MachineSemantic::Int32 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_3<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOfExternalReference {
    pub _empty: u8,
}

impl MachineTypeOfExternalReference {
    pub const VALUE: MachineType =
        MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::None };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

pub type MachineTypeOfAccessCheckInfo = MachineTypeOf<Union<AccessCheckInfo, Undefined>>;

pub type MachineTypeOfArrayList = MachineTypeOf<Union<ArrayList, Undefined>>;

pub type MachineTypeOfAsyncGeneratorRequest = MachineTypeOf<Union<AsyncGeneratorRequest, Undefined>>;

pub type MachineTypeOfByteArrayFixedArray = MachineTypeOf<Union<ByteArray, FixedArray>>;

pub type MachineTypeOfByteArraySmi = MachineTypeOf<Union<ByteArray, Smi>>;

pub type MachineTypeOfCellSmi = MachineTypeOf<Union<Cell, Smi>>;

pub type MachineTypeOfCellUndefined = MachineTypeOf<Union<Cell, Undefined>>;

pub type MachineTypeOfCode = MachineTypeOf<Union<Code, Smi>>;

pub type MachineTypeOfCoverageInfo = MachineTypeOf<Union<CoverageInfo, Undefined>>;

pub type MachineTypeOfCppGCManagedBase = MachineTypeOf<Union<CppGCManagedBase, Smi>>;

pub type MachineTypeOfDescriptorArray = MachineTypeOf<Union<DescriptorArray, WasmStruct>>;

pub type MachineTypeOfFixedArraySmi = MachineTypeOf<Union<FixedArray, Smi>>;

pub type MachineTypeOfFixedArrayUndefined = MachineTypeOf<Union<FixedArray, Undefined>>;

pub type MachineTypeOfFixedDoubleArray = MachineTypeOf<Union<FixedDoubleArray, Undefined>>;

pub type MachineTypeOfFunctionTemplateInfo = MachineTypeOf<Union<FunctionTemplateInfo, Undefined>>;

pub type MachineTypeOfFunctionTemplateRareData = MachineTypeOf<Union<FunctionTemplateRareData, Undefined>>;

pub type MachineTypeOfHeapNumber = MachineTypeOf<Union<HeapNumber, Smi>>;

pub type MachineTypeOfInterceptorInfo = MachineTypeOf<Union<InterceptorInfo, Undefined>>;

pub type MachineTypeOfJSArrayBuffer = MachineTypeOf<Union<JSArrayBuffer, Undefined>>;

pub type MachineTypeOfJSFinalizationRegistry = MachineTypeOf<Union<JSFinalizationRegistry, Undefined>>;

pub type MachineTypeOfJSFunctionSmi = MachineTypeOf<Union<JSFunction, Smi>>;

pub type MachineTypeOfJSFunctionUndefined = MachineTypeOf<Union<JSFunction, Undefined>>;

pub type MachineTypeOfJSModuleNamespace = MachineTypeOf<Union<JSModuleNamespace, Undefined>>;

pub type MachineTypeOfJSObject = MachineTypeOf<Union<JSObject, TheHole>>;

pub type MachineTypeOfJSObjectOrUndefined = MachineTypeOf<Union<JSObject, Undefined>>;

pub type MachineTypeOfJSPromise = MachineTypeOf<Union<JSPromise, Undefined>>;

pub type MachineTypeOfJSProxy = MachineTypeOf<Union<JSProxy, Null>>;

pub type MachineTypeOfJSPrototype = MachineTypeOf<Union<JSReceiver, Null>>;

pub type MachineTypeOfJSReceiver = MachineTypeOf<Union<JSReceiver, Undefined>>;

pub type MachineTypeOfLoadHandler = MachineTypeOf<Union<LoadHandler, Smi>>;

pub type MachineTypeOfMap = MachineTypeOf<Union<Map, WeakArrayList>>;

pub type MachineTypeOfName = MachineTypeOf<Union<Name, Undefined>>;

pub type MachineTypeOfNull = MachineTypeOf<Union<Null, WasmCustomMapWrapper>>;

pub type MachineTypeOfObjectTemplateInfo = MachineTypeOf<Union<ObjectTemplateInfo, Undefined>>;

pub type MachineTypeOfPromiseReaction = MachineTypeOf<Union<PromiseReaction, Smi>>;

pub type MachineTypeOfPrototypeSharedClosureInfo = MachineTypeOf<Union<PrototypeSharedClosureInfo, Undefined>>;

pub type MachineTypeOfScopeInfo = MachineTypeOf<Union<ScopeInfo, Undefined>>;

pub type MachineTypeOfScriptSharedFunctionInfo = MachineTypeOf<Union<Script, SharedFunctionInfo>>;

pub type MachineTypeOfScriptUndefined = MachineTypeOf<Union<Script, Undefined>>;

pub type MachineTypeOfSharedFunctionInfoSmi = MachineTypeOf<Union<SharedFunctionInfo, Smi>>;

pub type MachineTypeOfSharedFunctionInfoUndefined = MachineTypeOf<Union<SharedFunctionInfo, Undefined>>;

pub type MachineTypeOfNumber = MachineTypeOf<Union<Smi, HeapNumber>>;

pub type MachineTypeOfSmiUnionTheHole = MachineTypeOf<Union<Smi, TheHole>>;

pub type MachineTypeOfSmiUnionUndefined = MachineTypeOf<Union<Smi, Undefined>>;

pub type MachineTypeOfSmiUnionWeakArrayList = MachineTypeOf<Union<Smi, WeakArrayList>>;

pub type MachineTypeOfSourceTextModule = MachineTypeOf<Union<SourceTextModule, TheHole>>;

pub type MachineTypeOfStackTraceInfo = MachineTypeOf<Union<StackTraceInfo, TheHole>>;

pub type MachineTypeOfString = MachineTypeOf<Union<String, Undefined>>;

pub type MachineTypeOfUndefinedWeakArrayList = MachineTypeOf<Union<Undefined, WeakArrayList>>;

pub type MachineTypeOfUndefinedWeakCell = MachineTypeOf<Union<Undefined, WeakCell>>;

pub type MachineTypeOfWeakArrayList = MachineTypeOf<Union<WeakArrayList, WeakFixedArray>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_2<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

/// If T defines MACHINE_TYPE, then we take the machine representation from
/// there.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_3<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

pub const MACHINE_REPRESENTATION_OF_VALUE: MachineRepresentation = MachineRepresentation::Word64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf<Type> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Type>,
}

pub type MachineRepresentationOfAccessCheckInfo = MachineRepresentationOf<Union<AccessCheckInfo, Undefined>>;

pub type MachineRepresentationOfArrayList = MachineRepresentationOf<Union<ArrayList, Undefined>>;

pub type MachineRepresentationOfAsyncGeneratorRequest =
    MachineRepresentationOf<Union<AsyncGeneratorRequest, Undefined>>;

pub type MachineRepresentationOfByteArrayFixedArray = MachineRepresentationOf<Union<ByteArray, FixedArray>>;

pub type MachineRepresentationOfByteArraySmi = MachineRepresentationOf<Union<ByteArray, Smi>>;

pub type MachineRepresentationOfCellSmi = MachineRepresentationOf<Union<Cell, Smi>>;

pub type MachineRepresentationOfCellUndefined = MachineRepresentationOf<Union<Cell, Undefined>>;

pub type MachineRepresentationOfCode = MachineRepresentationOf<Union<Code, Smi>>;

pub type MachineRepresentationOfCoverageInfo = MachineRepresentationOf<Union<CoverageInfo, Undefined>>;

pub type MachineRepresentationOfCppGCManagedBase = MachineRepresentationOf<Union<CppGCManagedBase, Smi>>;

pub type MachineRepresentationOfDescriptorArray = MachineRepresentationOf<Union<DescriptorArray, WasmStruct>>;

pub type MachineRepresentationOfFixedArrayForInEnumeratorHolder =
    MachineRepresentationOf<Union<FixedArray, ForInEnumeratorHolder>>;

pub type MachineRepresentationOfFixedArrayPropertyArray = MachineRepresentationOf<Union<FixedArray, PropertyArray>>;

pub type MachineRepresentationOfFixedArraySmi = MachineRepresentationOf<Union<FixedArray, Smi>>;

pub type MachineRepresentationOfFixedArrayUndefined = MachineRepresentationOf<Union<FixedArray, Undefined>>;

pub type MachineRepresentationOfFunctionTemplateInfo = MachineRepresentationOf<Union<FunctionTemplateInfo, Undefined>>;

pub type MachineRepresentationOfFunctionTemplateRareData =
    MachineRepresentationOf<Union<FunctionTemplateRareData, Undefined>>;

pub type MachineRepresentationOfHeapNumber = MachineRepresentationOf<Union<HeapNumber, Smi>>;

pub type MachineRepresentationOfInterceptorInfo = MachineRepresentationOf<Union<InterceptorInfo, Undefined>>;

pub type MachineRepresentationOfJSArrayBuffer = MachineRepresentationOf<Union<JSArrayBuffer, Undefined>>;

pub type MachineRepresentationOfJSFinalizationRegistry =
    MachineRepresentationOf<Union<JSFinalizationRegistry, Undefined>>;

pub type MachineRepresentationOfJSFunctionSmi = MachineRepresentationOf<Union<JSFunction, Smi>>;

pub type MachineRepresentationOfJSFunctionUndefined = MachineRepresentationOf<Union<JSFunction, Undefined>>;

pub type MachineRepresentationOfJSModuleNamespace = MachineRepresentationOf<Union<JSModuleNamespace, Undefined>>;

pub type MachineRepresentationOfJSObject = MachineRepresentationOf<Union<JSObject, TheHole>>;

pub type MachineRepresentationOfJSObjectOrUndefined = MachineRepresentationOf<Union<JSObject, Undefined>>;

pub type MachineRepresentationOfJSPromise = MachineRepresentationOf<Union<JSPromise, Undefined>>;

pub type MachineRepresentationOfJSProxy = MachineRepresentationOf<Union<JSProxy, Null>>;

pub type MachineRepresentationOfJSPrototype = MachineRepresentationOf<Union<JSReceiver, Null>>;

pub type MachineRepresentationOfJSReceiver = MachineRepresentationOf<Union<JSReceiver, Undefined>>;

pub type MachineRepresentationOfLoadHandler = MachineRepresentationOf<Union<LoadHandler, Smi>>;

pub type MachineRepresentationOfMap = MachineRepresentationOf<Union<Map, WeakArrayList>>;

pub type MachineRepresentationOfNullJSArray = MachineRepresentationOf<Union<Null, JSArray>>;

pub type MachineRepresentationOfNullWasmCustomMapWrapper = MachineRepresentationOf<Union<Null, WasmCustomMapWrapper>>;

pub type MachineRepresentationOfObjectTemplateInfo = MachineRepresentationOf<Union<ObjectTemplateInfo, Undefined>>;

pub type MachineRepresentationOfPromiseReaction = MachineRepresentationOf<Union<PromiseReaction, Smi>>;

pub type MachineRepresentationOfPrototypeSharedClosureInfo =
    MachineRepresentationOf<Union<PrototypeSharedClosureInfo, Undefined>>;

pub type MachineRepresentationOfScopeInfo = MachineRepresentationOf<Union<ScopeInfo, Undefined>>;

pub type MachineRepresentationOfScriptSharedFunctionInfo = MachineRepresentationOf<Union<Script, SharedFunctionInfo>>;

pub type MachineRepresentationOfScriptUndefined = MachineRepresentationOf<Union<Script, Undefined>>;

pub type MachineRepresentationOfSharedFunctionInfoSmi = MachineRepresentationOf<Union<SharedFunctionInfo, Smi>>;

pub type MachineRepresentationOfSharedFunctionInfoUndefined =
    MachineRepresentationOf<Union<SharedFunctionInfo, Undefined>>;

pub type MachineRepresentationOfNumber = MachineRepresentationOf<Union<Smi, HeapNumber>>;

pub type MachineRepresentationOfSmiTheHole = MachineRepresentationOf<Union<Smi, TheHole>>;

pub type MachineRepresentationOfSmiUndefined = MachineRepresentationOf<Union<Smi, Undefined>>;

pub type MachineRepresentationOfSmiWeakArrayList = MachineRepresentationOf<Union<Smi, WeakArrayList>>;

pub type MachineRepresentationOfSourceTextModule = MachineRepresentationOf<Union<SourceTextModule, TheHole>>;

pub type MachineRepresentationOfStackTraceInfo = MachineRepresentationOf<Union<StackTraceInfo, TheHole>>;

pub type MachineRepresentationOfString = MachineRepresentationOf<Union<String, Undefined>>;

pub type MachineRepresentationOfUndefinedJSObject = MachineRepresentationOf<Union<Undefined, JSObject>>;

pub type MachineRepresentationOfUndefinedWeakArrayList = MachineRepresentationOf<Union<Undefined, WeakArrayList>>;

pub type MachineRepresentationOfUndefinedWeakCell = MachineRepresentationOf<Union<Undefined, WeakCell>>;

pub type MachineRepresentationOfWeakArrayList = MachineRepresentationOf<Union<WeakArrayList, WeakFixedArray>>;

pub const MACHINE_REPRESENTATION_OF_VALUE_2: MachineRepresentation = MachineRepresentation::TaggedPointer;

pub const MACHINE_REPRESENTATION_OF_VALUE_3: MachineRepresentation = MachineRepresentation::Tagged;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOfExternalReference {
    pub _empty: u8,
}

impl MachineRepresentationOfExternalReference {
    pub const VALUE: MachineRepresentation = WordT::MACHINE_REPRESENTATION;
}

pub const PHI_MACHINE_REPRESENTATION_OF: MachineRepresentation = MachineRepresentation::Word32;

pub const PHI_MACHINE_REPRESENTATION_OF_BOOLEAN: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_OBJECT: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE_3;

pub const PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE;

pub const PHI_MACHINE_REPRESENTATION_OF_STRING: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE;

pub const PHI_MACHINE_REPRESENTATION_OF_JS_ANY: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE_3;

pub const PHI_MACHINE_REPRESENTATION_OF_NUMBER: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE_3;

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
    pub node: *mut Node,
    pub _of: std::marker::PhantomData<T>,
}

pub type TNodeInt32T = TNode<PairT<Int32T, BoolT>>;

pub type TNodeInt64T = TNode<PairT<Int64T, BoolT>>;

pub type TNodeIntPtrT = TNode<PairT<IntPtrT, BoolT>>;

pub type TNodeObjectObject = TNode<PairT<Object, Object>>;

pub type TNodeObjectSmi = TNode<PairT<Object, Smi>>;

pub type TNodeWord32T = TNode<PairT<Word32T, Word32T>>;

pub type TNodeAccessCheckInfo = TNode<Union<AccessCheckInfo, Undefined>>;

pub type TNodeArrayList = TNode<Union<ArrayList, Undefined>>;

pub type TNodeAsyncGeneratorRequest = TNode<Union<AsyncGeneratorRequest, Undefined>>;

pub type TNodeByteArrayFixedArray = TNode<Union<ByteArray, FixedArray>>;

pub type TNodeByteArraySmi = TNode<Union<ByteArray, Smi>>;

pub type TNodeCellSmi = TNode<Union<Cell, Smi>>;

pub type TNodeCellUndefined = TNode<Union<Cell, Undefined>>;

pub type TNodeCode = TNode<Union<Code, Smi>>;

pub type TNodeCoverageInfo = TNode<Union<CoverageInfo, Undefined>>;

pub type TNodeCppGCManagedBase = TNode<Union<CppGCManagedBase, Smi>>;

pub type TNodeDescriptorArray = TNode<Union<DescriptorArray, WasmStruct>>;

pub type TNodeFeedbackVector = TNode<Union<FeedbackVector, Undefined>>;

pub type TNodeFixedArrayForInEnumeratorHolder = TNode<Union<FixedArray, ForInEnumeratorHolder>>;

pub type TNodeFixedArrayPropertyArray = TNode<Union<FixedArray, PropertyArray>>;

pub type TNodeFixedArraySmi = TNode<Union<FixedArray, Smi>>;

pub type TNodeFixedArrayUndefined = TNode<Union<FixedArray, Undefined>>;

pub type TNodeFixedDoubleArray = TNode<Union<FixedDoubleArray, Undefined>>;

pub type TNodeFunctionTemplateInfo = TNode<Union<FunctionTemplateInfo, Undefined>>;

pub type TNodeFunctionTemplateRareData = TNode<Union<FunctionTemplateRareData, Undefined>>;

pub type TNodeHeapNumberSmi = TNode<Union<HeapNumber, Smi>>;

pub type TNodeHeapNumberUninitializedHeapNumber = TNode<Union<HeapNumber, UninitializedHeapNumber>>;

pub type TNodeHeapObject = TNode<Union<HeapObject, TaggedIndex>>;

pub type TNodeInterceptorInfo = TNode<Union<InterceptorInfo, Undefined>>;

pub type TNodeJSArrayBuffer = TNode<Union<JSArrayBuffer, Undefined>>;

pub type TNodeJSFinalizationRegistry = TNode<Union<JSFinalizationRegistry, Undefined>>;

pub type TNodeJSFunctionSmi = TNode<Union<JSFunction, Smi>>;

pub type TNodeJSFunctionUndefined = TNode<Union<JSFunction, Undefined>>;

pub type TNodeJSMessageObject = TNode<Union<JSMessageObject, TheHole>>;

pub type TNodeJSModuleNamespace = TNode<Union<JSModuleNamespace, Undefined>>;

pub type TNodeJSObject = TNode<Union<JSObject, TheHole>>;

pub type TNodeJSObjectOrUndefined = TNode<Union<JSObject, Undefined>>;

pub type TNodeJSPromise = TNode<Union<JSPromise, Undefined>>;

pub type TNodeJSProxy = TNode<Union<JSProxy, Null>>;

pub type TNodeJSPrototype = TNode<Union<JSReceiver, Null>>;

pub type TNodeJSReceiver = TNode<Union<JSReceiver, Undefined>>;

pub type TNodeLoadHandler = TNode<Union<LoadHandler, Smi>>;

pub type TNodeMap = TNode<Union<Map, WeakArrayList>>;

pub type TNodeName = TNode<Union<Name, Undefined>>;

pub type TNodeNullJSArray = TNode<Union<Null, JSArray>>;

pub type TNodeNullJSReceiver = TNode<Union<Null, JSReceiver>>;

pub type TNodeNullWasmCustomMapWrapper = TNode<Union<Null, WasmCustomMapWrapper>>;

pub type TNodeObjectTemplateInfo = TNode<Union<ObjectTemplateInfo, Undefined>>;

pub type TNodePromiseReaction = TNode<Union<PromiseReaction, Smi>>;

pub type TNodePropertyDescriptorObject = TNode<Union<PropertyDescriptorObject, Undefined>>;

pub type TNodePrototypeSharedClosureInfo = TNode<Union<PrototypeSharedClosureInfo, Undefined>>;

pub type TNodeScopeInfo = TNode<Union<ScopeInfo, Undefined>>;

pub type TNodeScriptSharedFunctionInfo = TNode<Union<Script, SharedFunctionInfo>>;

pub type TNodeScriptUndefined = TNode<Union<Script, Undefined>>;

pub type TNodeSeqOneByteString = TNode<Union<SeqOneByteString, String>>;

pub type TNodeSeqTwoByteString = TNode<Union<SeqTwoByteString, String>>;

pub type TNodeSharedFunctionInfoSmi = TNode<Union<SharedFunctionInfo, Smi>>;

pub type TNodeSharedFunctionInfoUndefined = TNode<Union<SharedFunctionInfo, Undefined>>;

pub type TNodeSmiContext = TNode<Union<Smi, Context>>;

pub type TNodeNumber = TNode<Union<Smi, HeapNumber>>;

pub type TNodeSmiTheHole = TNode<Union<Smi, TheHole>>;

pub type TNodeSmiTrustedFixedArray = TNode<Union<Smi, TrustedFixedArray>>;

pub type TNodeSmiUndefined = TNode<Union<Smi, Undefined>>;

pub type TNodeSmiWeakArrayList = TNode<Union<Smi, WeakArrayList>>;

pub type TNodeSourceTextModule = TNode<Union<SourceTextModule, TheHole>>;

pub type TNodeStackTraceInfo = TNode<Union<StackTraceInfo, TheHole>>;

pub type TNodeString = TNode<Union<String, Undefined>>;

pub type TNodeTheHole = TNode<Union<TheHole, JSMessageObject>>;

pub type TNodeUndefinedFeedbackVector = TNode<Union<Undefined, FeedbackVector>>;

pub type TNodeUndefinedJSObject = TNode<Union<Undefined, JSObject>>;

pub type TNodeUndefinedWeakArrayList = TNode<Union<Undefined, WeakArrayList>>;

pub type TNodeUndefinedWeakCell = TNode<Union<Undefined, WeakCell>>;

pub type TNodeWasmImportData = TNode<Union<WasmImportData, WasmTrustedInstanceData>>;

pub type TNodeWeakArrayList = TNode<Union<WeakArrayList, WeakFixedArray>>;

impl<T: Copy> TNode<T> {
    #[inline]
    pub unsafe fn from_t_node_read_only(other: TNode<ReadOnly<T>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_false(other: TNode<False>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_false_read_only(other: TNode<ReadOnly<False>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_true_read_only(other: TNode<ReadOnly<True>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_true(other: TNode<True>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_native_context(other: TNode<NativeContext>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_store_handler(other: TNode<StoreHandler>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_regexp_data(other: TNode<RegExpData>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ephemeron_hash_table(other: TNode<EphemeronHashTable>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_global_dictionary(other: TNode<GlobalDictionary>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_name_dictionary(other: TNode<NameDictionary>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_number_dictionary(other: TNode<NumberDictionary>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ordered_hash_map(other: TNode<OrderedHashMap>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ordered_hash_set(other: TNode<OrderedHashSet>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ordered_name_dictionary(other: TNode<OrderedNameDictionary>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_simple_name_dictionary(other: TNode<SimpleNameDictionary>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array(other: TNode<FixedArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_double_array(other: TNode<FixedDoubleArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_read_only(other: TNode<ReadOnly<FixedArray>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_allocation_site(other: TNode<AllocationSite>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_array_list(other: TNode<ArrayList>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_async_generator_request(other: TNode<AsyncGeneratorRequest>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_bigint(other: TNode<BigInt>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_byte_array(other: TNode<ByteArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_bytecode_array(other: TNode<BytecodeArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_closure_feedback_cell_array(other: TNode<ClosureFeedbackCellArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_code(other: TNode<Code>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_context(other: TNode<Context>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_descriptor_array(other: TNode<DescriptorArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_feedback_cell(other: TNode<FeedbackCell>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_feedback_vector(other: TNode<FeedbackVector>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_base(other: TNode<FixedArrayBase>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_for_in_enumerator_holder(other: TNode<ForInEnumeratorHolder>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_number(other: TNode<HeapNumber>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_arguments_object(other: TNode<JSArgumentsObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_array(other: TNode<JSArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_array_buffer(other: TNode<JSArrayBuffer>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_array_iterator(other: TNode<JSArrayIterator>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_async_function_object(other: TNode<JSAsyncFunctionObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_async_generator_object(other: TNode<JSAsyncGeneratorObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_function(other: TNode<JSFunction>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_generator_object(other: TNode<JSGeneratorObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_map(other: TNode<JSMap>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_object(other: TNode<JSObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_promise(other: TNode<JSPromise>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_proxy(other: TNode<JSProxy>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_receiver(other: TNode<JSReceiver>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_regexp(other: TNode<JSRegExp>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_regexp_result(other: TNode<JSRegExpResult>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_typed_array(other: TNode<JSTypedArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_weak_collection(other: TNode<JSWeakCollection>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_map(other: TNode<Map>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_microtask(other: TNode<Microtask>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_name(other: TNode<Name>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_property_array(other: TNode<PropertyArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_property_cell(other: TNode<PropertyCell>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_name_dictionary_read_only(other: TNode<ReadOnly<NameDictionary>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_null_read_only(other: TNode<ReadOnly<Null>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_undefined_read_only(other: TNode<ReadOnly<Undefined>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_regexp_match_info(other: TNode<RegExpMatchInfo>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_scope_info(other: TNode<ScopeInfo>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_script_context_table(other: TNode<ScriptContextTable>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_shared_function_info(other: TNode<SharedFunctionInfo>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_string(other: TNode<String>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_swiss_name_dictionary(other: TNode<SwissNameDictionary>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_symbol(other: TNode<Symbol>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_trusted_fixed_array(other: TNode<TrustedFixedArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_feedback_vector_union(other: TNodeFeedbackVector) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_union_fixed_array(other: TNodeFixedArrayPropertyArray) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_any_not_smi(other: TNode<UnionBigInt_2>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_receiver_union_js_receiver_union_t_node(other: TNode<UnionMapTheHole>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_prototype(other: TNodeJSPrototype) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_the_hole_union(other: TNodeTheHole) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_weak_fixed_array(other: TNode<WeakFixedArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_the_hole_read_only(other: TNode<ReadOnly<TheHole>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_int8_t(other: TNode<Int8T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_uint16_t(other: TNode<Uint16T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_uint8_t(other: TNode<Uint8T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node(other: TNode<BoolT>) -> Self { Self { node: other.node, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_int32_t(other: TNode<Int32T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_int64_t(other: TNode<Int64T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_int_ptr_t(other: TNode<IntPtrT>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_uint32_t(other: TNode<Uint32T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_uint_ptr_t(other: TNode<UintPtrT>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_global_proxy(other: TNode<JSGlobalProxy>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_internalized_string_read_only(other: TNode<ReadOnly<InternalizedString>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_symbol_read_only(other: TNode<ReadOnly<Symbol>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_boolean(other: TNode<Boolean>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_object(other: TNode<HeapObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_internalized_string(other: TNode<InternalizedString>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_byte_array_read_only(other: TNode<ReadOnly<ByteArray>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_context_cell_read_only(other: TNode<ReadOnly<ContextCell>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_hash_table_hole(other: TNode<ReadOnly<HashTableHole>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_number_read_only(other: TNode<ReadOnly<HeapNumber>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_map_read_only(other: TNode<ReadOnly<Map>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_stale_register(other: TNode<ReadOnly<StaleRegister>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_tdz_hole(other: TNode<ReadOnly<TdzHole>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_smi(other: TNode<Smi>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_tagged_index(other: TNode<TaggedIndex>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_transition_array(other: TNode<TransitionArray>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_undefined(other: TNode<Undefined>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_null_union_null(other: TNodeNullJSReceiver) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_any_or_shared_function_info(other: TNode<UnionHeapNumberSharedFunctionInfo>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_smi_union_smi_union_t_node(other: TNode<UnionHeapNumberTheHole>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_any(other: TNode<UnionHeapNumberBigInt>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_numeric(other: TNode<UnionHeapNumberBigInt_4>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_number(other: TNodeNumber) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_trusted_pointer_handle_t(other: TNode<TrustedPointerHandleT>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_maybe_object(other: TNode<UnionHeapObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_object_weak(other: TNode<Weak<HeapObject>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_cleared_weak_value(other: TNode<ClearedWeakValue>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_object(other: TNode<Object>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_object_union_heap_object(other: TNode<UnionSmiHeapObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_object_reference(other: TNode<UnionHeapObjectWeakHeapObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { node: std::ptr::null_mut::<Node>(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn to_node_ptr(self) -> *mut Node { self.node }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.node.is_null() }

    #[inline]
    pub unsafe fn unchecked_cast(node: *mut Node) -> Self { Self::with_node(node) }

    #[inline]
    pub unsafe fn with_node(node: *mut Node) -> Self { Self { node, _of: std::marker::PhantomData } }
}

impl TNode<HeapObject> {
    #[inline]
    pub unsafe fn from_t_node_js_array_buffer_view(other: TNode<JSArrayBufferView>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<IntegralT> {
    #[inline]
    pub unsafe fn from_t_node_word32_t(other: TNode<Word32T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_word64_t(other: TNode<Word64T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_word_t(other: TNode<WordT>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<Object> {
    #[inline]
    pub unsafe fn from_t_node_hole(other: TNode<Hole>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_instruction_stream(other: TNode<InstructionStream>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_null(other: TNode<Null>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_oddball(other: TNode<Oddball>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<RawPtrT> {
    #[inline]
    pub unsafe fn from_t_node_external_reference(other: TNode<ExternalReference>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<WordT> {
    #[inline]
    pub unsafe fn from_t_node_raw_ptr_t(other: TNode<RawPtrT>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

pub trait New<U>: Sized {
    unsafe fn new(other: TNode<U>) -> Self;
}

pub trait New_2<U>: Sized {
    unsafe fn new(other: TNode<U>) -> Self;
}

impl<T: Copy> v8_local_handle::New<TNode<RegExpData>, RegExpData> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<RegExpData>) -> Self { TNode::<T>::from_t_node_regexp_data(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<GlobalDictionary>, GlobalDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<GlobalDictionary>) -> Self { TNode::<T>::from_t_node_global_dictionary(other) }
}

#[cfg(feature = "builtins")]
impl v8_local_handle::New<TNode<HashTableBase>, HashTableBase> for TNode<FixedArray> {
    #[inline(always)]
    unsafe fn new(other: TNode<HashTableBase>) -> Self { TNode::<FixedArray>::from_t_node_hash_table_base(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<NameDictionary>, NameDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<NameDictionary>) -> Self { TNode::<T>::from_t_node_name_dictionary(other) }
}

#[cfg(feature = "builtins")]
impl v8_local_handle::New<TNode<NameToIndexHashTable>, NameToIndexHashTable> for TNode<FixedArray> {
    #[inline(always)]
    unsafe fn new(other: TNode<NameToIndexHashTable>) -> Self {
        TNode::<FixedArray>::from_t_node_name_to_index_hash_table(other)
    }
}

impl<T: Copy> v8_local_handle::New<TNode<NumberDictionary>, NumberDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<NumberDictionary>) -> Self { TNode::<T>::from_t_node_number_dictionary(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<OrderedHashMap>, OrderedHashMap> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<OrderedHashMap>) -> Self { TNode::<T>::from_t_node_ordered_hash_map(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<OrderedHashSet>, OrderedHashSet> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<OrderedHashSet>) -> Self { TNode::<T>::from_t_node_ordered_hash_set(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<OrderedNameDictionary>, OrderedNameDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<OrderedNameDictionary>) -> Self {
        TNode::<T>::from_t_node_ordered_name_dictionary(other)
    }
}

impl<T: Copy> v8_local_handle::New<TNode<SimpleNameDictionary>, SimpleNameDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<SimpleNameDictionary>) -> Self { TNode::<T>::from_t_node_simple_name_dictionary(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<FixedArray>, FixedArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<FixedArray>) -> Self { TNode::<T>::from_t_node_fixed_array(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<ReadOnly<FixedArray>>, ReadOnly<FixedArray>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<FixedArray>>) -> Self { TNode::<T>::from_t_node_fixed_array_read_only(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<BigInt>, BigInt> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<BigInt>) -> Self { TNode::<T>::from_t_node_bigint(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<BytecodeArray>, BytecodeArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<BytecodeArray>) -> Self { TNode::<T>::from_t_node_bytecode_array(other) }
}

impl<T: Copy> New<ClosureFeedbackCellArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ClosureFeedbackCellArray>) -> Self {
        TNode::<T>::from_t_node_closure_feedback_cell_array(other)
    }
}

impl<T: Copy> v8_local_handle::New<TNode<Context>, Context> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Context>) -> Self { TNode::<T>::from_t_node_context(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<DescriptorArray>, DescriptorArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<DescriptorArray>) -> Self { TNode::<T>::from_t_node_descriptor_array(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<FeedbackCell>, FeedbackCell> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<FeedbackCell>) -> Self { TNode::<T>::from_t_node_feedback_cell(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<FeedbackVector>, FeedbackVector> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<FeedbackVector>) -> Self { TNode::<T>::from_t_node_feedback_vector(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<HeapNumber>, HeapNumber> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<HeapNumber>) -> Self { TNode::<T>::from_t_node_heap_number(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSArray>, JSArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSArray>) -> Self { TNode::<T>::from_t_node_js_array(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSFunction>, JSFunction> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSFunction>) -> Self { TNode::<T>::from_t_node_js_function(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSGeneratorObject>, JSGeneratorObject> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSGeneratorObject>) -> Self { TNode::<T>::from_t_node_js_generator_object(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSMap>, JSMap> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSMap>) -> Self { TNode::<T>::from_t_node_js_map(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSObject>, JSObject> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSObject>) -> Self { TNode::<T>::from_t_node_js_object(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSPromise>, JSPromise> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSPromise>) -> Self { TNode::<T>::from_t_node_js_promise(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSReceiver>, JSReceiver> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSReceiver>) -> Self { TNode::<T>::from_t_node_js_receiver(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSRegExp>, JSRegExp> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSRegExp>) -> Self { TNode::<T>::from_t_node_js_regexp(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSTypedArray>, JSTypedArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSTypedArray>) -> Self { TNode::<T>::from_t_node_js_typed_array(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<JSWeakCollection>, JSWeakCollection> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSWeakCollection>) -> Self { TNode::<T>::from_t_node_js_weak_collection(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<Map>, Map> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Map>) -> Self { TNode::<T>::from_t_node_map(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<Name>, Name> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Name>) -> Self { TNode::<T>::from_t_node_name(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<PropertyArray>, PropertyArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<PropertyArray>) -> Self { TNode::<T>::from_t_node_property_array(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<ReadOnly<Null>>, ReadOnly<Null>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<Null>>) -> Self { TNode::<T>::from_t_node_null_read_only(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<ReadOnly<Undefined>>, ReadOnly<Undefined>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<Undefined>>) -> Self { TNode::<T>::from_t_node_undefined_read_only(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<RegExpMatchInfo>, RegExpMatchInfo> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<RegExpMatchInfo>) -> Self { TNode::<T>::from_t_node_regexp_match_info(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<ScopeInfo>, ScopeInfo> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ScopeInfo>) -> Self { TNode::<T>::from_t_node_scope_info(other) }
}

impl<T: Copy> New<ScriptContextTable> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ScriptContextTable>) -> Self { TNode::<T>::from_t_node_script_context_table(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<SharedFunctionInfo>, SharedFunctionInfo> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<SharedFunctionInfo>) -> Self { TNode::<T>::from_t_node_shared_function_info(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<String>, String> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<String>) -> Self { TNode::<T>::from_t_node_string(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<TrustedFixedArray>, TrustedFixedArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<TrustedFixedArray>) -> Self { TNode::<T>::from_t_node_trusted_fixed_array(other) }
}

impl<T: Copy> v8_local_handle::New<TNodeFeedbackVector, Union<FeedbackVector, Undefined>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNodeFeedbackVector) -> Self { TNode::<T>::from_t_node_feedback_vector_union(other) }
}

#[cfg(feature = "builtins")]
impl v8_local_handle::New<TNode<UnionNameDictionary>, UnionNameDictionary> for TNode<HeapObject> {
    #[inline(always)]
    unsafe fn new(other: TNode<UnionNameDictionary>) -> Self {
        TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object(other)
    }
}

impl<T: Copy> v8_local_handle::New<TNode<UnionBigInt_2>, UnionBigInt_2> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<UnionBigInt_2>) -> Self { TNode::<T>::from_t_node_js_any_not_smi(other) }
}

impl<T: Copy> v8_local_handle::New<TNodeJSPrototype, Union<JSReceiver, Null>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNodeJSPrototype) -> Self { TNode::<T>::from_t_node_js_prototype(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<WeakFixedArray>, WeakFixedArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<WeakFixedArray>) -> Self { TNode::<T>::from_t_node_weak_fixed_array(other) }
}

impl<T: Copy> New_2<BoolT> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<BoolT>) -> Self { TNode::<T>::from_t_node(other) }
}

impl<T: Copy> New_2<Int32T> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Int32T>) -> Self { TNode::<T>::from_t_node_int32_t(other) }
}

impl<T: Copy> New_2<Uint32T> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Uint32T>) -> Self { TNode::<T>::from_t_node_uint32_t(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<ReadOnly<InternalizedString>>, ReadOnly<InternalizedString>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<InternalizedString>>) -> Self {
        TNode::<T>::from_t_node_internalized_string_read_only(other)
    }
}

#[cfg(feature = "builtins")]
impl v8_local_handle::New<TNode<ArrayBoilerplateDescription>, ArrayBoilerplateDescription> for TNode<Object> {
    #[inline(always)]
    unsafe fn new(other: TNode<ArrayBoilerplateDescription>) -> Self {
        TNode::<Object>::from_t_node_array_boilerplate_description(other)
    }
}

impl<T: Copy> v8_local_handle::New<TNode<Boolean>, Boolean> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Boolean>) -> Self { TNode::<T>::from_t_node_boolean(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<HeapObject>, HeapObject> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<HeapObject>) -> Self { TNode::<T>::from_t_node_heap_object(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<InternalizedString>, InternalizedString> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<InternalizedString>) -> Self { TNode::<T>::from_t_node_internalized_string(other) }
}

#[cfg(feature = "builtins")]
impl v8_local_handle::New<TNode<JSListFormat>, JSListFormat> for TNode<Object> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSListFormat>) -> Self { TNode::<Object>::from_t_node_js_list_format(other) }
}

#[cfg(feature = "builtins")]
impl v8_local_handle::New<TNode<JSModuleNamespace>, JSModuleNamespace> for TNode<Object> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSModuleNamespace>) -> Self { TNode::<Object>::from_t_node_js_module_namespace(other) }
}

#[cfg(feature = "builtins")]
impl v8_local_handle::New<TNode<ObjectBoilerplateDescription>, ObjectBoilerplateDescription> for TNode<Object> {
    #[inline(always)]
    unsafe fn new(other: TNode<ObjectBoilerplateDescription>) -> Self {
        TNode::<Object>::from_t_node_object_boilerplate_description(other)
    }
}

impl<T: Copy> v8_local_handle::New<TNode<ReadOnly<ContextCell>>, ReadOnly<ContextCell>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<ContextCell>>) -> Self { TNode::<T>::from_t_node_context_cell_read_only(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<ReadOnly<Map>>, ReadOnly<Map>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<Map>>) -> Self { TNode::<T>::from_t_node_map_read_only(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<Smi>, Smi> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Smi>) -> Self { TNode::<T>::from_t_node_smi(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<TaggedIndex>, TaggedIndex> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<TaggedIndex>) -> Self { TNode::<T>::from_t_node_tagged_index(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<TransitionArray>, TransitionArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<TransitionArray>) -> Self { TNode::<T>::from_t_node_transition_array(other) }
}

impl<T: Copy> v8_local_handle::New<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<UnionHeapNumberBigInt>) -> Self { TNode::<T>::from_t_node_js_any(other) }
}

impl<T: Copy> v8_local_handle::New<TNodeNumber, Union<Smi, HeapNumber>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNodeNumber) -> Self { TNode::<T>::from_t_node_number(other) }
}

impl<T: Copy> scope::New for TNode<T> {
    #[inline(always)]
    unsafe fn new() -> Self { TNode::<T>::new() }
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
        Self { base: TNode::<T>::with_node(node), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node(other: TNode<T>) -> Self { Self { base: other, _of: std::marker::PhantomData } }
}

impl SloppyTNode<Word32T> {
    #[inline]
    pub unsafe fn from_t_node_2<U: Copy>(other: TNode<U>) -> Self
    where
        TNode<Word32T>: New_2<U>,
    {
        Self { base: <TNode<Word32T> as New_2<U>>::new(other), _of: std::marker::PhantomData }
    }
}
