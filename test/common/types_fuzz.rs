// Copyright 2014 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/common/types-fuzz.h

use crate::instance_types;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting};
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::src::copies::lib::__utility::swap::swap_f64;
use crate::src::copies::lib::__vector::vector::{vector_Handle_Object, vector_Type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandle_Map, DirectHandle_Object, Handle_HeapNumber, Handle_Hole,
    Handle_InternalizedString, Handle_JSArray, Handle_JSObject, Handle_Map, Handle_Object, Handle_Oddball, Handle_Smi,
    Handle_String_,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_AllocationSite, kNullMaybeHandle};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::IsMinusZero;
use crate::src::objects::casting::Cast_HeapNumber_Object_Tagged;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::IsHeapNumber;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapNumber, Tagged_InternalizedString, Tagged_JSArray, Tagged_JSObject, Tagged_Map, Tagged_Smi,
    Tagged_String_,
};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::__optional::optional::optional_PersistentHandlesScope;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types {
    pub None_: Type,
    pub Negative31: Type,
    pub Null: Type,
    pub Undefined: Type,
    pub Boolean: Type,
    pub Unsigned30: Type,
    pub MinusZero: Type,
    pub NaN: Type,
    pub Symbol: Type,
    pub InternalizedString: Type,
    pub OtherCallable: Type,
    pub OtherObject: Type,
    pub OtherUndetectable: Type,
    pub CallableProxy: Type,
    pub OtherProxy: Type,
    pub CallableFunction: Type,
    pub ClassConstructor: Type,
    pub BoundFunction: Type,
    pub OtherInternal: Type,
    pub ExternalPointer: Type,
    pub Array: Type,
    pub UnsignedBigInt63: Type,
    pub OtherUnsignedBigInt64: Type,
    pub NegativeBigInt63: Type,
    pub OtherBigInt: Type,
    pub WasmObject: Type,
    pub SandboxedPointer: Type,
    pub Machine: Type,
    pub Hole: Type,
    pub StringWrapper: Type,
    pub TypedArray: Type,
    pub Signed31: Type,
    pub Signed32: Type,
    pub Signed32OrMinusZero: Type,
    pub Signed32OrMinusZeroOrNaN: Type,
    pub Negative32: Type,
    pub Unsigned31: Type,
    pub Unsigned32: Type,
    pub Unsigned32OrMinusZero: Type,
    pub Unsigned32OrMinusZeroOrNaN: Type,
    pub Integral32: Type,
    pub Integral32OrMinusZero: Type,
    pub Integral32OrMinusZeroOrNaN: Type,
    pub PlainNumber: Type,
    pub OrderedNumber: Type,
    pub MinusZeroOrNaN: Type,
    pub Number: Type,
    pub SignedBigInt64: Type,
    pub UnsignedBigInt64: Type,
    pub BigInt: Type,
    pub Numeric: Type,
    pub String_: Type,
    pub StringOrStringWrapper: Type,
    pub UniqueName: Type,
    pub Name: Type,
    pub InternalizedStringOrNull: Type,
    pub BooleanOrNumber: Type,
    pub BooleanOrNullOrNumber: Type,
    pub BooleanOrNullOrUndefined: Type,
    pub NullOrNumber: Type,
    pub NullOrUndefined: Type,
    pub Undetectable: Type,
    pub NumberOrHole: Type,
    pub NumberOrOddball: Type,
    pub NumberOrOddballOrHole: Type,
    pub NumericOrString: Type,
    pub NumberOrUndefined: Type,
    pub NumberOrUndefinedOrHole: Type,
    pub PlainPrimitive: Type,
    pub NonBigIntPrimitive: Type,
    pub Primitive: Type,
    pub OtherUndetectableOrUndefined: Type,
    pub Proxy: Type,
    pub ArrayOrOtherObject: Type,
    pub ArrayOrProxy: Type,
    pub StringWrapperOrOtherObject: Type,
    pub Function: Type,
    pub DetectableCallable: Type,
    pub Callable: Type,
    pub NonCallable: Type,
    pub NonCallableOrNull: Type,
    pub DetectableObject: Type,
    pub DetectableReceiver: Type,
    pub DetectableReceiverOrNull: Type,
    pub Object: Type,
    pub Receiver: Type,
    pub ReceiverOrUndefined: Type,
    pub ReceiverOrNull: Type,
    pub ReceiverOrNullOrUndefined: Type,
    pub SymbolOrReceiver: Type,
    pub StringOrReceiver: Type,
    pub Unique: Type,
    pub Internal: Type,
    pub NonInternal: Type,
    pub NonBigInt: Type,
    pub NonNumber: Type,
    pub StringOrOddball: Type,
    pub Any: Type,
    pub SignedSmall: Type,
    pub UnsignedSmall: Type,
    pub SmiConstant: Type,
    pub Signed32Constant: Type,
    pub ObjectConstant1: Type,
    pub ObjectConstant2: Type,
    pub ArrayConstant: Type,
    pub UninitializedConstant: Type,
    pub Integer: Type,
    pub types: vector_Type,
    pub values: vector_Handle_Object,
    pub integers: DirectHandleVector_Object,
    pub zone_: *mut Zone,
    pub js_heap_broker_: JSHeapBroker,
    pub js_heap_broker_scope_: JSHeapBrokerScopeForTesting,
    pub persistent_scope_: optional_PersistentHandlesScope,
    pub current_broker_: CurrentHeapBrokerScope,
    pub rng_: *mut RandomNumberGenerator,
}

