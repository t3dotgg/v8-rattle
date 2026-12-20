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
use crate::src::objects::string::{ExternalString, InternalizedString, String};
use crate::src::objects::struct_::{AccessorPair, ClassPositions, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{ReadOnly, Weak};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::wasm::wasm_objects::{WasmCustomMap, WasmNull, WasmStruct};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union<Ts0, Ts1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionBigInt<Ts0, Ts1, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10, Ts11, Ts12, Ts13> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10, Ts11, Ts12, Ts13)>,
}

pub type UnionAccessorPair = UnionBigInt<
    AccessorInfo,
    AccessorPair,
    Boolean,
    ClassPositions,
    HeapNumber,
    JSReceiver,
    Null,
    NumberDictionary,
    Smi,
    String,
    Symbol,
    Undefined,
    Weak<HeapObject>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union_5<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9)>,
}

pub type UnionBooleanNullFixedArray =
    Union_5<BigInt, Boolean, FixedArray, HeapNumber, JSReceiver, Null, Smi, String, Symbol, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union_9<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10)>,
}

pub type UnionBooleanNullFunctionTemplateInfo = Union_9<
    BigInt,
    Boolean,
    FunctionTemplateInfo,
    HeapNumber,
    JSReceiver,
    Null,
    Smi,
    String,
    Symbol,
    TheHole,
    Undefined,
>;

pub type UnionBooleanNullHeapNumber =
    Union_5<BigInt, Boolean, HeapNumber, Hole, JSReceiver, Null, Smi, String, Symbol, Undefined>;

pub type UnionBooleanPromiseReaction =
    Union_5<BigInt, Boolean, HeapNumber, JSReceiver, Null, PromiseReaction, Smi, String, Symbol, Undefined>;

pub type UnionBooleanSmiSourceTextModule =
    Union_5<BigInt, Boolean, HeapNumber, JSReceiver, Null, Smi, SourceTextModule, String, Symbol, Undefined>;

pub type UnionBooleanSmiString =
    Union_5<BigInt, Boolean, HeapNumber, JSReceiver, Null, Smi, String, Symbol, TheHole, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union_4<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7)>,
}

pub type UnionBooleanString = Union_4<BigInt, Boolean, HeapNumber, JSReceiver, Null, String, Symbol, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union_8<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6)>,
}

pub type UnionBooleanSymbol = Union_8<BigInt, Boolean, JSReceiver, Null, String, Symbol, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union_3<Ts0, Ts1, Ts2, Ts3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3)>,
}

pub type UnionHeapNumberSmi = Union_3<BigInt, HeapNumber, Smi, Undefined>;

pub type UnionStringBigInt = Union_8<BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union_2<Ts0, Ts1, Ts2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2)>,
}

pub type UnionFixedArrayBreakPoint = Union_2<BreakPoint, FixedArray, Undefined>;

pub type UnionInterpreterData = Union_3<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>;

pub type UnionSmiCell = Union_2<Cell, Smi, Weak<HeapObject>>;

pub type UnionFeedbackVectorClosureFeedbackCellArray = Union_2<ClosureFeedbackCellArray, FeedbackVector, Undefined>;

pub type UnionBytecodeArray = Union_2<Code, BytecodeArray, Undefined>;

pub type UnionNullExceptionHole = Union_2<ExceptionHole, Null, FixedArray>;

pub type UnionScopeInfo = Union_2<FeedbackMetadata, ScopeInfo, TheHole>;

pub type UnionBreakPoint = Union_2<FixedArray, BreakPoint, Undefined>;

pub type UnionNameDictionary = Union_3<FixedArray, NameDictionary, PropertyArray, SwissNameDictionary>;

pub type UnionPropertyArrayFixedArray = Union_2<FixedArray, PropertyArray, HeapObject>;

pub type UnionSharedFunctionInfo = Union_2<FixedArray, SharedFunctionInfo, Undefined>;

pub type UnionSmiFixedArray = Union_2<FixedArray, Smi, Undefined>;

pub type UnionByteArrayWeakFixedArray = Union<FixedArray, Weak<ByteArray>>;

