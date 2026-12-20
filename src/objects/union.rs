// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/union.h

use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::{ContextCell, NativeContext};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::fixed_array::{ArrayList, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{Hole, TheHole};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSWrappedFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{ExternalString, String};
use crate::src::objects::struct_::{AccessorPair, ClassPositions};
use crate::src::objects::tagged::Weak;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionArray;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union<Ts0, Ts1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union_2<Ts0, Ts1, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10, Ts11, Ts12, Ts13> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10, Ts11, Ts12, Ts13)>,
}

pub type UnionBooleanAccessorInfo = Union_2<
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
pub struct Union10<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9)>,
}

pub type UnionHeapNumberFixedArray =
    Union10<BigInt, Boolean, FixedArray, HeapNumber, JSReceiver, Null, Smi, String, Symbol, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union11<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8, Ts9, Ts10)>,
}

pub type UnionHeapNumberFunctionTemplateInfo = Union11<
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

pub type UnionHoleBigInt = Union10<BigInt, Boolean, HeapNumber, Hole, JSReceiver, Null, Smi, String, Symbol, Undefined>;

pub type UnionJSReceiverSmi =
    Union10<BigInt, Boolean, HeapNumber, JSReceiver, Null, PromiseReaction, Smi, String, Symbol, Undefined>;

pub type UnionJSReceiverSourceTextModule =
    Union10<BigInt, Boolean, HeapNumber, JSReceiver, Null, Smi, SourceTextModule, String, Symbol, Undefined>;

pub type UnionJSReceiverString =
    Union10<BigInt, Boolean, HeapNumber, JSReceiver, Null, Smi, String, Symbol, TheHole, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union8<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7)>,
}

pub type UnionJSReceiverSymbol = Union8<BigInt, Boolean, HeapNumber, JSReceiver, Null, String, Symbol, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union7<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6)>,
}

pub type UnionNull = Union7<BigInt, Boolean, JSReceiver, Null, String, Symbol, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union4<Ts0, Ts1, Ts2, Ts3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3)>,
}

pub type JSAnyNotNumber = Union7<BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union3<Ts0, Ts1, Ts2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2)>,
}

pub type JSAnyNotSmi = Union8<HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver>;

pub type HeapObjectReference = Union<HeapObject, Weak<HeapObject>>;

pub type UnionJSObject =
    Union7<JSBoundFunction, JSFunction, JSGeneratorObject, JSObject, JSProxy, JSWrappedFunction, Undefined>;

pub type UnionJSProxyJSGeneratorObject =
    Union7<JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction, JSGeneratorObject, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union6<Ts0, Ts1, Ts2, Ts3, Ts4, Ts5> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4, Ts5)>,
}

pub type UnionJSProxyUndefined = Union6<JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction, Undefined>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Union5<Ts0, Ts1, Ts2, Ts3, Ts4> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1, Ts2, Ts3, Ts4)>,
}

pub type JSCallable = Union5<JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction>;

pub type UnionCppGCManagedBase =
    Union6<JSObject, CppHeapExternalObject, NativeContext, CppGCManagedBase, EmbedderDataArray, ExternalString>;

pub type JSObjectOrUndefined = Union<JSObject, Undefined>;

pub type JSPrototype = Union<JSReceiver, Null>;

pub type UnionContextCell = Union5<Map, PropertyCell, AllocationSite, ContextCell, ScopeInfo>;

pub type UnionSmi = Union6<Map, PrototypeInfo, PrototypeSharedClosureInfo, Smi, TransitionArray, Weak<HeapObject>>;

pub type UnionBigIntFixedArray =
    Union10<Smi, FixedArray, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver>;

pub type UnionBigIntFunctionTemplateInfo = Union11<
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

pub type UnionStringArrayList =
    Union10<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, ArrayList>;

pub type UnionStringFixedArray =
    Union10<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, FixedArray>;

pub type UnionStringFixedArrayBase =
    Union10<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, FixedArrayBase>;

pub type UnionStringFunctionTemplateInfo =
    Union10<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, FunctionTemplateInfo>;

pub type UnionStringHoleUninitializedHeapNumber = Union11<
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

pub type UnionStringHole = Union10<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, Hole>;

pub type JSAnyOrSharedFunctionInfo =
    Union10<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, SharedFunctionInfo>;

pub type UnionStringSourceTextModule =
    Union10<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, SourceTextModule>;

pub type UnionStringTheHole =
    Union10<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver, TheHole>;

pub type UnionStringMap = Union_2<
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
pub struct JSAny {
    pub _empty: u8,
}

pub type JSPrimitive = Union8<Smi, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined>;

pub type Numeric = Union3<Smi, HeapNumber, BigInt>;

pub type UnionBooleanSmi = Union6<Smi, HeapNumber, String, Boolean, Null, Undefined>;

pub type Number = Union<Smi, HeapNumber>;

pub type MaybeObject = Union3<Smi, HeapObject, Weak<HeapObject>>;

pub type UnionTransitionArray = Union6<Smi, Map, Weak<Map>, TransitionArray, PrototypeInfo, PrototypeSharedClosureInfo>;

pub type UnionHeapObject = Union4<Smi, Object, HeapObject, Weak<HeapObject>>;

pub type UnionBigIntPromiseReaction =
    Union10<Smi, PromiseReaction, HeapNumber, BigInt, String, Symbol, Boolean, Null, Undefined, JSReceiver>;

pub type UnionJSFunction =
    Union7<Undefined, JSGeneratorObject, JSBoundFunction, JSFunction, JSObject, JSProxy, JSWrappedFunction>;