impl Types {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, mut isolate: *mut Isolate, rng: *mut RandomNumberGenerator) {
        (*this).None_ = Type::new();
        (*this).Negative31 = Type::new();
        (*this).Null = Type::new();
        (*this).Undefined = Type::new();
        (*this).Boolean = Type::new();
        (*this).Unsigned30 = Type::new();
        (*this).MinusZero = Type::new();
        (*this).NaN = Type::new();
        (*this).Symbol = Type::new();
        (*this).InternalizedString = Type::new();
        (*this).OtherCallable = Type::new();
        (*this).OtherObject = Type::new();
        (*this).OtherUndetectable = Type::new();
        (*this).CallableProxy = Type::new();
        (*this).OtherProxy = Type::new();
        (*this).CallableFunction = Type::new();
        (*this).ClassConstructor = Type::new();
        (*this).BoundFunction = Type::new();
        (*this).OtherInternal = Type::new();
        (*this).ExternalPointer = Type::new();
        (*this).Array = Type::new();
        (*this).UnsignedBigInt63 = Type::new();
        (*this).OtherUnsignedBigInt64 = Type::new();
        (*this).NegativeBigInt63 = Type::new();
        (*this).OtherBigInt = Type::new();
        (*this).WasmObject = Type::new();
        (*this).SandboxedPointer = Type::new();
        (*this).Machine = Type::new();
        (*this).Hole = Type::new();
        (*this).StringWrapper = Type::new();
        (*this).TypedArray = Type::new();
        (*this).Signed31 = Type::new();
        (*this).Signed32 = Type::new();
        (*this).Signed32OrMinusZero = Type::new();
        (*this).Signed32OrMinusZeroOrNaN = Type::new();
        (*this).Negative32 = Type::new();
        (*this).Unsigned31 = Type::new();
        (*this).Unsigned32 = Type::new();
        (*this).Unsigned32OrMinusZero = Type::new();
        (*this).Unsigned32OrMinusZeroOrNaN = Type::new();
        (*this).Integral32 = Type::new();
        (*this).Integral32OrMinusZero = Type::new();
        (*this).Integral32OrMinusZeroOrNaN = Type::new();
        (*this).PlainNumber = Type::new();
        (*this).OrderedNumber = Type::new();
        (*this).MinusZeroOrNaN = Type::new();
        (*this).Number = Type::new();
        (*this).SignedBigInt64 = Type::new();
        (*this).UnsignedBigInt64 = Type::new();
        (*this).BigInt = Type::new();
        (*this).Numeric = Type::new();
        (*this).String_ = Type::new();
        (*this).StringOrStringWrapper = Type::new();
        (*this).UniqueName = Type::new();
        (*this).Name = Type::new();
        (*this).InternalizedStringOrNull = Type::new();
        (*this).BooleanOrNumber = Type::new();
        (*this).BooleanOrNullOrNumber = Type::new();
        (*this).BooleanOrNullOrUndefined = Type::new();
        (*this).NullOrNumber = Type::new();
        (*this).NullOrUndefined = Type::new();
        (*this).Undetectable = Type::new();
        (*this).NumberOrHole = Type::new();
        (*this).NumberOrOddball = Type::new();
        (*this).NumberOrOddballOrHole = Type::new();
        (*this).NumericOrString = Type::new();
        (*this).NumberOrUndefined = Type::new();
        (*this).NumberOrUndefinedOrHole = Type::new();
        (*this).PlainPrimitive = Type::new();
        (*this).NonBigIntPrimitive = Type::new();
        (*this).Primitive = Type::new();
        (*this).OtherUndetectableOrUndefined = Type::new();
        (*this).Proxy = Type::new();
        (*this).ArrayOrOtherObject = Type::new();
        (*this).ArrayOrProxy = Type::new();
        (*this).StringWrapperOrOtherObject = Type::new();
        (*this).Function = Type::new();
        (*this).DetectableCallable = Type::new();
        (*this).Callable = Type::new();
        (*this).NonCallable = Type::new();
        (*this).NonCallableOrNull = Type::new();
        (*this).DetectableObject = Type::new();
        (*this).DetectableReceiver = Type::new();
        (*this).DetectableReceiverOrNull = Type::new();
        (*this).Object = Type::new();
        (*this).Receiver = Type::new();
        (*this).ReceiverOrUndefined = Type::new();
        (*this).ReceiverOrNull = Type::new();
        (*this).ReceiverOrNullOrUndefined = Type::new();
        (*this).SymbolOrReceiver = Type::new();
        (*this).StringOrReceiver = Type::new();
        (*this).Unique = Type::new();
        (*this).Internal = Type::new();
        (*this).NonInternal = Type::new();
        (*this).NonBigInt = Type::new();
        (*this).NonNumber = Type::new();
        (*this).StringOrOddball = Type::new();
        (*this).Any = Type::new();
        (*this).SignedSmall = Type::new();
        (*this).UnsignedSmall = Type::new();
        (*this).SmiConstant = Type::new();
        (*this).Signed32Constant = Type::new();
        (*this).ObjectConstant1 = Type::new();
        (*this).ObjectConstant2 = Type::new();
        (*this).ArrayConstant = Type::new();
        (*this).UninitializedConstant = Type::new();
        (*this).Integer = Type::new();
        (*this).types = vector_Type::new();
        (*this).values = vector_Handle_Object::new();
        (*this).integers = DirectHandleVector_Object::new_Isolate(isolate);
        (*this).zone_ = zone;
        JSHeapBroker::ctor(&raw mut (*this).js_heap_broker_, isolate, zone);
        (*this).js_heap_broker_scope_ =
            JSHeapBrokerScopeForTesting::new_Isolate_ptr(&raw mut (*this).js_heap_broker_, isolate, zone);
        (*this).persistent_scope_ = optional_PersistentHandlesScope::new();
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).js_heap_broker_);
        (*this).rng_ = rng;
        (*this).None_ = Type::None_();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).None_);
        (*this).Negative31 = Type::Negative31();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Negative31);
        (*this).Null = Type::Null();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Null);
        (*this).Undefined = Type::Undefined();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Undefined);
        (*this).Boolean = Type::Boolean();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Boolean);
        (*this).Unsigned30 = Type::Unsigned30();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Unsigned30);
        (*this).MinusZero = Type::MinusZero();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).MinusZero);
        (*this).NaN = Type::NaN();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NaN);
        (*this).Symbol = Type::Symbol();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Symbol);
        (*this).InternalizedString = Type::InternalizedString();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).InternalizedString);
        (*this).OtherCallable = Type::OtherCallable();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).OtherCallable);
        (*this).OtherObject = Type::OtherObject();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).OtherObject);
        (*this).OtherUndetectable = Type::OtherUndetectable();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).OtherUndetectable);
        (*this).CallableProxy = Type::CallableProxy();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).CallableProxy);
        (*this).OtherProxy = Type::OtherProxy();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).OtherProxy);
        (*this).CallableFunction = Type::CallableFunction();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).CallableFunction);
        (*this).ClassConstructor = Type::ClassConstructor();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).ClassConstructor);
        (*this).BoundFunction = Type::BoundFunction();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).BoundFunction);
        (*this).OtherInternal = Type::OtherInternal();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).OtherInternal);
        (*this).ExternalPointer = Type::ExternalPointer();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).ExternalPointer);
        (*this).Array = Type::Array();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Array);
        (*this).UnsignedBigInt63 = Type::UnsignedBigInt63();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).UnsignedBigInt63);
        (*this).OtherUnsignedBigInt64 = Type::OtherUnsignedBigInt64();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).OtherUnsignedBigInt64);
        (*this).NegativeBigInt63 = Type::NegativeBigInt63();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NegativeBigInt63);
        (*this).OtherBigInt = Type::OtherBigInt();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).OtherBigInt);
        (*this).WasmObject = Type::WasmObject();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).WasmObject);
        (*this).SandboxedPointer = Type::SandboxedPointer();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).SandboxedPointer);
        (*this).Machine = Type::Machine();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Machine);
        (*this).Hole = Type::Hole();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Hole);
        (*this).StringWrapper = Type::StringWrapper();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).StringWrapper);
        (*this).TypedArray = Type::TypedArray();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).TypedArray);
        (*this).Signed31 = Type::Signed31();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Signed31);
        (*this).Signed32 = Type::Signed32();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Signed32);
        (*this).Signed32OrMinusZero = Type::Signed32OrMinusZero();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Signed32OrMinusZero);
        (*this).Signed32OrMinusZeroOrNaN = Type::Signed32OrMinusZeroOrNaN();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Signed32OrMinusZeroOrNaN);
        (*this).Negative32 = Type::Negative32();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Negative32);
        (*this).Unsigned31 = Type::Unsigned31();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Unsigned31);
        (*this).Unsigned32 = Type::Unsigned32();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Unsigned32);
        (*this).Unsigned32OrMinusZero = Type::Unsigned32OrMinusZero();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Unsigned32OrMinusZero);
        (*this).Unsigned32OrMinusZeroOrNaN = Type::Unsigned32OrMinusZeroOrNaN();
        vector_Type::__Cr_push_back_Type_ref_168b0(
            &raw mut (*this).types,
            &raw const (*this).Unsigned32OrMinusZeroOrNaN,
        );
        (*this).Integral32 = Type::Integral32();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Integral32);
        (*this).Integral32OrMinusZero = Type::Integral32OrMinusZero();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Integral32OrMinusZero);
        (*this).Integral32OrMinusZeroOrNaN = Type::Integral32OrMinusZeroOrNaN();
        vector_Type::__Cr_push_back_Type_ref_168b0(
            &raw mut (*this).types,
            &raw const (*this).Integral32OrMinusZeroOrNaN,
        );
        (*this).PlainNumber = Type::PlainNumber();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).PlainNumber);
        (*this).OrderedNumber = Type::OrderedNumber();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).OrderedNumber);
        (*this).MinusZeroOrNaN = Type::MinusZeroOrNaN();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).MinusZeroOrNaN);
        (*this).Number = Type::Number();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Number);
        (*this).SignedBigInt64 = Type::SignedBigInt64();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).SignedBigInt64);
        (*this).UnsignedBigInt64 = Type::UnsignedBigInt64();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).UnsignedBigInt64);
        (*this).BigInt = Type::BigInt();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).BigInt);
        (*this).Numeric = Type::Numeric();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Numeric);
        (*this).String_ = Type::String_();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).String_);
        (*this).StringOrStringWrapper = Type::StringOrStringWrapper();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).StringOrStringWrapper);
        (*this).UniqueName = Type::UniqueName();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).UniqueName);
        (*this).Name = Type::Name();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Name);
        (*this).InternalizedStringOrNull = Type::InternalizedStringOrNull();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).InternalizedStringOrNull);
        (*this).BooleanOrNumber = Type::BooleanOrNumber();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).BooleanOrNumber);
        (*this).BooleanOrNullOrNumber = Type::BooleanOrNullOrNumber();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).BooleanOrNullOrNumber);
        (*this).BooleanOrNullOrUndefined = Type::BooleanOrNullOrUndefined();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).BooleanOrNullOrUndefined);
        (*this).NullOrNumber = Type::NullOrNumber();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NullOrNumber);
        (*this).NullOrUndefined = Type::NullOrUndefined();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NullOrUndefined);
        (*this).Undetectable = Type::Undetectable();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Undetectable);
        (*this).NumberOrHole = Type::NumberOrHole();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NumberOrHole);
        (*this).NumberOrOddball = Type::NumberOrOddball();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NumberOrOddball);
        (*this).NumberOrOddballOrHole = Type::NumberOrOddballOrHole();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NumberOrOddballOrHole);
        (*this).NumericOrString = Type::NumericOrString();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NumericOrString);
        (*this).NumberOrUndefined = Type::NumberOrUndefined();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NumberOrUndefined);
        (*this).NumberOrUndefinedOrHole = Type::NumberOrUndefinedOrHole();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NumberOrUndefinedOrHole);
        (*this).PlainPrimitive = Type::PlainPrimitive();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).PlainPrimitive);
        (*this).NonBigIntPrimitive = Type::NonBigIntPrimitive();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NonBigIntPrimitive);
        (*this).Primitive = Type::Primitive();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Primitive);
        (*this).OtherUndetectableOrUndefined = Type::OtherUndetectableOrUndefined();
        vector_Type::__Cr_push_back_Type_ref_168b0(
            &raw mut (*this).types,
            &raw const (*this).OtherUndetectableOrUndefined,
        );
        (*this).Proxy = Type::Proxy();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Proxy);
        (*this).ArrayOrOtherObject = Type::ArrayOrOtherObject();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).ArrayOrOtherObject);
        (*this).ArrayOrProxy = Type::ArrayOrProxy();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).ArrayOrProxy);
        (*this).StringWrapperOrOtherObject = Type::StringWrapperOrOtherObject();
        vector_Type::__Cr_push_back_Type_ref_168b0(
            &raw mut (*this).types,
            &raw const (*this).StringWrapperOrOtherObject,
        );
        (*this).Function = Type::Function();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Function);
        (*this).DetectableCallable = Type::DetectableCallable();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).DetectableCallable);
        (*this).Callable = Type::Callable();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Callable);
        (*this).NonCallable = Type::NonCallable();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NonCallable);
        (*this).NonCallableOrNull = Type::NonCallableOrNull();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NonCallableOrNull);
        (*this).DetectableObject = Type::DetectableObject();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).DetectableObject);
        (*this).DetectableReceiver = Type::DetectableReceiver();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).DetectableReceiver);
        (*this).DetectableReceiverOrNull = Type::DetectableReceiverOrNull();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).DetectableReceiverOrNull);
        (*this).Object = Type::Object();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Object);
        (*this).Receiver = Type::Receiver();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Receiver);
        (*this).ReceiverOrUndefined = Type::ReceiverOrUndefined();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).ReceiverOrUndefined);
        (*this).ReceiverOrNull = Type::ReceiverOrNull();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).ReceiverOrNull);
        (*this).ReceiverOrNullOrUndefined = Type::ReceiverOrNullOrUndefined();
        vector_Type::__Cr_push_back_Type_ref_168b0(
            &raw mut (*this).types,
            &raw const (*this).ReceiverOrNullOrUndefined,
        );
        (*this).SymbolOrReceiver = Type::SymbolOrReceiver();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).SymbolOrReceiver);
        (*this).StringOrReceiver = Type::StringOrReceiver();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).StringOrReceiver);
        (*this).Unique = Type::Unique();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Unique);
        (*this).Internal = Type::Internal();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Internal);
        (*this).NonInternal = Type::NonInternal();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NonInternal);
        (*this).NonBigInt = Type::NonBigInt();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NonBigInt);
        (*this).NonNumber = Type::NonNumber();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).NonNumber);
        (*this).StringOrOddball = Type::StringOrOddball();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).StringOrOddball);
        (*this).Any = Type::Any();
        vector_Type::__Cr_push_back_Type_ref_168b0(&raw mut (*this).types, &raw const (*this).Any);
        if !PersistentHandlesScope::IsActive(isolate) {
            optional_PersistentHandlesScope::emplace_Isolate_ptr_ref_0(
                &raw mut (*this).persistent_scope_,
                &raw mut isolate,
            );
        }
        (*this).SignedSmall = Type::SignedSmall();
        (*this).UnsignedSmall = Type::UnsignedSmall();
        let object_map = DirectHandle_Map::new_Map(Self::CanonicalHandle_Map(
            this,
            Factory::NewContextfulMapForCurrentContext(
                Isolate::factory(isolate),
                instance_types::JS_OBJECT_TYPE,
                JSObject::kHeaderSize,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ),
        ));
        let smi = Self::CanonicalHandle_Smi(this, Smi::FromInt(666));
        let boxed_smi = Self::CanonicalHandle_HeapNumber(
            this,
            FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 666.0),
        );
        let signed32 = Self::CanonicalHandle_HeapNumber(
            this,
            FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 1073741824.0),
        );
        let float1 = Self::CanonicalHandle_HeapNumber(
            this,
            FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 1.53),
        );
        let float2 = Self::CanonicalHandle_HeapNumber(
            this,
            FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 0.53),
        );
        // float3 is identical to float1 in order to test that OtherNumberConstant
        // types are equal by double value and not by handle pointer value.
        let float3 = Self::CanonicalHandle_HeapNumber(
            this,
            FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 1.53),
        );
        let object1 = Self::CanonicalHandle_JSObject(
            this,
            Factory::NewJSObjectFromMap(
                Isolate::factory(isolate),
                object_map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
        );
        let object2 = Self::CanonicalHandle_JSObject(
            this,
            Factory::NewJSObjectFromMap(
                Isolate::factory(isolate),
                object_map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
        );
        let array = Self::CanonicalHandle_JSArray(
            this,
            Factory::NewJSArray(Isolate::factory(isolate), 20, TERMINAL_FAST_ELEMENTS_KIND, allocation_type::kYoung),
        );
        let uninitialized = Handle_Hole::new_UninitializedHole(FactoryBase_Factory::uninitialized_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let undefined = Handle_Oddball::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        let nan = FactoryBase_Factory::nan_value(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        let the_hole_value = Handle_Hole::new_TheHole(FactoryBase_Factory::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        (*this).SmiConstant = Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
            Self::js_heap_broker(this),
            Handle_Object::new_Smi(smi),
            zone,
        );
        (*this).Signed32Constant = Type::Constant(HeapNumber::value(signed32.op_arrow().op_arrow()), zone);
        (*this).ObjectConstant1 = Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
            Self::js_heap_broker(this),
            Handle_Object::new_JSObject(object1),
            zone,
        );
        (*this).ObjectConstant2 = Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
            Self::js_heap_broker(this),
            Handle_Object::new_JSObject(object2),
            zone,
        );
        (*this).ArrayConstant = Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
            Self::js_heap_broker(this),
            Handle_Object::new_JSArray(array),
            zone,
        );
        (*this).UninitializedConstant = Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
            Self::js_heap_broker(this),
            Handle_Object::new_Hole(uninitialized),
            zone,
        );
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_Smi(smi));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_HeapNumber(boxed_smi));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_HeapNumber(signed32));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_JSObject(object1));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_JSObject(object2));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_JSArray(array));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_Hole(uninitialized));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_Oddball(undefined));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_HeapNumber(nan));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_Hole(the_hole_value));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_HeapNumber(float1));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_HeapNumber(float2));
        vector_Handle_Object::push_back(&raw mut (*this).values, &mut Handle_Object::new_HeapNumber(float3));
        vector_Handle_Object::push_back(
            &raw mut (*this).values,
            &mut Handle_Object::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        );
        vector_Handle_Object::push_back(
            &raw mut (*this).values,
            &mut Handle_Object::new_String_(Self::CanonicalHandle_String_(
                this,
                Factory::NewStringFromStaticChars_46(
                    Isolate::factory(isolate),
                    c"I'm a little string value, short and stout...".as_ptr() as *const [i8; 46],
                    allocation_type::kYoung,
                ),
            )),
        );
        vector_Handle_Object::push_back(
            &raw mut (*this).values,
            &mut Handle_Object::new_String_(Self::CanonicalHandle_String_(
                this,
                Factory::NewStringFromStaticChars_53(
                    Isolate::factory(isolate),
                    c"Ask not for whom the typer types; it types for thee.".as_ptr() as *const [i8; 53],
                    allocation_type::kYoung,
                ),
            )),
        );
        for obj in rt::values(
            vector_Handle_Object::begin(&raw mut (*this).values).__i_,
            vector_Handle_Object::end(&raw mut (*this).values).__i_,
        ) {
            vector_Type::__Cr_push_back_Type_ref_f3aa6(
                &raw mut (*this).types,
                &mut Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(Self::js_heap_broker(this), obj, zone),
            );
        }
        DirectHandleVector_Object::push_back(
            &raw mut (*this).integers,
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                -f64::INFINITY,
            )),
        );
        DirectHandleVector_Object::push_back(
            &raw mut (*this).integers,
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                f64::INFINITY,
            )),
        );
        DirectHandleVector_Object::push_back(
            &raw mut (*this).integers,
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                RandomNumberGenerator::NextInt_i32((*this).rng_, 10).wrapping_neg() as f64,
            )),
        );
        DirectHandleVector_Object::push_back(
            &raw mut (*this).integers,
            DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                RandomNumberGenerator::NextInt_i32((*this).rng_, 10) as f64,
            )),
        );
        for _ in 0..10i32 {
            let mut x = RandomNumberGenerator::NextInt((*this).rng_) as f64;
            DirectHandleVector_Object::push_back(
                &raw mut (*this).integers,
                DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    x,
                )),
            );
            x *= RandomNumberGenerator::NextInt((*this).rng_) as f64;
            if !IsMinusZero(x) {
                DirectHandleVector_Object::push_back(
                    &raw mut (*this).integers,
                    DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        x,
                    )),
                );
            }
        }
        (*this).Integer = Type::Range_f64(-f64::INFINITY, f64::INFINITY, zone);
        for _ in 0..30i32 {
            vector_Type::__Cr_push_back_Type_ref_f3aa6(&raw mut (*this).types, &mut Self::Fuzz(this, 4));
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if optional_PersistentHandlesScope::to_bool(&raw const (*this).persistent_scope_) {
            &mut rt::scoped(PersistentHandlesScope::Detach(optional_PersistentHandlesScope::op_arrow(
                &raw mut (*this).persistent_scope_,
            )))
            .0 as *mut unique_ptr_PersistentHandles;
        }
        optional_PersistentHandlesScope::dtor(&raw mut (*this).persistent_scope_);
        JSHeapBrokerScopeForTesting::dtor(&raw mut (*this).js_heap_broker_scope_);
        JSHeapBroker::dtor(&raw mut (*this).js_heap_broker_);
        DirectHandleVector_Object::dtor(&raw mut (*this).integers);
        vector_Handle_Object::dtor(&raw mut (*this).values);
        vector_Type::dtor(&raw mut (*this).types);
    }

    #[inline]
    pub unsafe fn Constant(this: *mut Self, value: f64) -> Type { Type::Constant(value, (*this).zone_) }

    #[inline]
    pub unsafe fn Constant_Handle_Object(this: *mut Self, value: Handle_Object) -> Type {
        Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(Self::js_heap_broker(this), value, (*this).zone_)
    }

    #[inline]
    pub unsafe fn Range(this: *mut Self, min: f64, max: f64) -> Type { Type::Range_f64(min, max, (*this).zone_) }

    #[inline]
    pub unsafe fn Union(this: *mut Self, t1: Type, t2: Type) -> Type { Type::Union(t1, t2, (*this).zone_) }

    #[inline]
    pub unsafe fn Intersect(this: *mut Self, t1: Type, t2: Type) -> Type { Type::Intersect(t1, t2, (*this).zone_) }

    #[inline]
    pub unsafe fn Fuzz(this: *mut Self, depth: i32) -> Type {
        match RandomNumberGenerator::NextInt_i32((*this).rng_, if depth == 0 { 3 } else { 20 }) {
            0 => {
                let n: i32 = 1i32
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1);
                // Pick a bunch of named bitsets and return their intersection.
                let mut result = Type::Any();
                let mut i: i32 = 0;
                let m: i32 = 1i32.wrapping_add(RandomNumberGenerator::NextInt_i32((*this).rng_, 3));
                'outer: while i < m {
                    'next: {
                        let mut j = RandomNumberGenerator::NextInt_i32((*this).rng_, n);
                        let is_1 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_1 {
                            let tmp = Type::Intersect(result, Type::None_(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_2 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_2 {
                            let tmp = Type::Intersect(result, Type::Negative31(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_3 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_3 {
                            let tmp = Type::Intersect(result, Type::Null(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_4 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_4 {
                            let tmp = Type::Intersect(result, Type::Undefined(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_5 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_5 {
                            let tmp = Type::Intersect(result, Type::Boolean(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_6 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_6 {
                            let tmp = Type::Intersect(result, Type::Unsigned30(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_7 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_7 {
                            let tmp = Type::Intersect(result, Type::MinusZero(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_8 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_8 {
                            let tmp = Type::Intersect(result, Type::NaN(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_9 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_9 {
                            let tmp = Type::Intersect(result, Type::Symbol(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_10 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_10 {
                            let tmp = Type::Intersect(result, Type::InternalizedString(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_11 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_11 {
                            let tmp = Type::Intersect(result, Type::OtherCallable(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_12 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_12 {
                            let tmp = Type::Intersect(result, Type::OtherObject(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_13 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_13 {
                            let tmp = Type::Intersect(result, Type::OtherUndetectable(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_14 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_14 {
                            let tmp = Type::Intersect(result, Type::CallableProxy(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_15 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_15 {
                            let tmp = Type::Intersect(result, Type::OtherProxy(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_16 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_16 {
                            let tmp = Type::Intersect(result, Type::CallableFunction(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_17 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_17 {
                            let tmp = Type::Intersect(result, Type::ClassConstructor(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_18 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_18 {
                            let tmp = Type::Intersect(result, Type::BoundFunction(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_19 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_19 {
                            let tmp = Type::Intersect(result, Type::OtherInternal(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_20 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_20 {
                            let tmp = Type::Intersect(result, Type::ExternalPointer(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_21 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_21 {
                            let tmp = Type::Intersect(result, Type::Array(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_22 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_22 {
                            let tmp = Type::Intersect(result, Type::UnsignedBigInt63(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_23 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_23 {
                            let tmp = Type::Intersect(result, Type::OtherUnsignedBigInt64(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_24 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_24 {
                            let tmp = Type::Intersect(result, Type::NegativeBigInt63(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_25 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_25 {
                            let tmp = Type::Intersect(result, Type::OtherBigInt(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_26 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_26 {
                            let tmp = Type::Intersect(result, Type::WasmObject(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_27 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_27 {
                            let tmp = Type::Intersect(result, Type::SandboxedPointer(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_28 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_28 {
                            let tmp = Type::Intersect(result, Type::Machine(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_29 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_29 {
                            let tmp = Type::Intersect(result, Type::Hole(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_30 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_30 {
                            let tmp = Type::Intersect(result, Type::StringWrapper(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_31 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_31 {
                            let tmp = Type::Intersect(result, Type::TypedArray(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_32 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_32 {
                            let tmp = Type::Intersect(result, Type::Signed31(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_33 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_33 {
                            let tmp = Type::Intersect(result, Type::Signed32(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_34 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_34 {
                            let tmp = Type::Intersect(result, Type::Signed32OrMinusZero(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_35 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_35 {
                            let tmp = Type::Intersect(result, Type::Signed32OrMinusZeroOrNaN(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_36 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_36 {
                            let tmp = Type::Intersect(result, Type::Negative32(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_37 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_37 {
                            let tmp = Type::Intersect(result, Type::Unsigned31(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_38 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_38 {
                            let tmp = Type::Intersect(result, Type::Unsigned32(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_39 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_39 {
                            let tmp = Type::Intersect(result, Type::Unsigned32OrMinusZero(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_40 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_40 {
                            let tmp = Type::Intersect(result, Type::Unsigned32OrMinusZeroOrNaN(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_41 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_41 {
                            let tmp = Type::Intersect(result, Type::Integral32(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_42 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_42 {
                            let tmp = Type::Intersect(result, Type::Integral32OrMinusZero(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_43 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_43 {
                            let tmp = Type::Intersect(result, Type::Integral32OrMinusZeroOrNaN(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_44 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_44 {
                            let tmp = Type::Intersect(result, Type::PlainNumber(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_45 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_45 {
                            let tmp = Type::Intersect(result, Type::OrderedNumber(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_46 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_46 {
                            let tmp = Type::Intersect(result, Type::MinusZeroOrNaN(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_47 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_47 {
                            let tmp = Type::Intersect(result, Type::Number(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_48 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_48 {
                            let tmp = Type::Intersect(result, Type::SignedBigInt64(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_49 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_49 {
                            let tmp = Type::Intersect(result, Type::UnsignedBigInt64(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_50 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_50 {
                            let tmp = Type::Intersect(result, Type::BigInt(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_51 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_51 {
                            let tmp = Type::Intersect(result, Type::Numeric(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_52 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_52 {
                            let tmp = Type::Intersect(result, Type::String_(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_53 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_53 {
                            let tmp = Type::Intersect(result, Type::StringOrStringWrapper(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_54 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_54 {
                            let tmp = Type::Intersect(result, Type::UniqueName(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_55 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_55 {
                            let tmp = Type::Intersect(result, Type::Name(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_56 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_56 {
                            let tmp = Type::Intersect(result, Type::InternalizedStringOrNull(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_57 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_57 {
                            let tmp = Type::Intersect(result, Type::BooleanOrNumber(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_58 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_58 {
                            let tmp = Type::Intersect(result, Type::BooleanOrNullOrNumber(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_59 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_59 {
                            let tmp = Type::Intersect(result, Type::BooleanOrNullOrUndefined(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_60 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_60 {
                            let tmp = Type::Intersect(result, Type::NullOrNumber(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_61 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_61 {
                            let tmp = Type::Intersect(result, Type::NullOrUndefined(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_62 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_62 {
                            let tmp = Type::Intersect(result, Type::Undetectable(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_63 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_63 {
                            let tmp = Type::Intersect(result, Type::NumberOrHole(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_64 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_64 {
                            let tmp = Type::Intersect(result, Type::NumberOrOddball(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_65 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_65 {
                            let tmp = Type::Intersect(result, Type::NumberOrOddballOrHole(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_66 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_66 {
                            let tmp = Type::Intersect(result, Type::NumericOrString(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_67 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_67 {
                            let tmp = Type::Intersect(result, Type::NumberOrUndefined(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_68 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_68 {
                            let tmp = Type::Intersect(result, Type::NumberOrUndefinedOrHole(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_69 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_69 {
                            let tmp = Type::Intersect(result, Type::PlainPrimitive(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_70 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_70 {
                            let tmp = Type::Intersect(result, Type::NonBigIntPrimitive(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_71 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_71 {
                            let tmp = Type::Intersect(result, Type::Primitive(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_72 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_72 {
                            let tmp = Type::Intersect(result, Type::OtherUndetectableOrUndefined(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_73 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_73 {
                            let tmp = Type::Intersect(result, Type::Proxy(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_74 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_74 {
                            let tmp = Type::Intersect(result, Type::ArrayOrOtherObject(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_75 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_75 {
                            let tmp = Type::Intersect(result, Type::ArrayOrProxy(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_76 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_76 {
                            let tmp = Type::Intersect(result, Type::StringWrapperOrOtherObject(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_77 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_77 {
                            let tmp = Type::Intersect(result, Type::Function(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_78 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_78 {
                            let tmp = Type::Intersect(result, Type::DetectableCallable(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_79 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_79 {
                            let tmp = Type::Intersect(result, Type::Callable(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_80 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_80 {
                            let tmp = Type::Intersect(result, Type::NonCallable(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_81 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_81 {
                            let tmp = Type::Intersect(result, Type::NonCallableOrNull(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_82 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_82 {
                            let tmp = Type::Intersect(result, Type::DetectableObject(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_83 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_83 {
                            let tmp = Type::Intersect(result, Type::DetectableReceiver(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_84 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_84 {
                            let tmp = Type::Intersect(result, Type::DetectableReceiverOrNull(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_85 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_85 {
                            let tmp = Type::Intersect(result, Type::Object(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_86 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_86 {
                            let tmp = Type::Intersect(result, Type::Receiver(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_87 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_87 {
                            let tmp = Type::Intersect(result, Type::ReceiverOrUndefined(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_88 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_88 {
                            let tmp = Type::Intersect(result, Type::ReceiverOrNull(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_89 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_89 {
                            let tmp = Type::Intersect(result, Type::ReceiverOrNullOrUndefined(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_90 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_90 {
                            let tmp = Type::Intersect(result, Type::SymbolOrReceiver(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_91 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_91 {
                            let tmp = Type::Intersect(result, Type::StringOrReceiver(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_92 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_92 {
                            let tmp = Type::Intersect(result, Type::Unique(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_93 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_93 {
                            let tmp = Type::Intersect(result, Type::Internal(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_94 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_94 {
                            let tmp = Type::Intersect(result, Type::NonInternal(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_95 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_95 {
                            let tmp = Type::Intersect(result, Type::NonBigInt(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_96 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_96 {
                            let tmp = Type::Intersect(result, Type::NonNumber(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_97 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_97 {
                            let tmp = Type::Intersect(result, Type::StringOrOddball(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_98 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_98 {
                            let tmp = Type::Intersect(result, Type::Any(), (*this).zone_);
                            if Type::Is(&raw const tmp, Type::None_()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
                result
            }
            1 => {
                let mut i = RandomNumberGenerator::NextInt_i32(
                    (*this).rng_,
                    vector_Handle_Object::size(&raw const (*this).values) as i32,
                );
                if IsHeapNumber((*vector_Handle_Object::op_index(&raw mut (*this).values, i as usize)).op_deref()) {
                    return Type::Constant(
                        HeapNumber::value(
                            Cast_HeapNumber_Object_Tagged(
                                (*vector_Handle_Object::op_index(&raw mut (*this).values, i as usize)).op_deref(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                        (*this).zone_,
                    );
                }
                Type::Constant_JSHeapBroker_ptr_Handle_Object_Zone_ptr(
                    Self::js_heap_broker(this),
                    *vector_Handle_Object::op_index(&raw mut (*this).values, i as usize),
                    (*this).zone_,
                )
            }
            2 => {
                let mut i = RandomNumberGenerator::NextInt_i32(
                    (*this).rng_,
                    DirectHandleVector_Object::size(&raw const (*this).integers) as i32,
                );
                let mut j = RandomNumberGenerator::NextInt_i32(
                    (*this).rng_,
                    DirectHandleVector_Object::size(&raw const (*this).integers) as i32,
                );
                let mut min = Object::NumberValue_Tagged_Object(
                    (*DirectHandleVector_Object::op_index(&raw mut (*this).integers, i as usize)).op_deref(),
                );
                let mut max = Object::NumberValue_Tagged_Object(
                    (*DirectHandleVector_Object::op_index(&raw mut (*this).integers, j as usize)).op_deref(),
                );
                if min > max {
                    swap_f64(&raw mut min, &raw mut max);
                }
                Type::Range_f64(min, max, (*this).zone_)
            }
            _ => {
                let n = RandomNumberGenerator::NextInt_i32((*this).rng_, 10);
                let mut type_ = (*this).None_;
                for _ in 0..n {
                    let operand = Self::Fuzz(this, depth.wrapping_sub(1));
                    type_ = Type::Union(type_, operand, (*this).zone_);
                }
                type_
            }
        }
    }

    #[inline]
    pub unsafe fn js_heap_broker(this: *mut Self) -> *mut JSHeapBroker { &raw mut (*this).js_heap_broker_ }

    #[inline]
    pub unsafe fn CanonicalHandle_HeapNumber_Tagged_HeapNumber(
        this: *mut Self,
        object: Tagged_HeapNumber,
    ) -> Handle_HeapNumber {
        JSHeapBroker::CanonicalPersistentHandle_HeapNumber_Tagged_HeapNumber(&raw mut (*this).js_heap_broker_, object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_InternalizedString_Tagged_InternalizedString(
        this: *mut Self,
        object: Tagged_InternalizedString,
    ) -> Handle_InternalizedString {
        JSHeapBroker::CanonicalPersistentHandle_InternalizedString(&raw mut (*this).js_heap_broker_, object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_JSArray_Tagged_JSArray(this: *mut Self, object: Tagged_JSArray) -> Handle_JSArray {
        JSHeapBroker::CanonicalPersistentHandle_JSArray(&raw mut (*this).js_heap_broker_, object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_JSObject_Tagged_JSObject(
        this: *mut Self,
        object: Tagged_JSObject,
    ) -> Handle_JSObject {
        JSHeapBroker::CanonicalPersistentHandle_JSObject_Tagged_JSObject(&raw mut (*this).js_heap_broker_, object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_Map_Tagged_Map(this: *mut Self, object: Tagged_Map) -> Handle_Map {
        JSHeapBroker::CanonicalPersistentHandle_Map(&raw mut (*this).js_heap_broker_, object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_Smi(this: *mut Self, object: Tagged_Smi) -> Handle_Smi {
        JSHeapBroker::CanonicalPersistentHandle_Smi(&raw mut (*this).js_heap_broker_, object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_String__Tagged_String_(this: *mut Self, object: Tagged_String_) -> Handle_String_ {
        JSHeapBroker::CanonicalPersistentHandle_String__Tagged_String_(&raw mut (*this).js_heap_broker_, object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_HeapNumber(this: *mut Self, handle: Handle_HeapNumber) -> Handle_HeapNumber {
        Self::CanonicalHandle_HeapNumber_Tagged_HeapNumber(this, handle.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalHandle_InternalizedString(
        this: *mut Self,
        handle: Handle_InternalizedString,
    ) -> Handle_InternalizedString {
        Self::CanonicalHandle_InternalizedString_Tagged_InternalizedString(this, handle.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalHandle_JSArray(this: *mut Self, handle: Handle_JSArray) -> Handle_JSArray {
        Self::CanonicalHandle_JSArray_Tagged_JSArray(this, handle.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalHandle_JSObject(this: *mut Self, handle: Handle_JSObject) -> Handle_JSObject {
        Self::CanonicalHandle_JSObject_Tagged_JSObject(this, handle.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalHandle_Map(this: *mut Self, handle: Handle_Map) -> Handle_Map {
        Self::CanonicalHandle_Map_Tagged_Map(this, handle.op_deref())
    }

    #[inline]
    pub unsafe fn CanonicalHandle_String_(this: *mut Self, handle: Handle_String_) -> Handle_String_ {
        Self::CanonicalHandle_String__Tagged_String_(this, handle.op_deref())
    }
}
