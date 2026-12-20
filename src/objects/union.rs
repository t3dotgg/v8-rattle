// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/union.h

use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{ContextCell, NativeContext};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::debug_objects::BreakPoint;
use crate::src::objects::dictionary::{NameDictionary, NumberDictionary};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::fixed_array::{ArrayList, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{ExceptionHole, Hole, TheHole};
use crate::src::objects::js_array_buffer::JSArrayBufferView;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSWrappedFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::promise::{PromiseCapability, PromiseReaction};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo, UncompiledDataWithPreparseData};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{ExternalString, InternalizedString, String_};
use crate::src::objects::struct_::{AccessorPair, ClassPositions, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{ReadOnly, Weak};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::wasm::wasm_objects::{WasmCustomMap, WasmNull, WasmStruct};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_e13b5<Ts0, Ts1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_a0b39<Ts0, Ts1, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10, Ts11, Ts12, Ts13> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10, Ts11, Ts12, Ts13)>,
}

pub type Union_AccessorInfo_94d3 = internal_Union_a0b39<
    AccessorInfo,
    AccessorPair,
    Boolean,
    ClassPositions,
    HeapNumber,
    JSReceiver,
    Null,
    NumberDictionary,
    Smi,
    String_,
    Symbol,
    Undefined,
    Weak<HeapObject>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_917f9<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9)>,
}

pub type Union_BigInt_Boolean_3a09 =
    internal_Union_917f9<BigInt, Boolean, FixedArray, HeapNumber, JSReceiver, Null, Smi, String_, Symbol, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_fab93<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10)>,
}

pub type Union_BigInt_Boolean_2f6e = internal_Union_fab93<
    BigInt,
    Boolean,
    FunctionTemplateInfo,
    HeapNumber,
    JSReceiver,
    Null,
    Smi,
    String_,
    Symbol,
    TheHole,
    Undefined,
>;

pub type Union_BigInt_Boolean_da59 =
    internal_Union_917f9<BigInt, Boolean, HeapNumber, Hole, JSReceiver, Null, Smi, String_, Symbol, Undefined>;

pub type Union_BigInt_Boolean_b33f = internal_Union_917f9<
    BigInt,
    Boolean,
    HeapNumber,
    JSReceiver,
    Null,
    PromiseReaction,
    Smi,
    String_,
    Symbol,
    Undefined,
>;

pub type Union_BigInt_Boolean_1e8b = internal_Union_917f9<
    BigInt,
    Boolean,
    HeapNumber,
    JSReceiver,
    Null,
    Smi,
    SourceTextModule,
    String_,
    Symbol,
    Undefined,
>;

pub type Union_BigInt_Boolean_1197 =
    internal_Union_917f9<BigInt, Boolean, HeapNumber, JSReceiver, Null, Smi, String_, Symbol, TheHole, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_05a39<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7)>,
}

pub type Union_BigInt_Boolean_4a05 =
    internal_Union_05a39<BigInt, Boolean, HeapNumber, JSReceiver, Null, String_, Symbol, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_e5381<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6)>,
}

pub type Union_BigInt_Boolean_53a9 =
    internal_Union_e5381<BigInt, Boolean, JSReceiver, Null, String_, Symbol, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_e8a8b<Ts0, Ts1, Ts2, Ts3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3)>,
}

pub type Union_BigInt_HeapNumber_Smi_Undefined = internal_Union_e8a8b<BigInt, HeapNumber, Smi, Undefined>;

pub type JSAnyNotNumber = internal_Union_e5381<BigInt, String_, Symbol, Boolean, Null, Undefined, JSReceiver>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_3faed<Ts0, Ts1, Ts2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2)>,
}

pub type Union_BreakPoint_FixedArray_Undefined = internal_Union_3faed<BreakPoint, FixedArray, Undefined>;

pub type Union_BytecodeArray_0e2d =
    internal_Union_e8a8b<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>;

pub type Union_Cell_Smi_Weak_HeapObject = internal_Union_3faed<Cell, Smi, Weak<HeapObject>>;