pub type UnionFixedArrayWeakFixedArray = Union<FixedArray, Weak<FixedArray>>;

pub type UnionPropertyArrayFixedArrayBase = Union_3<FixedArrayBase, PropertyArray, Smi, SwissNameDictionary>;

pub type UnionSmiForeign = Union_2<Foreign, Smi, Undefined>;

pub type UnionBigInt_2 = Union_4<HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver>;

pub type UnionSmiHeapObject = Union_2<HeapObject, Smi, Weak<HeapObject>>;

pub type UnionHeapObjectWeakHeapObject = Union<HeapObject, Weak<HeapObject>>;

pub type UnionSmiInterceptorInfo = Union_2<InterceptorInfo, Smi, Undefined>;

pub type UnionJSFunctionJSWrappedFunction =
    Union_8<JSBoundFunction, JSFunction, JSGeneratorObject, JSObject, JSProxy, JSWrappedFunction, Undefined>;

pub type UnionJSFunctionJSGeneratorObject =
    Union_8<JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction, JSGeneratorObject, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union_6<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5)>,
}

pub type UnionJSFunctionUndefined =
    Union_6<JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union_7<Ts0, Ts1, Ts2, Ts3, Ts4> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4)>,
}

pub type UnionJSFunctionJSBoundFunction = Union_7<JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction>;

pub type UnionJSGeneratorObjectJSFunction = Union_2<JSFunction, JSGeneratorObject, SharedFunctionInfo>;

pub type UnionCppHeapExternalObject =
    Union_6<JSObject, CppHeapExternalObject, NativeContext, CppGCManagedBase, EmbedderDataArray, ExternalString>;

pub type UnionPromiseCapability = Union_2<JSPromise, PromiseCapability, Undefined>;

pub type UnionFixedArrayJSReceiver = Union_2<JSReceiver, FixedArray, NumberDictionary>;

pub type UnionMapTuple2 = Union_3<JSReceiver, Map, TheHole, Tuple2>;

pub type UnionMapTheHole = Union_3<JSReceiver, Map, Tuple2, TheHole>;

pub type UnionNullJSReceiver = Union_2<JSReceiver, Null, Hole>;

pub type UnionSymbol = Union_2<JSReceiver, Symbol, Undefined>;

pub type UnionPropertyCell = Union_7<Map, PropertyCell, AllocationSite, ContextCell, ScopeInfo>;

pub type UnionPrototypeInfoMap =
    Union_6<Map, PrototypeInfo, PrototypeSharedClosureInfo, Smi, TransitionArray, Weak<HeapObject>>;

pub type UnionHeapObjectWeakNull = Union<Null, Weak<HeapObject>>;

pub type UnionMapWeak = Union<Null, Weak<Map>>;

pub type UnionByteArrayFixedArrayReadOnly = Union<ReadOnly<FixedArray>, ByteArray>;

pub type UnionByteArrayWeakFixedArrayReadOnly = Union<ReadOnly<FixedArray>, Weak<ByteArray>>;

pub type UnionFeedbackMetadata = Union_2<ScopeInfo, FeedbackMetadata, TheHole>;

pub type UnionSmiScopeInfo = Union_2<ScopeInfo, Smi, String>;

pub type UnionJSFunctionSharedFunctionInfo = Union_2<SharedFunctionInfo, JSFunction, JSGeneratorObject>;

pub type UnionCell = Union_2<Smi, Cell, Weak<JSArrayBufferView>>;

pub type UnionFixedArraySmiHeapNumber =
    Union_5<Smi, FixedArray, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver>;

pub type UnionFixedArraySmiUndefined = Union_2<Smi, FixedArray, Undefined>;

pub type UnionForeign = Union_2<Smi, Foreign, Undefined>;

pub type UnionFunctionTemplateInfo = Union_9<
    Smi,
    FunctionTemplateInfo,
    HeapNumber,
    BigInt,
    String,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
    TheHole,
>;

pub type UnionHeapNumberArrayList =
    Union_5<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, ArrayList>;

pub type UnionHeapNumberFixedArray =
    Union_5<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, FixedArray>;

