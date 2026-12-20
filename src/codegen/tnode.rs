// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::include::v8_maybe;
use crate::src::api::api;
use crate::src::codegen::code_stub_assembler::HasValue;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::compiler::node::Node;
use crate::src::ic::handler_configuration::StoreHandler;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::arguments::JSArgumentsObject;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext, ScriptContextTable};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{GlobalDictionary, NameDictionary, NumberDictionary, SimpleNameDictionary};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TrustedFixedArray, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_number::HeapNumber;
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
use crate::src::objects::js_objects::{JSGlobalProxy, JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpResult, RegExpData};
use crate::src::objects::map::Map;
use crate::src::objects::microtask::Microtask;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, Oddball, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::struct_::{ForInEnumeratorHolder, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{ClearedWeakValue, ReadOnly, Weak};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{
    HeapObjectReference, JSAny, JSAnyNotSmi, JSAnyOrSharedFunctionInfo, JSPrototype, MaybeObject, Number, Numeric,
    Union, Union3, Union4, UnionStringTheHole,
};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_TYPE_OF_VALUE, MACHINE_TYPE_OF_VALUE_2, MACHINE_TYPE_OF_VALUE_3,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::ic::handler_configuration::LoadHandler;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::bytecode_array::BytecodeWrapper;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::debug_objects::{BreakPoint, CoverageInfo, StackTraceInfo};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::descriptor_array::EnumCache;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::feedback_vector::FeedbackMetadata;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::WeakArrayList;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::foreign::Foreign;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::hash_table::{HashTableBase, NameToIndexHashTable, ObjectHashTable};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_list_format::JSListFormat;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_regexp::RegExpDataWrapper;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::managed::CppGCManagedBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::module::{JSModuleNamespace, Module};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::promise::{PromiseCapability, PromiseReaction};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::script::Script;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::shared_function_info::PreparseData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::turbofan_types::TurbofanType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{
    JSCallable, JSObjectOrUndefined, UnionBooleanAccessorInfo, UnionHeapNumberFixedArray,
    UnionHeapNumberFunctionTemplateInfo, UnionHeapObject, UnionJSObject, UnionJSProxyUndefined, UnionJSReceiverSmi,
    UnionJSReceiverSourceTextModule, UnionJSReceiverString, UnionSmi,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmModuleObject, WasmStackObject, WasmStruct,
};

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
    pub const MACHINE_REPRESENTATION: MachineRepresentation =
        if SYSTEM_POINTER_SIZE == 4 { MachineRepresentation::Word32 } else { MachineRepresentation::Word64 };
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
    pub _of: PhantomData<To>,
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
    pub _of: PhantomData<(T1, T2)>,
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
pub struct MachineTypeOf<Type> {
    pub _empty: u8,
    pub _of: PhantomData<Type>,
}

impl MachineTypeOf<Float32T> {
    pub const VALUE: MachineType = Float32T::MACHINE_TYPE;
}

impl MachineTypeOf<Float64T> {
    pub const VALUE: MachineType = Float64T::MACHINE_TYPE;
}

impl MachineTypeOf<RawPtrT> {
    pub const VALUE: MachineType = RawPtrT::MACHINE_TYPE;
}

#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<BoolT> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<CppHeapPointerHandleT> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<CppHeapPointerT> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<ExternalPointerHandleT> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<ExternalPointerT> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Float16RawBitsT> as HasValue: value() -> MachineType = const Self::VALUE);
rt::forward!(MachineTypeOf<Float32T> as HasValue: value() -> MachineType = const Self::VALUE);
rt::forward!(MachineTypeOf<Float64T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Int16T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Int32T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Int64T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Int8T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<IntPtrT> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<JSDispatchHandleT> as HasValue: value() -> MachineType = const Self::VALUE);
rt::forward!(MachineTypeOf<RawPtrT> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<SandboxedPtrT> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Simd128T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<TrustedPointerHandleT> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Uint16T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Uint32T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Uint64T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<Uint8T> as HasValue: value() -> MachineType = const Self::VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf<UintPtrT> as HasValue: value() -> MachineType = const Self::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOfObject {
    pub _empty: u8,
}

impl MachineTypeOfObject {
    pub const VALUE: MachineType =
        MachineType { representation: MachineRepresentation::Tagged, semantic: MachineSemantic::Any };
}

rt::forward!(MachineTypeOfObject as HasValue: value() -> MachineType = const Self::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOfHeapObject {
    pub _empty: u8,
}

impl MachineTypeOfHeapObject {
    pub const VALUE: MachineType =
        MachineType { representation: MachineRepresentation::TaggedPointer, semantic: MachineSemantic::Any };
}

rt::forward!(MachineTypeOfHeapObject as HasValue: value() -> MachineType = const Self::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOfSmi {
    pub _empty: u8,
}

impl MachineTypeOfSmi {
    pub const VALUE: MachineType =
        MachineType { representation: MachineRepresentation::TaggedSigned, semantic: MachineSemantic::Int32 };
}

rt::forward!(MachineTypeOfSmi as HasValue: value() -> MachineType = const Self::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineTypeOf_2<Type> {
    pub _empty: u8,
    pub _of: PhantomData<Type>,
}

#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<ArrayList> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<AsyncGeneratorRequest> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<Boolean> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<ByteArray> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<BytecodeWrapper> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<Cell> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<ClosureFeedbackCellArray> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<Context> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<CppGCManagedBase> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<DescriptorArray> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<EnumCache> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<FeedbackCell> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<FixedArray> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<FixedArrayBase> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<Foreign> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<InterceptorInfo> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<InternalizedString> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<JSArray> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<JSArrayBuffer> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<JSFinalizationRegistry> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<JSFunction> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<JSGeneratorObject> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<JSGlobalProxy> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<JSObject> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<JSPromise> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<JSReceiver> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<Map> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<Module> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<Name> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<NameToIndexHashTable> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<NativeContext> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<ObjectBoilerplateDescription> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<ObjectHashTable> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<OrderedHashMap> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<OrderedHashSet> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<PreparseData> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<PromiseCapability> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<RegExpDataWrapper> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<RegExpMatchInfo> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<ScopeInfo> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<Script> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<SharedFunctionInfo> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<StackTraceInfo> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<String> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<TurbofanType> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<WasmCustomMap> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<WasmFuncRef> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<WasmModuleObject> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<WasmStackObject> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOf_2<WeakArrayList> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE);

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
pub struct MachineTypeOfUnion<Type> {
    pub _empty: u8,
    pub _of: PhantomData<Type>,
}

pub type MachineTypeOfUnionBigInt = MachineTypeOfUnion<Union4<BigInt, HeapNumber, Smi, Undefined>>;

pub type MachineTypeOfUnionCell = MachineTypeOfUnion<Union3<Cell, Smi, Weak<HeapObject>>>;

pub type MachineTypeOfUnionFixedArrayBase =
    MachineTypeOfUnion<Union4<FixedArrayBase, PropertyArray, Smi, SwissNameDictionary>>;

pub type MachineTypeOfUnionHeapObject = MachineTypeOfUnion<Union3<HeapObject, Smi, Weak<HeapObject>>>;

#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<AccessCheckInfo, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionBooleanAccessorInfo> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<ArrayList, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<AsyncGeneratorRequest, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionHeapNumberFixedArray> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionHeapNumberFunctionTemplateInfo> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionJSReceiverSmi> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionJSReceiverSourceTextModule> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionJSReceiverString> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnionBigInt as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<BreakPoint, FixedArray, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<ByteArray, FixedArray>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<ByteArray, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnionCell as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Cell, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Cell, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<ClosureFeedbackCellArray, FeedbackVector, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Code, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<CoverageInfo, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<CppGCManagedBase, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<DescriptorArray, WasmStruct>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<FeedbackMetadata, ScopeInfo, TheHole>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<FixedArray, SharedFunctionInfo, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<FixedArray, Smi, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<FixedArray, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<FixedArray, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnionFixedArrayBase as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<FixedDoubleArray, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<Foreign, Smi, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<FunctionTemplateInfo, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<FunctionTemplateRareData, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<HeapNumber, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnionHeapObject as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<InterceptorInfo, Smi, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<InterceptorInfo, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<JSArrayBuffer, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionJSObject> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionJSProxyUndefined> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<JSCallable> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<JSFinalizationRegistry, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<JSFunction, JSGeneratorObject, SharedFunctionInfo>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<JSFunction, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<JSFunction, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<JSModuleNamespace, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<JSObject, TheHole>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<JSObjectOrUndefined> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<JSPromise, PromiseCapability, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<JSPromise, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<JSProxy, Null>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<JSPrototype> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<JSReceiver, Symbol, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<JSReceiver, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<LoadHandler, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionSmi> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Map, WeakArrayList>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Name, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Null, WasmCustomMapWrapper>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Null, Weak<HeapObject>>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<ObjectTemplateInfo, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<PromiseReaction, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<PrototypeSharedClosureInfo, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union3<ScopeInfo, Smi, String>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<ScopeInfo, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Script, SharedFunctionInfo>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Script, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<SharedFunctionInfo, Smi>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<SharedFunctionInfo, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<JSAny> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Number> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<MaybeObject> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<UnionHeapObject> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Smi, TheHole>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Smi, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Smi, WeakArrayList>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_3);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<SourceTextModule, TheHole>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<StackTraceInfo, TheHole>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<String, Undefined>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Undefined, WeakArrayList>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<Undefined, WeakCell>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);
#[cfg(feature = "builtins")]
rt::forward!(MachineTypeOfUnion<Union<WeakArrayList, WeakFixedArray>> as HasValue: value() -> MachineType = const MACHINE_TYPE_OF_VALUE_2);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_2<Type> {
    pub _empty: u8,
    pub _of: PhantomData<Type>,
}

/// If T defines MACHINE_TYPE, then we take the machine representation from
/// there.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf_3<Type> {
    pub _empty: u8,
    pub _of: PhantomData<Type>,
}

pub const MACHINE_REPRESENTATION_OF_VALUE: MachineRepresentation = MachineRepresentation::Word64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationOf<Type> {
    pub _empty: u8,
    pub _of: PhantomData<Type>,
}

pub type MachineRepresentationOfBigInt = MachineRepresentationOf<Union4<BigInt, HeapNumber, Smi, Undefined>>;

pub type MachineRepresentationOfCell = MachineRepresentationOf<Union3<Cell, Smi, Weak<HeapObject>>>;

pub type MachineRepresentationOfFixedArrayBase =
    MachineRepresentationOf<Union4<FixedArrayBase, PropertyArray, Smi, SwissNameDictionary>>;

pub type MachineRepresentationOfHeapObject = MachineRepresentationOf<Union3<HeapObject, Smi, Weak<HeapObject>>>;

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
    pub _of: PhantomData<T>,
}

pub type TNodeBigInt = TNode<Union4<BigInt, HeapNumber, Smi, Undefined>>;

pub type TNodeCell = TNode<Union3<Cell, Smi, Weak<HeapObject>>>;

pub type TNodeFixedArray = TNode<Union4<FixedArray, NameDictionary, PropertyArray, SwissNameDictionary>>;

pub type TNodeFixedArrayBase = TNode<Union4<FixedArrayBase, PropertyArray, Smi, SwissNameDictionary>>;

pub type TNodeHeapObject = TNode<Union3<HeapObject, Smi, Weak<HeapObject>>>;

pub type TNodeJSReceiverTheHole = TNode<Union4<JSReceiver, Map, TheHole, Tuple2>>;

pub type TNodeJSReceiverTuple2 = TNode<Union4<JSReceiver, Map, Tuple2, TheHole>>;

impl<T: Copy> TNode<T> {
    #[inline]
    pub unsafe fn from_t_node_read_only(other: TNode<ReadOnly<T>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_false(other: TNode<False>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_false_read_only(other: TNode<ReadOnly<False>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_true_read_only(other: TNode<ReadOnly<True>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_true(other: TNode<True>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_native_context(other: TNode<NativeContext>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_store_handler(other: TNode<StoreHandler>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_regexp_data(other: TNode<RegExpData>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ephemeron_hash_table(other: TNode<EphemeronHashTable>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_global_dictionary(other: TNode<GlobalDictionary>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_name_dictionary(other: TNode<NameDictionary>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_number_dictionary(other: TNode<NumberDictionary>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ordered_hash_map(other: TNode<OrderedHashMap>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ordered_hash_set(other: TNode<OrderedHashSet>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ordered_name_dictionary(other: TNode<OrderedNameDictionary>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_simple_name_dictionary(other: TNode<SimpleNameDictionary>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array(other: TNode<FixedArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_double_array(other: TNode<FixedDoubleArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_read_only(other: TNode<ReadOnly<FixedArray>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_allocation_site(other: TNode<AllocationSite>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_array_list(other: TNode<ArrayList>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_async_generator_request(other: TNode<AsyncGeneratorRequest>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_bigint(other: TNode<BigInt>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_byte_array(other: TNode<ByteArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_bytecode_array(other: TNode<BytecodeArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_closure_feedback_cell_array(other: TNode<ClosureFeedbackCellArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_code(other: TNode<Code>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_context(other: TNode<Context>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_descriptor_array(other: TNode<DescriptorArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_feedback_cell(other: TNode<FeedbackCell>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_feedback_vector(other: TNode<FeedbackVector>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_base(other: TNode<FixedArrayBase>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_for_in_enumerator_holder(other: TNode<ForInEnumeratorHolder>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_number(other: TNode<HeapNumber>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_arguments_object(other: TNode<JSArgumentsObject>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_array(other: TNode<JSArray>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_js_array_buffer(other: TNode<JSArrayBuffer>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_array_iterator(other: TNode<JSArrayIterator>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_async_function_object(other: TNode<JSAsyncFunctionObject>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_async_generator_object(other: TNode<JSAsyncGeneratorObject>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_function(other: TNode<JSFunction>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_generator_object(other: TNode<JSGeneratorObject>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_map(other: TNode<JSMap>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_js_object(other: TNode<JSObject>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_js_promise(other: TNode<JSPromise>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_proxy(other: TNode<JSProxy>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_js_receiver(other: TNode<JSReceiver>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_regexp(other: TNode<JSRegExp>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_js_regexp_result(other: TNode<JSRegExpResult>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_typed_array(other: TNode<JSTypedArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_weak_collection(other: TNode<JSWeakCollection>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_map(other: TNode<Map>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_microtask(other: TNode<Microtask>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_name(other: TNode<Name>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_property_array(other: TNode<PropertyArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_property_cell(other: TNode<PropertyCell>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_name_dictionary_read_only(other: TNode<ReadOnly<NameDictionary>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_null_read_only(other: TNode<ReadOnly<Null>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_undefined_read_only(other: TNode<ReadOnly<Undefined>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_regexp_match_info(other: TNode<RegExpMatchInfo>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_scope_info(other: TNode<ScopeInfo>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_script_context_table(other: TNode<ScriptContextTable>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_shared_function_info(other: TNode<SharedFunctionInfo>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_string(other: TNode<String>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_swiss_name_dictionary(other: TNode<SwissNameDictionary>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_symbol(other: TNode<Symbol>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_trusted_fixed_array(other: TNode<TrustedFixedArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_feedback_vector_union(other: TNode<Union<FeedbackVector, Undefined>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_union_fixed_array(other: TNode<Union<FixedArray, PropertyArray>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_any_not_smi(other: TNode<JSAnyNotSmi>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_receiver_union_t_node(other: TNodeJSReceiverTuple2) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_prototype(other: TNode<JSPrototype>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_the_hole_union(other: TNode<Union<TheHole, JSMessageObject>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_weak_fixed_array(other: TNode<WeakFixedArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_the_hole_read_only(other: TNode<ReadOnly<TheHole>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_int8_t(other: TNode<Int8T>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_uint16_t(other: TNode<Uint16T>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_uint8_t(other: TNode<Uint8T>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node(other: TNode<BoolT>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_int32_t(other: TNode<Int32T>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_int64_t(other: TNode<Int64T>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_int_ptr_t(other: TNode<IntPtrT>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_uint32_t(other: TNode<Uint32T>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_uint_ptr_t(other: TNode<UintPtrT>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_js_global_proxy(other: TNode<JSGlobalProxy>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_internalized_string_read_only(other: TNode<ReadOnly<InternalizedString>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_symbol_read_only(other: TNode<ReadOnly<Symbol>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_boolean(other: TNode<Boolean>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_heap_object(other: TNode<HeapObject>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_internalized_string(other: TNode<InternalizedString>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_byte_array_read_only(other: TNode<ReadOnly<ByteArray>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_context_cell_read_only(other: TNode<ReadOnly<ContextCell>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_hash_table_hole(other: TNode<ReadOnly<HashTableHole>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_number_read_only(other: TNode<ReadOnly<HeapNumber>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_map_read_only(other: TNode<ReadOnly<Map>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_stale_register(other: TNode<ReadOnly<StaleRegister>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_tdz_hole(other: TNode<ReadOnly<TdzHole>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_smi(other: TNode<Smi>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_tagged_index(other: TNode<TaggedIndex>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_transition_array(other: TNode<TransitionArray>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_undefined(other: TNode<Undefined>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_null_union_null(other: TNode<Union<Null, JSReceiver>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_any_or_shared_function_info(other: TNode<JSAnyOrSharedFunctionInfo>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_smi_union_smi_t_node(other: TNode<UnionStringTheHole>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_any(other: TNode<JSAny>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_numeric(other: TNode<Numeric>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_number(other: TNode<Number>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_trusted_pointer_handle_t(other: TNode<TrustedPointerHandleT>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_maybe_object(other: TNode<MaybeObject>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_object_weak(other: TNode<Weak<HeapObject>>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_cleared_weak_value(other: TNode<ClearedWeakValue>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_object(other: TNode<Object>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_heap_object_union_heap_object(other: TNodeHeapObject) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_object_reference(other: TNode<HeapObjectReference>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { node: ptr::null_mut(), _of: PhantomData } }

    #[inline]
    pub unsafe fn to_node_ptr(self) -> *mut Node { self.node }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.node.is_null() }

    #[inline]
    pub unsafe fn unchecked_cast(node: *mut Node) -> Self { Self::with_node(node) }

    #[inline]
    pub unsafe fn with_node(node: *mut Node) -> Self { Self { node, _of: PhantomData } }
}

impl TNode<HeapObject> {
    #[inline]
    pub unsafe fn from_t_node_js_array_buffer_view(other: TNode<JSArrayBufferView>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }
}

impl TNode<IntegralT> {
    #[inline]
    pub unsafe fn from_t_node_word32_t(other: TNode<Word32T>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_word64_t(other: TNode<Word64T>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_word_t(other: TNode<WordT>) -> Self { Self { node: other.node, _of: PhantomData } }
}

impl TNode<Object> {
    #[inline]
    pub unsafe fn from_t_node_hole(other: TNode<Hole>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_instruction_stream(other: TNode<InstructionStream>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_null(other: TNode<Null>) -> Self { Self { node: other.node, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node_oddball(other: TNode<Oddball>) -> Self { Self { node: other.node, _of: PhantomData } }
}

impl TNode<RawPtrT> {
    #[inline]
    pub unsafe fn from_t_node_external_reference(other: TNode<ExternalReference>) -> Self {
        Self { node: other.node, _of: PhantomData }
    }
}

impl TNode<WordT> {
    #[inline]
    pub unsafe fn from_t_node_raw_ptr_t(other: TNode<RawPtrT>) -> Self { Self { node: other.node, _of: PhantomData } }
}

impl<T: Copy> api::New<TNode<RegExpData>, RegExpData> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<RegExpData>) -> Self { TNode::<T>::from_t_node_regexp_data(other) }
}

impl<T: Copy> api::New<TNode<GlobalDictionary>, GlobalDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<GlobalDictionary>) -> Self { TNode::<T>::from_t_node_global_dictionary(other) }
}

#[cfg(feature = "builtins")]
rt::forward!(TNode<FixedArray> as api::New<TNode<HashTableBase>, HashTableBase>: new(other: TNode<HashTableBase>) -> Self = Self::from_t_node_hash_table_base);

impl<T: Copy> api::New<TNode<NameDictionary>, NameDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<NameDictionary>) -> Self { TNode::<T>::from_t_node_name_dictionary(other) }
}

#[cfg(feature = "builtins")]
rt::forward!(TNode<FixedArray> as api::New<TNode<NameToIndexHashTable>, NameToIndexHashTable>: new(other: TNode<NameToIndexHashTable>) -> Self = Self::from_t_node_name_to_index_hash_table);

impl<T: Copy> api::New<TNode<NumberDictionary>, NumberDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<NumberDictionary>) -> Self { TNode::<T>::from_t_node_number_dictionary(other) }
}

impl<T: Copy> api::New<TNode<OrderedHashMap>, OrderedHashMap> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<OrderedHashMap>) -> Self { TNode::<T>::from_t_node_ordered_hash_map(other) }
}

impl<T: Copy> api::New<TNode<OrderedHashSet>, OrderedHashSet> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<OrderedHashSet>) -> Self { TNode::<T>::from_t_node_ordered_hash_set(other) }
}

impl<T: Copy> api::New<TNode<OrderedNameDictionary>, OrderedNameDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<OrderedNameDictionary>) -> Self {
        TNode::<T>::from_t_node_ordered_name_dictionary(other)
    }
}

impl<T: Copy> api::New<TNode<SimpleNameDictionary>, SimpleNameDictionary> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<SimpleNameDictionary>) -> Self { TNode::<T>::from_t_node_simple_name_dictionary(other) }
}

impl<T: Copy> api::New<TNode<FixedArray>, FixedArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<FixedArray>) -> Self { TNode::<T>::from_t_node_fixed_array(other) }
}

impl<T: Copy> api::New<TNode<ReadOnly<FixedArray>>, ReadOnly<FixedArray>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<FixedArray>>) -> Self { TNode::<T>::from_t_node_fixed_array_read_only(other) }
}

impl<T: Copy> api::New<TNode<BigInt>, BigInt> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<BigInt>) -> Self { TNode::<T>::from_t_node_bigint(other) }
}

impl<T: Copy> api::New<TNode<BytecodeArray>, BytecodeArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<BytecodeArray>) -> Self { TNode::<T>::from_t_node_bytecode_array(other) }
}

impl<T: Copy> api::New<TNode<ClosureFeedbackCellArray>, ClosureFeedbackCellArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ClosureFeedbackCellArray>) -> Self {
        TNode::<T>::from_t_node_closure_feedback_cell_array(other)
    }
}

impl<T: Copy> api::New<TNode<Context>, Context> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Context>) -> Self { TNode::<T>::from_t_node_context(other) }
}

impl<T: Copy> api::New<TNode<DescriptorArray>, DescriptorArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<DescriptorArray>) -> Self { TNode::<T>::from_t_node_descriptor_array(other) }
}

impl<T: Copy> api::New<TNode<FeedbackCell>, FeedbackCell> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<FeedbackCell>) -> Self { TNode::<T>::from_t_node_feedback_cell(other) }
}

impl<T: Copy> api::New<TNode<FeedbackVector>, FeedbackVector> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<FeedbackVector>) -> Self { TNode::<T>::from_t_node_feedback_vector(other) }
}

impl<T: Copy> api::New<TNode<HeapNumber>, HeapNumber> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<HeapNumber>) -> Self { TNode::<T>::from_t_node_heap_number(other) }
}

impl<T: Copy> api::New<TNode<JSArray>, JSArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSArray>) -> Self { TNode::<T>::from_t_node_js_array(other) }
}

impl<T: Copy> api::New<TNode<JSFunction>, JSFunction> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSFunction>) -> Self { TNode::<T>::from_t_node_js_function(other) }
}

impl<T: Copy> api::New<TNode<JSGeneratorObject>, JSGeneratorObject> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSGeneratorObject>) -> Self { TNode::<T>::from_t_node_js_generator_object(other) }
}

impl<T: Copy> api::New<TNode<JSMap>, JSMap> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSMap>) -> Self { TNode::<T>::from_t_node_js_map(other) }
}

impl<T: Copy> api::New<TNode<JSObject>, JSObject> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSObject>) -> Self { TNode::<T>::from_t_node_js_object(other) }
}

impl<T: Copy> api::New<TNode<JSPromise>, JSPromise> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSPromise>) -> Self { TNode::<T>::from_t_node_js_promise(other) }
}

impl<T: Copy> api::New<TNode<JSReceiver>, JSReceiver> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSReceiver>) -> Self { TNode::<T>::from_t_node_js_receiver(other) }
}

impl<T: Copy> api::New<TNode<JSRegExp>, JSRegExp> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSRegExp>) -> Self { TNode::<T>::from_t_node_js_regexp(other) }
}

impl<T: Copy> api::New<TNode<JSTypedArray>, JSTypedArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSTypedArray>) -> Self { TNode::<T>::from_t_node_js_typed_array(other) }
}

impl<T: Copy> api::New<TNode<JSWeakCollection>, JSWeakCollection> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSWeakCollection>) -> Self { TNode::<T>::from_t_node_js_weak_collection(other) }
}

impl<T: Copy> api::New<TNode<Map>, Map> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Map>) -> Self { TNode::<T>::from_t_node_map(other) }
}

impl<T: Copy> api::New<TNode<Name>, Name> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Name>) -> Self { TNode::<T>::from_t_node_name(other) }
}

impl<T: Copy> api::New<TNode<PropertyArray>, PropertyArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<PropertyArray>) -> Self { TNode::<T>::from_t_node_property_array(other) }
}

impl<T: Copy> api::New<TNode<ReadOnly<Null>>, ReadOnly<Null>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<Null>>) -> Self { TNode::<T>::from_t_node_null_read_only(other) }
}

impl<T: Copy> api::New<TNode<ReadOnly<Undefined>>, ReadOnly<Undefined>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<Undefined>>) -> Self { TNode::<T>::from_t_node_undefined_read_only(other) }
}

impl<T: Copy> api::New<TNode<RegExpMatchInfo>, RegExpMatchInfo> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<RegExpMatchInfo>) -> Self { TNode::<T>::from_t_node_regexp_match_info(other) }
}

impl<T: Copy> api::New<TNode<ScopeInfo>, ScopeInfo> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ScopeInfo>) -> Self { TNode::<T>::from_t_node_scope_info(other) }
}

impl<T: Copy> api::New<TNode<ScriptContextTable>, ScriptContextTable> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ScriptContextTable>) -> Self { TNode::<T>::from_t_node_script_context_table(other) }
}

impl<T: Copy> api::New<TNode<SharedFunctionInfo>, SharedFunctionInfo> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<SharedFunctionInfo>) -> Self { TNode::<T>::from_t_node_shared_function_info(other) }
}

impl<T: Copy> api::New<TNode<String>, String> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<String>) -> Self { TNode::<T>::from_t_node_string(other) }
}

impl<T: Copy> api::New<TNode<TrustedFixedArray>, TrustedFixedArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<TrustedFixedArray>) -> Self { TNode::<T>::from_t_node_trusted_fixed_array(other) }
}

impl<T: Copy> api::New<TNode<Union<FeedbackVector, Undefined>>, Union<FeedbackVector, Undefined>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Union<FeedbackVector, Undefined>>) -> Self {
        TNode::<T>::from_t_node_feedback_vector_union(other)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(TNode<HeapObject> as api::New<TNodeFixedArray, Union4<FixedArray, NameDictionary, PropertyArray, SwissNameDictionary>>: new(other: TNodeFixedArray) -> Self = Self::from_t_node_fixed_array_union_heap_object);

impl<T: Copy> api::New<TNode<JSAnyNotSmi>, JSAnyNotSmi> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSAnyNotSmi>) -> Self { TNode::<T>::from_t_node_js_any_not_smi(other) }
}

impl<T: Copy> api::New<TNode<JSPrototype>, JSPrototype> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSPrototype>) -> Self { TNode::<T>::from_t_node_js_prototype(other) }
}

impl<T: Copy> api::New<TNode<WeakFixedArray>, WeakFixedArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<WeakFixedArray>) -> Self { TNode::<T>::from_t_node_weak_fixed_array(other) }
}

impl<T: Copy> New<BoolT> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<BoolT>) -> Self { TNode::<T>::from_t_node(other) }
}

impl<T: Copy> New<Int32T> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Int32T>) -> Self { TNode::<T>::from_t_node_int32_t(other) }
}

impl<T: Copy> New<Uint32T> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Uint32T>) -> Self { TNode::<T>::from_t_node_uint32_t(other) }
}

impl<T: Copy> api::New<TNode<ReadOnly<InternalizedString>>, ReadOnly<InternalizedString>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<InternalizedString>>) -> Self {
        TNode::<T>::from_t_node_internalized_string_read_only(other)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(TNode<Object> as api::New<TNode<ArrayBoilerplateDescription>, ArrayBoilerplateDescription>: new(other: TNode<ArrayBoilerplateDescription>) -> Self = Self::from_t_node_array_boilerplate_description);

impl<T: Copy> api::New<TNode<Boolean>, Boolean> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Boolean>) -> Self { TNode::<T>::from_t_node_boolean(other) }
}

impl<T: Copy> api::New<TNode<HeapObject>, HeapObject> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<HeapObject>) -> Self { TNode::<T>::from_t_node_heap_object(other) }
}

impl<T: Copy> api::New<TNode<InternalizedString>, InternalizedString> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<InternalizedString>) -> Self { TNode::<T>::from_t_node_internalized_string(other) }
}

#[cfg(feature = "builtins")]
rt::forward!(TNode<Object> as api::New<TNode<JSListFormat>, JSListFormat>: new(other: TNode<JSListFormat>) -> Self = Self::from_t_node_js_list_format);
#[cfg(feature = "builtins")]
rt::forward!(TNode<Object> as api::New<TNode<JSModuleNamespace>, JSModuleNamespace>: new(other: TNode<JSModuleNamespace>) -> Self = Self::from_t_node_js_module_namespace);
#[cfg(feature = "builtins")]
rt::forward!(TNode<Object> as api::New<TNode<ObjectBoilerplateDescription>, ObjectBoilerplateDescription>: new(other: TNode<ObjectBoilerplateDescription>) -> Self = Self::from_t_node_object_boilerplate_description);

impl<T: Copy> api::New<TNode<ReadOnly<ContextCell>>, ReadOnly<ContextCell>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<ContextCell>>) -> Self { TNode::<T>::from_t_node_context_cell_read_only(other) }
}

impl<T: Copy> api::New<TNode<ReadOnly<Map>>, ReadOnly<Map>> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<ReadOnly<Map>>) -> Self { TNode::<T>::from_t_node_map_read_only(other) }
}

impl<T: Copy> api::New<TNode<Smi>, Smi> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Smi>) -> Self { TNode::<T>::from_t_node_smi(other) }
}

impl<T: Copy> api::New<TNode<TaggedIndex>, TaggedIndex> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<TaggedIndex>) -> Self { TNode::<T>::from_t_node_tagged_index(other) }
}

impl<T: Copy> api::New<TNode<TransitionArray>, TransitionArray> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<TransitionArray>) -> Self { TNode::<T>::from_t_node_transition_array(other) }
}

impl<T: Copy> api::New<TNode<JSAny>, JSAny> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<JSAny>) -> Self { TNode::<T>::from_t_node_js_any(other) }
}

impl<T: Copy> api::New<TNode<Number>, Number> for TNode<T> {
    #[inline(always)]
    unsafe fn new(other: TNode<Number>) -> Self { TNode::<T>::from_t_node_number(other) }
}

impl<T: Copy> v8_maybe::New for TNode<T> {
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
    pub _of: PhantomData<T>,
}

impl<T: Copy> SloppyTNode<T> {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: TNode::with_node(node), _of: PhantomData } }

    #[inline]
    pub unsafe fn from_t_node(other: TNode<T>) -> Self { Self { base: other, _of: PhantomData } }
}

impl SloppyTNode<Word32T> {
    #[inline]
    pub unsafe fn from_t_node_2<U: Copy>(other: TNode<U>) -> Self
    where
        TNode<Word32T>: New<U>,
    {
        Self { base: <TNode<Word32T> as New<U>>::new(other), _of: PhantomData }
    }
}

pub trait New<U>: Sized {
    unsafe fn new(other: TNode<U>) -> Self;
}