pub type Union_14b6 = internal_Union_3faed<ClosureFeedbackCellArray, FeedbackVector, Undefined>;

pub type Union_Code_BytecodeArray_Undefined = internal_Union_3faed<Code, BytecodeArray, Undefined>;

pub type Union_ExceptionHole_Null_FixedArray = internal_Union_3faed<ExceptionHole, Null, FixedArray>;

pub type Union_FeedbackMetadata_05fe = internal_Union_3faed<FeedbackMetadata, ScopeInfo, TheHole>;

pub type Union_FixedArray_BreakPoint_Undefined = internal_Union_3faed<FixedArray, BreakPoint, Undefined>;

pub type Union_FixedArray_1999 = internal_Union_e8a8b<FixedArray, NameDictionary, PropertyArray, SwissNameDictionary>;

pub type Union_FixedArray_1b7b = internal_Union_3faed<FixedArray, PropertyArray, HeapObject>;

pub type Union_FixedArray_8262 = internal_Union_3faed<FixedArray, SharedFunctionInfo, Undefined>;

pub type Union_FixedArray_Smi_Undefined = internal_Union_3faed<FixedArray, Smi, Undefined>;

pub type Union_FixedArray_Weak_ByteArray = internal_Union_e13b5<FixedArray, Weak<ByteArray>>;

pub type Union_FixedArray_Weak_FixedArray = internal_Union_e13b5<FixedArray, Weak<FixedArray>>;

pub type Union_FixedArrayBase_1c39 = internal_Union_e8a8b<FixedArrayBase, PropertyArray, Smi, SwissNameDictionary>;

pub type Union_Foreign_Smi_Undefined = internal_Union_3faed<Foreign, Smi, Undefined>;

pub type JSAnyNotSmi = internal_Union_05a39<HeapNumber, BigInt, String_, Symbol, Boolean, Null, Undefined, JSReceiver>;

pub type Union_HeapObject_Smi_Weak_HeapObject = internal_Union_3faed<HeapObject, Smi, Weak<HeapObject>>;

pub type HeapObjectReference = internal_Union_e13b5<HeapObject, Weak<HeapObject>>;

pub type Union_InterceptorInfo_Smi_Undefined = internal_Union_3faed<InterceptorInfo, Smi, Undefined>;

pub type Union_JSBoundFunction_6bb5 = internal_Union_e5381<
    JSBoundFunction,
    JSFunction,
    JSGeneratorObject,
    JSObject,
    JSProxy,
    JSWrappedFunction,
    Undefined,
>;

pub type Union_JSBoundFunction_845e = internal_Union_e5381<
    JSBoundFunction,
    JSFunction,
    JSObject,
    JSProxy,
    JSWrappedFunction,
    JSGeneratorObject,
    Undefined,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_fd8b3<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5)>,
}

pub type Union_JSBoundFunction_d7f0 =
    internal_Union_fd8b3<JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Union_614d5<Ts0, Ts1, Ts2, Ts3, Ts4> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4)>,
}

pub type JSCallable = internal_Union_614d5<JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction>;

pub type Union_JSFunction_a7c9 = internal_Union_3faed<JSFunction, JSGeneratorObject, SharedFunctionInfo>;

pub type Union_JSObject_bc8a = internal_Union_fd8b3<
    JSObject,
    CppHeapExternalObject,
    NativeContext,
    CppGCManagedBase,
    EmbedderDataArray,
    ExternalString,
>;

pub type Union_JSPromise_98dd = internal_Union_3faed<JSPromise, PromiseCapability, Undefined>;

pub type Union_JSReceiver_2d8f = internal_Union_3faed<JSReceiver, FixedArray, NumberDictionary>;

pub type Union_JSReceiver_Map_TheHole_Tuple2 = internal_Union_e8a8b<JSReceiver, Map, TheHole, Tuple2>;

pub type Union_JSReceiver_Map_Tuple2_TheHole = internal_Union_e8a8b<JSReceiver, Map, Tuple2, TheHole>;

pub type Union_JSReceiver_Null_Hole = internal_Union_3faed<JSReceiver, Null, Hole>;