pub type UnionHeapNumberFixedArrayBase =
    Union_5<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, FixedArrayBase>;

pub type UnionHeapNumberFunctionTemplateInfo =
    Union_5<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, FunctionTemplateInfo>;

pub type UnionHeapNumberHoleUninitializedHeapNumber = Union_9<
    Smi,
    HeapNumber,
    BigInt,
    String,
    Symbol,
    Boolean,
    Null,
    Undefined,
    JSReceiver,
    Hole,
    UninitializedHeapNumber,
>;

pub type UnionHeapNumberHole =
    Union_5<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, Hole>;

pub type UnionHeapNumberSharedFunctionInfo =
    Union_5<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, SharedFunctionInfo>;

pub type UnionHeapNumberSourceTextModule =
    Union_5<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, SourceTextModule>;

pub type UnionHeapNumberTheHole =
    Union_5<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, TheHole>;

pub type UnionHeapNumberMap = UnionBigInt<
    Smi,
    HeapNumber,
    String,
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
pub struct UnionHeapNumberBigInt {
    pub _empty: u8,
}

pub type UnionHeapNumberBigInt_2 = Union_4<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined>;

pub type UnionHeapNumberBigInt_3 = Union_3<Smi, HeapNumber, BigInt, Undefined>;

pub type UnionHeapNumberBigInt_4 = Union_2<Smi, HeapNumber, BigInt>;

pub type UnionHeapNumberString = Union_6<Smi, HeapNumber, String, Boolean, Null, Undefined>;

pub type UnionHeapNumberUndefined = Union_2<Smi, HeapNumber, Undefined>;

pub type UnionHeapObject = Union_2<Smi, HeapObject, Weak<HeapObject>>;

pub type UnionInterceptorInfo = Union_2<Smi, InterceptorInfo, Undefined>;

pub type UnionInternalizedString = Union_2<Smi, InternalizedString, HeapNumber>;

pub type UnionMapTransitionArray =
    Union_6<Smi, Map, Weak<Map>, TransitionArray, PrototypeInfo, PrototypeSharedClosureInfo>;

pub type UnionMapSmi = Union_2<Smi, Map, Weak<Map>>;

pub type UnionObject = Union_3<Smi, Object, HeapObject, Weak<HeapObject>>;

pub type UnionPromiseReaction =
    Union_5<Smi, PromiseReaction, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver>;

pub type UnionPrototypeInfoSmi = Union_2<Smi, PrototypeInfo, PrototypeSharedClosureInfo>;

pub type UnionFixedArrayReadOnly = Union<Smi, ReadOnly<FixedArray>>;

pub type UnionStringSmi = Union_2<Smi, String, ScopeInfo>;

pub type UnionSwissNameDictionary = Union_3<Smi, SwissNameDictionary, FixedArrayBase, PropertyArray>;

pub type UnionTrustedObject = Union_2<Smi, TrustedObject, Weak<TrustedObject>>;

pub type UnionUndefined = Union_3<Smi, Undefined, HeapNumber, BigInt>;

pub type UnionFixedArrayWeakSmi = Union<Smi, Weak<FixedArray>>;

pub type UnionWasmNull = Union_2<String, WasmNull, Null>;

pub type UnionFixedArrayBaseSwissNameDictionary = Union_2<SwissNameDictionary, FixedArrayBase, PropertyArray>;

pub type UnionJSReceiver = Union_2<Symbol, JSReceiver, Undefined>;

pub type UnionMapTransitionArray_2 = Union_2<TransitionArray, Map, Weak<Map>>;

pub type UnionFeedbackVectorUndefined = Union_2<Undefined, FeedbackVector, ClosureFeedbackCellArray>;

pub type UnionJSGeneratorObjectUndefined =
    Union_8<Undefined, JSGeneratorObject, JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction>;

pub type UnionWasmCustomMap = Union_2<WasmStruct, WasmCustomMap, WasmNull>;

pub type UnionByteArrayFixedArrayWeak = Union<Weak<FixedArray>, ByteArray>;

pub type UnionByteArrayWeakFixedArrayWeak = Union<Weak<FixedArray>, Weak<ByteArray>>;