pub type Union_JSReceiver_Symbol_Undefined = internal_Union_3faed<JSReceiver, Symbol, Undefined>;

pub type Union_Map_PropertyCell_1f90 = internal_Union_614d5<Map, PropertyCell, AllocationSite, ContextCell, ScopeInfo>;

pub type Union_Map_fae5 =
    internal_Union_fd8b3<Map, PrototypeInfo, PrototypeSharedClosureInfo, Smi, TransitionArray, Weak<HeapObject>>;

pub type Union_Null_Weak_HeapObject = internal_Union_e13b5<Null, Weak<HeapObject>>;

pub type Union_Null_Weak_Map = internal_Union_e13b5<Null, Weak<Map>>;

pub type Union_ReadOnly_FixedArray_ByteArray = internal_Union_e13b5<ReadOnly<FixedArray>, ByteArray>;

pub type Union_2cbb = internal_Union_e13b5<ReadOnly<FixedArray>, Weak<ByteArray>>;

pub type Union_ScopeInfo_5fcd = internal_Union_3faed<ScopeInfo, FeedbackMetadata, TheHole>;

pub type Union_ScopeInfo_Smi_String_ = internal_Union_3faed<ScopeInfo, Smi, String_>;

pub type Union_1fd9 = internal_Union_3faed<SharedFunctionInfo, JSFunction, JSGeneratorObject>;

pub type Union_Smi_Cell_Weak_JSArrayBufferView = internal_Union_3faed<Smi, Cell, Weak<JSArrayBufferView>>;

pub type Union_Smi_FixedArray_bcbc =
    internal_Union_917f9<Smi, FixedArray, HeapNumber, BigInt, String_, Symbol, Boolean, Null, Undefined, JSReceiver>;

pub type Union_Smi_FixedArray_Undefined = internal_Union_3faed<Smi, FixedArray, Undefined>;

pub type Union_Smi_Foreign_Undefined = internal_Union_3faed<Smi, Foreign, Undefined>;

pub type Union_Smi_57b0 = internal_Union_fab93<
    Smi,
    FunctionTemplateInfo,
    HeapNumber,
    BigInt,
    String_,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
    TheHole,
>;

pub type Union_Smi_HeapNumber_bc61 =
    internal_Union_917f9<Smi, HeapNumber, BigInt, String_, Symbol, Boolean, Null, Undefined, JSReceiver, ArrayList>;

pub type Union_Smi_HeapNumber_391e =
    internal_Union_917f9<Smi, HeapNumber, BigInt, String_, Symbol, Boolean, Null, Undefined, JSReceiver, FixedArray>;

pub type Union_Smi_HeapNumber_64fc = internal_Union_917f9<
    Smi,
    HeapNumber,
    BigInt,
    String_,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
    FixedArrayBase,
>;

pub type Union_Smi_HeapNumber_7edb = internal_Union_917f9<
    Smi,
    HeapNumber,
    BigInt,
    String_,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
    FunctionTemplateInfo,
>;

pub type Union_Smi_HeapNumber_0f9f = internal_Union_fab93<
    Smi,
    HeapNumber,
    BigInt,
    String_,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
    Hole,
    UninitializedHeapNumber,
>;

pub type Union_Smi_HeapNumber_453e =
    internal_Union_917f9<Smi, HeapNumber, BigInt, String_, Symbol, Boolean, Null, Undefined, JSReceiver, Hole>;

pub type JSAnyOrSharedFunctionInfo = internal_Union_917f9<
    Smi,
    HeapNumber,
    BigInt,
    String_,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
    SharedFunctionInfo,
>;

pub type Union_Smi_HeapNumber_66d4 = internal_Union_917f9<
    Smi,
    HeapNumber,
    BigInt,
    String_,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
    SourceTextModule,
>;

pub type Union_Smi_HeapNumber_912c =
    internal_Union_917f9<Smi, HeapNumber, BigInt, String_, Symbol, Boolean, Null, Undefined, JSReceiver, TheHole>;

pub type Union_Smi_HeapNumber_0d75 = internal_Union_a0b39<
    Smi,
    HeapNumber,
    String_,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
    Weak<Map>,
    AccessorInfo,
    AccessorPair,
    ClassPositions,
    NumberDictionary,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAny {
    pub _empty: u8,
}

pub type JSPrimitive = internal_Union_05a39<Smi, HeapNumber, BigInt, String_, Symbol, Boolean, Null, Undefined>;

pub type Union_Smi_HeapNumber_BigInt_Undefined = internal_Union_e8a8b<Smi, HeapNumber, BigInt, Undefined>;

pub type Numeric = internal_Union_3faed<Smi, HeapNumber, BigInt>;

pub type Union_Smi_HeapNumber_667a = internal_Union_fd8b3<Smi, HeapNumber, String_, Boolean, Null, Undefined>;

pub type Union_Smi_HeapNumber_Undefined = internal_Union_3faed<Smi, HeapNumber, Undefined>;

pub type MaybeObject = internal_Union_3faed<Smi, HeapObject, Weak<HeapObject>>;

pub type Union_Smi_InterceptorInfo_Undefined = internal_Union_3faed<Smi, InterceptorInfo, Undefined>;

pub type Union_Smi_d88a = internal_Union_3faed<Smi, InternalizedString, HeapNumber>;

pub type Union_Smi_Map_Weak_Map_07c1 =
    internal_Union_fd8b3<Smi, Map, Weak<Map>, TransitionArray, PrototypeInfo, PrototypeSharedClosureInfo>;

pub type Union_Smi_Map_Weak_Map = internal_Union_3faed<Smi, Map, Weak<Map>>;

pub type Union_Smi_Object_aab6 = internal_Union_e8a8b<Smi, Object, HeapObject, Weak<HeapObject>>;

pub type Union_Smi_79d6 = internal_Union_917f9<
    Smi,
    PromiseReaction,
    HeapNumber,
    BigInt,
    String_,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
>;

pub type Union_Smi_4234 = internal_Union_3faed<Smi, PrototypeInfo, PrototypeSharedClosureInfo>;

pub type Union_Smi_ReadOnly_FixedArray = internal_Union_e13b5<Smi, ReadOnly<FixedArray>>;

pub type Union_Smi_String__ScopeInfo = internal_Union_3faed<Smi, String_, ScopeInfo>;

pub type Union_Smi_b316 = internal_Union_e8a8b<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>;

pub type Union_Smi_5528 = internal_Union_3faed<Smi, TrustedObject, Weak<TrustedObject>>;

pub type Union_Smi_Undefined_HeapNumber_BigInt = internal_Union_e8a8b<Smi, Undefined, HeapNumber, BigInt>;

pub type Union_Smi_Weak_FixedArray = internal_Union_e13b5<Smi, Weak<FixedArray>>;

pub type Union_String__WasmNull_Null = internal_Union_3faed<String_, WasmNull, Null>;

pub type Union_e133 = internal_Union_3faed<SwissNameDictionary, FixedArrayBase, PropertyArray>;

pub type Union_Symbol_JSReceiver_Undefined = internal_Union_3faed<Symbol, JSReceiver, Undefined>;

pub type Union_TransitionArray_Map_Weak_Map = internal_Union_3faed<TransitionArray, Map, Weak<Map>>;

pub type Union_Undefined_b0bf = internal_Union_3faed<Undefined, FeedbackVector, ClosureFeedbackCellArray>;

pub type Union_Undefined_7b86 = internal_Union_e5381<
    Undefined,
    JSGeneratorObject,
    JSBoundFunction,
    JSFunction,
    JSObject,
    JSProxy,
    JSWrappedFunction,
>;

pub type Union_WasmStruct_01ff = internal_Union_3faed<WasmStruct, WasmCustomMap, WasmNull>;

pub type Union_Weak_FixedArray_ByteArray = internal_Union_e13b5<Weak<FixedArray>, ByteArray>;

pub type Union_Weak_FixedArray_Weak_ByteArray = internal_Union_e13b5<Weak<FixedArray>, Weak<ByteArray>>;
