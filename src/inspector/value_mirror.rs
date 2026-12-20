// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/value-mirror.cc, src/inspector/value-mirror.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    DeepSerializedValue_TypeEnum_Object, EntryPreview, EntryPreview_EntryPreviewBuilder_0,
    EntryPreview_EntryPreviewBuilder_2, ObjectPreview, ObjectPreview_ObjectPreviewBuilder_0,
    ObjectPreview_ObjectPreviewBuilder_14, ObjectPreview_ObjectPreviewBuilder_2, ObjectPreview_ObjectPreviewBuilder_6,
    PropertyPreview, PropertyPreview_PropertyPreviewBuilder_0, PropertyPreview_PropertyPreviewBuilder_2,
    PropertyPreview_PropertyPreviewBuilder_6, PropertyPreview_TypeEnum_Accessor, RemoteObject,
    RemoteObject_RemoteObjectBuilder_0, RemoteObject_RemoteObjectBuilder_2, RemoteObject_SubtypeEnum_Array,
    RemoteObject_SubtypeEnum_Arraybuffer, RemoteObject_SubtypeEnum_Dataview, RemoteObject_SubtypeEnum_Date,
    RemoteObject_SubtypeEnum_Deferredmodule, RemoteObject_SubtypeEnum_Error, RemoteObject_SubtypeEnum_Generator,
    RemoteObject_SubtypeEnum_Iterator_, RemoteObject_SubtypeEnum_Map, RemoteObject_SubtypeEnum_Null,
    RemoteObject_SubtypeEnum_Promise, RemoteObject_SubtypeEnum_Proxy, RemoteObject_SubtypeEnum_Regexp,
    RemoteObject_SubtypeEnum_Set, RemoteObject_SubtypeEnum_Typedarray, RemoteObject_SubtypeEnum_Wasmvalue,
    RemoteObject_SubtypeEnum_Weakmap, RemoteObject_SubtypeEnum_Weakset, RemoteObject_SubtypeEnum_Webassemblymemory,
    RemoteObject_TypeEnum_Bigint, RemoteObject_TypeEnum_Boolean, RemoteObject_TypeEnum_Function,
    RemoteObject_TypeEnum_Number, RemoteObject_TypeEnum_Object, RemoteObject_TypeEnum_String_,
    RemoteObject_TypeEnum_Symbol, RemoteObject_TypeEnum_Undefined,
};
use crate::include::v8_array_buffer::{ArrayBufferBase, ArrayBufferView};
use crate::include::v8_container::{Array, Map, Set};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_inspector::{
    StringBuffer, StringBuffer_vtable, StringView, V8InspectorClient, V8InspectorClient_vtable,
};
use crate::include::v8_isolate::{Isolate, Isolate_DisallowJavascriptExecutionScope};
use crate::include::v8_local_handle::{
    HandleScope, LocalVector_Value, Local_AccessorPair, Local_Array, Local_ArrayBuffer, Local_ArrayBufferBase,
    Local_BigInt, Local_Boolean, Local_Context, Local_Data, Local_DataView, Local_Date, Local_Function,
    Local_GeneratorObject, Local_Int32, Local_Map, Local_Name, Local_Number, Local_Object, Local_Primitive,
    Local_Promise, Local_Proxy, Local_RegExp, Local_Set, Local_SharedArrayBuffer, Local_StringObject, Local_String_,
    Local_Symbol, Local_TypedArray, Local_Uint32, Local_Value, Local_WasmMemoryObject, Local_WasmValueObject,
    MaybeLocal_Array, MaybeLocal_Function, MaybeLocal_Set, MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_dacc5,
    v8_MaybeLocal_Script_4e315,
};
use crate::include::v8_maybe::{Maybe_PropertyAttribute, Maybe_PropertyDescriptor, Maybe_bool};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::{DontDelete, DontEnum, Object, PropertyAttribute, ReadOnly, side_effect_type};
use crate::include::v8_persistent_handle::{Global_Value, PersistentBase_Value};
use crate::include::v8_primitive::{Boolean, Int32, Number, String_, Symbol, True, Uint32};
use crate::include::v8_primitive_object::StringObject;
use crate::include::v8_promise::Promise;
use crate::include::v8_proxy::Proxy;
use crate::include::v8_regexp::RegExp;
use crate::include::v8_script::UnboundScript;
use crate::include::v8_template::constructor_behavior;
use crate::include::v8_typed_array::TypedArray;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmMemoryObject;
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::api::api::Function_kLineOffsetNotFound;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::macros::bit_cast_isize_f64;
use crate::src::copies::lib::__algorithm::find::find_1e5c;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_String16_ptr_ref;
use crate::src::copies::lib::__math::traits::signbit_void_f64;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_RemoteObject_46b3c, make_unique_8418, make_unique_BigIntMirror_6ac0,
    make_unique_FunctionMirror_9006, make_unique_NumberMirror_49b6, make_unique_ObjectMirror_2d9c,
    make_unique_ObjectMirror_31e7, make_unique_ObjectMirror_3207, make_unique_ObjectMirror_3750,
    make_unique_ObjectMirror_599e, make_unique_ObjectMirror_67bf, make_unique_ObjectMirror_7c43,
    make_unique_ObjectMirror_8d75, make_unique_ObjectMirror_9790, make_unique_ObjectMirror_97d2,
    make_unique_ObjectMirror_a08b, make_unique_ObjectMirror_af6f, make_unique_ObjectMirror_c362,
    make_unique_ObjectMirror_c9d9, make_unique_ObjectMirror_ca7c, make_unique_ObjectMirror_de1f,
    make_unique_ObjectMirror_e76d, make_unique_ObjectMirror_e788, make_unique_ObjectMirror_ea9b,
    make_unique_ObjectMirror_f607, make_unique_SymbolMirror_f3ad, make_unique_fe31,
    make_unique_vector_unique_ptr_EntryPreview_0, unique_ptr_1129, unique_ptr_DictionaryValue,
    unique_ptr_FundamentalValue, unique_ptr_ListValue, unique_ptr_LocationMirror, unique_ptr_ObjectMirror,
    unique_ptr_ObjectPreview, unique_ptr_PropertyPreview, unique_ptr_StringBuffer, unique_ptr_StringValue,
    unique_ptr_Value, unique_ptr_ValueMirror, unique_ptr_vector_unique_ptr_EntryPreview,
};
use crate::src::copies::lib::__optional::optional::{__optional_storage_base_String16, optional_String16};
use crate::src::copies::lib::__vector::vector::{
    vector_EntryMirror, vector_InternalPropertyMirror, vector_PrivatePropertyMirror, vector_PropertyMirror,
    vector_String16, vector_unique_ptr_EntryPreview, vector_unique_ptr_PropertyPreview,
};
use crate::src::debug::debug_interface::{
    AccessorPair, GeneratorObject, GetBigIntDescription, GetDateDescription, GetFunctionDescription, GetInspector,
    GetPrivateMembers, IsBuiltinOrApiFunction_Local_Function, PropertyDescriptor, PropertyIterator, Script,
    SideEffectCheckScope, WasmValueObject, private_member_filter,
};
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::src::debug::interface_types::Location;
use crate::src::inspector::inspected_context::{InspectedContext, V8InternalValueType, v8_internal_value_type};
use crate::src::inspector::string_16::{String16, String16Builder, op_add};
use crate::src::inspector::string_util::{
    toProtocolString, toProtocolStringTruncated, toProtocolStringWithTypeCheck, toString16, toV8String,
};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapOptions, wrap_mode};
use crate::src::inspector::v8_deep_serializer::V8DeepSerializer;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_serialization_duplicate_tracker::{ProtocolValueBudget, V8SerializationDuplicateTracker};
use crate::src::inspector::v8_value_utils::createDataProperty;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;

pub unsafe fn objectTooLargeError(ret: *mut DispatchResponse) {
    {
        rt::temp!(t_1, string);
        string::ctor_0(t_1.p(), c"Object is too large to be returned by value".as_ptr(), rt::zeroed!(allocator_i8));
        DispatchResponse::ServerError(ret, t_1.live());
    }
}

pub unsafe fn arrayToProtocolValueImpl(
    ret: *mut DispatchResponse,
    context: Local_Context,
    array: Local_Array,
    maxDepth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr_ListValue,
) {
    let isolate = Isolate::GetCurrent();
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut inspectorArray = ListValue::create();
    let _inspectorArray = rt::guard(&raw mut inspectorArray);
    let length = Array::Length(Local_Array::op_arrow(&raw const array));
    if length > kMaxArrayLength {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"Array length exceeds maximum limit".as_ptr(), rt::zeroed!(allocator_i8));
            DispatchResponse::ServerError(ret, t_1.live());
        }
        return;
    }
    // Take all the elements from the budget upfront, so that we fail early
    // (before serializing any of the elements) if they don't fit.
    if !ProtocolValueBudget::takeValues(budget, length) {
        objectTooLargeError(ret);
        return;
    }
    ListValue::reserve(inspectorArray.op_arrow(), length as usize);
    for i in 0..length {
        let _loopHandles = rt::scoped(HandleScope::new(isolate));
        let mut value = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get(Local_Array::op_arrow(&raw const array) as *mut Object, context, i),
            &raw mut value,
        ) {
            DispatchResponse::InternalError(ret);
            return;
        }
        let mut element = unique_ptr_Value::new_default_delete_Value_0();
        let _element = rt::guard(&raw mut element);
        toProtocolValueImpl(ret, context, value, maxDepth.wrapping_sub(1), budget, &raw mut element);
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            _response.forget();
            return;
        }
        ListValue::pushValue(inspectorArray.op_arrow(), unique_ptr_Value::new(&raw mut element));
    }
    unique_ptr_ListValue::op_assign(result, &raw mut inspectorArray);
    DispatchResponse::Success(ret);
}

pub unsafe fn objectToProtocolValueImpl(
    ret: *mut DispatchResponse,
    context: Local_Context,
    object: Local_Object,
    maxDepth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr_DictionaryValue,
) {
    let isolate = Isolate::GetCurrent();
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut jsonObject = DictionaryValue::create();
    let _jsonObject = rt::guard(&raw mut jsonObject);
    let mut propertyNames = Local_Array::new();
    if !MaybeLocal_Array::ToLocal_Array(
        &Object::GetOwnPropertyNames(Local_Object::op_arrow(&raw const object), context),
        &raw mut propertyNames,
    ) {
        DispatchResponse::InternalError(ret);
        return;
    }
    let length = Array::Length(Local_Array::op_arrow(&raw const propertyNames));
    if !ProtocolValueBudget::takeValues(budget, length) {
        objectTooLargeError(ret);
        return;
    }
    for i in 0..length {
        let _loopHandles = rt::scoped(HandleScope::new(isolate));
        let mut name = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get(Local_Array::op_arrow(&raw const propertyNames) as *mut Object, context, i),
            &raw mut name,
        ) {
            DispatchResponse::InternalError(ret);
            return;
        }
        if Value::IsString(Local_Value::op_arrow(&raw const name)) {
            let hasRealNamedProperty = Object::HasRealNamedProperty(
                Local_Object::op_arrow(&raw const object),
                context,
                Local_Name::new_String_(name.As_String_()),
            );
            // Don't access properties with interceptors.
            if hasRealNamedProperty.IsNothing() {
                DispatchResponse::InternalError(ret);
                return;
            }
            if !Maybe_bool::FromJust_const(&raw const hasRealNamedProperty) {
                continue;
            }
        }
        let mut propertyName = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(
            &Value::ToString(Local_Value::op_arrow(&raw const name), context),
            &raw mut propertyName,
        ) {
            DispatchResponse::InternalError(ret);
            return;
        }
        let mut property = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(Local_Object::op_arrow(&raw const object), context, name),
            &raw mut property,
        ) {
            DispatchResponse::InternalError(ret);
            return;
        }
        if Value::IsUndefined(Local_Value::op_arrow(&raw const property)) {
            continue;
        }
        if !ProtocolValueBudget::takeCharacters(budget, propertyName) {
            objectTooLargeError(ret);
            return;
        }
        let mut propertyValue = unique_ptr_Value::new_default_delete_Value_0();
        let _propertyValue = rt::guard(&raw mut propertyValue);
        toProtocolValueImpl(ret, context, property, maxDepth.wrapping_sub(1), budget, &raw mut propertyValue);
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            _response.forget();
            return;
        }
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setValue(
                jsonObject.op_arrow(),
                {
                    toProtocolString(t_1.p(), Isolate::GetCurrent(), propertyName);
                    t_1.live()
                },
                unique_ptr_Value::new(&raw mut propertyValue),
            );
        }
    }
    unique_ptr_DictionaryValue::op_assign(result, &raw mut jsonObject);
    DispatchResponse::Success(ret);
}

pub unsafe fn toProtocolValue(doubleValue: f64) -> unique_ptr_FundamentalValue {
    if doubleValue >= i32::MIN as f64
        && doubleValue <= i32::MAX as f64
        && bit_cast_isize_f64(&raw const doubleValue) != bit_cast_isize_f64(&-0.0)
    {
        let intValue: i32 = rt::f64_to_i32(doubleValue);
        if intValue as f64 == doubleValue {
            return FundamentalValue::create_i32(intValue);
        }
    }
    FundamentalValue::create(doubleValue)
}

pub unsafe fn toProtocolValueImpl(
    ret: *mut DispatchResponse,
    context: Local_Context,
    value: Local_Value,
    maxDepth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr_Value,
) {
    if maxDepth <= 0 {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"Object reference chain is too long".as_ptr(), rt::zeroed!(allocator_i8));
            DispatchResponse::ServerError(ret, t_1.live());
        }
        return;
    }
    if Value::IsNull(Local_Value::op_arrow(&raw const value))
        || Value::IsUndefined(Local_Value::op_arrow(&raw const value))
    {
        unique_ptr_Value::op_assign(
            result,
            &mut rt::scoped(crate::gen_::src::inspector::protocol::Protocol::Value::null()).0,
        );
        DispatchResponse::Success(ret);
        return;
    }
    if Value::IsBoolean(Local_Value::op_arrow(&raw const value)) {
        unique_ptr_Value::op_assign_FundamentalValue_fb3f(
            result,
            &mut rt::scoped(FundamentalValue::create_bool(Boolean::Value(Local_Boolean::op_arrow(
                &value.As_Boolean(),
            ))))
            .0,
        );
        DispatchResponse::Success(ret);
        return;
    }
    if Value::IsNumber(Local_Value::op_arrow(&raw const value)) {
        let doubleValue = Number::Value(Local_Number::op_arrow(&value.As_Number()));
        unique_ptr_Value::op_assign_FundamentalValue_fb3f(result, &mut rt::scoped(toProtocolValue(doubleValue)).0);
        DispatchResponse::Success(ret);
        return;
    }
    if Value::IsString(Local_Value::op_arrow(&raw const value)) {
        let string: Local_String_ = value.As_String_();
        if !ProtocolValueBudget::takeCharacters(budget, string) {
            objectTooLargeError(ret);
            return;
        }
        {
            rt::temp!(t_2, String16);
            rt::temp!(t_3, unique_ptr_StringValue);
            toProtocolString(t_2.p(), Isolate::GetCurrent(), string);
            *t_3.p() = StringValue::create_String16_ref(t_2.live());
            unique_ptr_Value::op_assign_StringValue_719a(result, t_3.live())
        };
        DispatchResponse::Success(ret);
        return;
    }
    if Value::IsArray(Local_Value::op_arrow(&raw const value)) {
        let array: Local_Array = value.As_Array();
        let mut list_result = unique_ptr_ListValue::new_default_delete_ListValue_0();
        let _list_result = rt::guard(&raw mut list_result);
        arrayToProtocolValueImpl(ret, context, array, maxDepth, budget, &raw mut list_result);
        let _response = rt::guard(ret);
        unique_ptr_Value::op_assign_ListValue_a8e0(result, &raw mut list_result);
        _response.forget();
        return;
    }
    if Value::IsObject(Local_Value::op_arrow(&raw const value)) {
        let object: Local_Object = value.As_Object();
        let mut dict_result = unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0();
        let _dict_result = rt::guard(&raw mut dict_result);
        objectToProtocolValueImpl(ret, context, object, maxDepth, budget, &raw mut dict_result);
        let _response_2 = rt::guard(ret);
        unique_ptr_Value::op_assign_DictionaryValue_4b2e(result, &raw mut dict_result);
        _response_2.forget();
        return;
    }
    {
        rt::temp!(t_4, string);
        string::ctor_0(t_4.p(), c"Object couldn't be returned by value".as_ptr(), rt::zeroed!(allocator_i8));
        DispatchResponse::ServerError(ret, t_4.live());
    }
}

pub unsafe fn arrayToProtocolValue(
    ret: *mut DispatchResponse,
    context: Local_Context,
    array: Local_Array,
    maxDepth: i32,
    result: *mut unique_ptr_ListValue,
) {
    let mut budget = ProtocolValueBudget::new();
    arrayToProtocolValueImpl(ret, context, array, maxDepth, &raw mut budget, result);
}

pub unsafe fn objectToProtocolValue(
    ret: *mut DispatchResponse,
    context: Local_Context,
    object: Local_Object,
    maxDepth: i32,
    result: *mut unique_ptr_DictionaryValue,
) {
    let mut budget = ProtocolValueBudget::new();
    objectToProtocolValueImpl(ret, context, object, maxDepth, &raw mut budget, result);
}

pub unsafe fn toProtocolValue_Local_Context_Local_Value_i32_ProtocolValueBudg(
    ret: *mut DispatchResponse,
    context: Local_Context,
    value: Local_Value,
    maxDepth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr_Value,
) {
    toProtocolValueImpl(ret, context, value, maxDepth, budget, result);
}

pub unsafe fn toProtocolValue_Local_Context_Local_Value_i32_unique_ptr_Value_(
    ret: *mut DispatchResponse,
    context: Local_Context,
    value: Local_Value,
    maxDepth: i32,
    result: *mut unique_ptr_Value,
) {
    let mut budget = ProtocolValueBudget::new();
    toProtocolValue_Local_Context_Local_Value_i32_ProtocolValueBudg(
        ret,
        context,
        value,
        maxDepth,
        &raw mut budget,
        result,
    );
}

pub unsafe fn toProtocolValue_Local_Context_Local_Value_unique_ptr_Value_ptr(
    ret: *mut DispatchResponse,
    context: Local_Context,
    value: Local_Value,
    result: *mut unique_ptr_Value,
) {
    if Value::IsUndefined(Local_Value::op_arrow(&raw const value)) {
        DispatchResponse::Success(ret);
        return;
    }
    toProtocolValue_Local_Context_Local_Value_i32_unique_ptr_Value_(ret, context, value, kMaxProtocolDepth, result);
}

// WebAssembly memory is organized in pages of size 64KiB.
pub const kWasmPageSize: usize = 64 * 1024;

pub unsafe fn clientFor(context: Local_Context) -> *mut V8InspectorClient {
    V8InspectorImpl::client(GetInspector(Isolate::GetCurrent()) as *mut V8InspectorImpl)
}

pub unsafe fn v8InternalValueTypeFrom(context: Local_Context, value: Local_Value) -> V8InternalValueType {
    if !Value::IsObject(Local_Value::op_arrow(&raw const value)) {
        return v8_internal_value_type::kNone;
    }
    let inspector = GetInspector(Isolate::GetCurrent()) as *mut V8InspectorImpl;
    let contextId = InspectedContext::contextId_Local_Context(context);
    let mut inspectedContext = V8InspectorImpl::getContext(inspector, contextId);
    let _inspectedContext = rt::guard(&raw mut inspectedContext);
    if !inspectedContext.to_bool() {
        return v8_internal_value_type::kNone;
    }
    InspectedContext::getInternalType(inspectedContext.op_arrow(), value.As_Object())
}

pub type AbbreviateMode = u32;
pub const kMiddle: AbbreviateMode = 0;
pub const kEnd: AbbreviateMode = 1;

pub unsafe fn abbreviateString(ret: *mut String16, value: *const String16, mode: AbbreviateMode) {
    let maxLength: usize = 100;
    if String16::length(value) <= maxLength {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, value);
        return;
    }
    let ellipsis: u16 = 0x2026;
    if mode as i32 == kMiddle as i32 {
        {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            String16::substring(t_1.p(), value, 0, maxLength / 2);
            String16::concat_String16_String16_String16(
                ret,
                t_1.live(),
                {
                    String16::v8_inspector_ctor_u16_ptr_usize_d7b1a(t_2.p(), &raw const ellipsis, 1);
                    t_2.live()
                },
                {
                    String16::substring(
                        t_3.p(),
                        value,
                        String16::length(value).wrapping_sub(maxLength / 2).wrapping_add(1),
                        (2147483647u32 * 2 + 1) as usize,
                    );
                    t_3.live()
                },
            );
        }
        return;
    }
    {
        rt::temp!(t_4, String16);
        String16::substring(t_4.p(), value, 0, maxLength.wrapping_sub(1));
        String16::concat_String16_u16(ret, t_4.live(), ellipsis);
    }
}

pub const kMaxConstructorNameLength: usize = 1000;

pub unsafe fn constructorNameForObject(ret: *mut String16, isolate: *mut Isolate, object: Local_Object) {
    toProtocolStringTruncated(
        ret,
        isolate,
        Object::GetConstructorName(Local_Object::op_arrow(&raw const object)),
        kMaxConstructorNameLength,
    );
}

pub unsafe fn descriptionForSymbol(ret: *mut String16, context: Local_Context, symbol: Local_Symbol) {
    let isolate = Isolate::GetCurrent();
    {
        rt::temp!(t_1, String16);
        String16::concat_const_i8_ptr_3238(
            ret,
            c"Symbol(".as_ptr(),
            {
                toProtocolStringWithTypeCheck(
                    t_1.p(),
                    isolate,
                    Symbol::Description(Local_Symbol::op_arrow(&raw const symbol), isolate),
                );
                t_1.live()
            },
            c")".as_ptr(),
        );
    }
}

pub unsafe fn descriptionForBigInt(ret: *mut String16, context: Local_Context, value: Local_BigInt) {
    let isolate = Isolate::GetCurrent();
    let description = GetBigIntDescription(isolate, value);
    toProtocolString(ret, isolate, description);
}

pub unsafe fn descriptionForPrimitiveType(ret: *mut String16, context: Local_Context, value: Local_Value) {
    if Value::IsUndefined(Local_Value::op_arrow(&raw const value)) {
        String16::ctor_i8_ptr(ret, *RemoteObject_TypeEnum_Undefined.p());
        return;
    }
    if Value::IsNull(Local_Value::op_arrow(&raw const value)) {
        String16::ctor_i8_ptr(ret, *RemoteObject_SubtypeEnum_Null.p());
        return;
    }
    if Value::IsBoolean(Local_Value::op_arrow(&raw const value)) {
        String16::ctor_i8_ptr(
            ret,
            if Boolean::Value(Local_Boolean::op_arrow(&value.As_Boolean())) {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            },
        );
        return;
    }
    if Value::IsString(Local_Value::op_arrow(&raw const value)) {
        toProtocolString(ret, Isolate::GetCurrent(), value.As_String_());
        return;
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn descriptionForRegExp(ret: *mut String16, isolate: *mut Isolate, value: Local_RegExp) {
    let mut description = rt::room!(String16Builder);
    String16Builder::ctor(&raw mut description);
    let _description = rt::guard(&raw mut description);
    String16Builder::append(&raw mut description, b'/' as i8);
    {
        rt::temp!(t_1, String16);
        toProtocolString(t_1.p(), isolate, RegExp::GetSource(Local_RegExp::op_arrow(&raw const value)));
        String16Builder::append_String16_ref(&raw mut description, t_1.live());
    }
    String16Builder::append(&raw mut description, b'/' as i8);
    let flags = RegExp::GetFlags(Local_RegExp::op_arrow(&raw const value));
    if (flags as i32 & RegExp::kHasIndices as i32) != 0 {
        String16Builder::append(&raw mut description, b'd' as i8);
    }
    if (flags as i32 & RegExp::kGlobal as i32) != 0 {
        String16Builder::append(&raw mut description, b'g' as i8);
    }
    if (flags as i32 & RegExp::kIgnoreCase as i32) != 0 {
        String16Builder::append(&raw mut description, b'i' as i8);
    }
    if (flags as i32 & RegExp::kLinear as i32) != 0 {
        String16Builder::append(&raw mut description, b'l' as i8);
    }
    if (flags as i32 & RegExp::kMultiline as i32) != 0 {
        String16Builder::append(&raw mut description, b'm' as i8);
    }
    if (flags as i32 & RegExp::kDotAll as i32) != 0 {
        String16Builder::append(&raw mut description, b's' as i8);
    }
    if (flags as i32 & RegExp::kUnicode as i32) != 0 {
        String16Builder::append(&raw mut description, b'u' as i8);
    }
    if (flags as i32 & RegExp::kUnicodeSets as i32) != 0 {
        String16Builder::append(&raw mut description, b'v' as i8);
    }
    if (flags as i32 & RegExp::kSticky as i32) != 0 {
        String16Builder::append(&raw mut description, b'y' as i8);
    }
    String16Builder::toString(ret, &raw mut description);
}

pub unsafe fn isBuiltinGetter(function: Local_Function) -> bool { IsBuiltinOrApiFunction_Local_Function(function) }

pub unsafe fn getErrorProperty(context: Local_Context, object: Local_Object, name: Local_String_) -> MaybeLocal_Value {
    let isolate = Isolate::GetCurrent();
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    let mut microtasksScope = rt::room!(MicrotasksScope);
    MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
    let _microtasksScope = rt::guard(&raw mut microtasksScope);
    let mut descriptor = Local_Value::new();
    if !MaybeLocal_Value::ToLocal_Value(
        &Object::GetOwnPropertyDescriptor(
            Local_Object::op_arrow(&raw const object),
            context,
            Local_Name::new_String_(name),
        ),
        &raw mut descriptor,
    ) {
        return MaybeLocal_Value::new();
    }
    if !Value::IsObject(Local_Value::op_arrow(&raw const descriptor)) {
        return Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const object),
            context,
            Local_Value::new_String_(name),
        );
    }
    let descriptorObject: Local_Object = descriptor.As_Object();
    let hasGet: Maybe_bool = {
        rt::temp!(t_1, String16);
        Object::HasOwnProperty_Local_Name(
            Local_Object::op_arrow(&raw const descriptorObject),
            context,
            Local_Name::new_String_(toV8String(isolate, {
                String16::ctor_i8_ptr(t_1.p(), c"get".as_ptr());
                t_1.live()
            })),
        )
    };
    if hasGet.IsNothing() {
        return MaybeLocal_Value::new();
    }
    if !Maybe_bool::FromJust_const(&raw const hasGet) {
        return Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const object),
            context,
            Local_Value::new_String_(name),
        );
    }
    if SideEffectCheckScope::IsActive(isolate) {
        return MaybeLocal_Value::new();
    }
    let mut getDescriptor = Local_Value::new();
    if {
        rt::temp!(t_2, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const descriptorObject),
                context,
                Local_Value::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_2.p(), c"get".as_ptr());
                    t_2.live()
                })),
            ),
            &raw mut getDescriptor,
        )
    } {
        return MaybeLocal_Value::new();
    }
    if !Value::IsFunction(Local_Value::op_arrow(&raw const getDescriptor))
        || !isBuiltinGetter(getDescriptor.As_Function())
    {
        return MaybeLocal_Value::new();
    }
    Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&raw const object),
        context,
        Local_Value::new_String_(name),
    )
}

// Build a description from an exception using the following pattern:
//   * The first line is "<name || constructor name>: <message property>". We
//     use the constructor name if the "name" property is "Error". Most custom
//     Error subclasses don't overwrite the "name" property.
//   * The rest is the content of the "stack" property but only with the actual
//     stack trace part.
pub unsafe fn descriptionForError(ret: *mut String16, context: Local_Context, object: Local_Object) {
    let isolate = Isolate::GetCurrent();
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    let mut name = rt::room!(String16);
    constructorNameForObject(&raw mut name, isolate, object);
    let _name = rt::guard(&raw mut name);
    let mut nameValue = Local_Value::new();
    if {
        rt::temp!(t_1, String16);
        String16::ctor_i8_ptr(t_1.p(), c"name".as_ptr());
        MaybeLocal_Value::ToLocal_Value(
            &getErrorProperty(context, object, toV8String(isolate, t_1.live())),
            &raw mut nameValue,
        ) && Value::IsString(Local_Value::op_arrow(&raw const nameValue))
    } {
        let nameString: Local_String_ = nameValue.As_String_();
        if {
            rt::temp!(t_2, String16);
            String_::Length(Local_String_::op_arrow(&raw const nameString)) > 0
                && !String_::StringEquals(
                    Local_String_::op_arrow(&raw const nameString),
                    toV8String(isolate, {
                        String16::ctor_i8_ptr(t_2.p(), c"Error".as_ptr());
                        t_2.live()
                    }),
                )
        } {
            {
                rt::temp!(t_3, String16);
                toProtocolString(t_3.p(), isolate, nameString);
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut name, t_3.live())
            };
        }
    }
    if TryCatch::HasTerminated(&raw const tryCatch) {
        String16::ctor(ret);
        return;
    }
    let mut stack = optional_String16::new();
    let _stack = rt::guard(&raw mut stack);
    let mut stackValue = Local_Value::new();
    if {
        rt::temp!(t_4, String16);
        String16::ctor_i8_ptr(t_4.p(), c"stack".as_ptr());
        MaybeLocal_Value::ToLocal_Value(
            &getErrorProperty(context, object, toV8String(isolate, t_4.live())),
            &raw mut stackValue,
        ) && Value::IsString(Local_Value::op_arrow(&raw const stackValue))
    } {
        let mut stackString = rt::room!(String16);
        toProtocolString(&raw mut stackString, isolate, stackValue.As_String_());
        let _stackString = rt::guard(&raw mut stackString);
        let pos: usize = {
            rt::temp!(t_5, String16);
            String16::ctor_i8_ptr(t_5.p(), c"\n    at ".as_ptr());
            String16::find_String16_ref(&raw const stackString, t_5.live(), 0)
        };
        if pos != String16::kNotFound {
            {
                rt::temp!(t_6, String16);
                String16::substring(t_6.p(), &raw const stackString, pos, (2147483647u32 * 2 + 1) as usize);
                optional_String16::op_assign_String16_0(&raw mut stack, t_6.live())
            };
        }
    }
    if TryCatch::HasTerminated(&raw const tryCatch) {
        String16::ctor(ret);
        return;
    }
    let mut message = optional_String16::new();
    let _message = rt::guard(&raw mut message);
    let mut messageValue = Local_Value::new();
    if {
        rt::temp!(t_7, String16);
        String16::ctor_i8_ptr(t_7.p(), c"message".as_ptr());
        MaybeLocal_Value::ToLocal_Value(
            &getErrorProperty(context, object, toV8String(isolate, t_7.live())),
            &raw mut messageValue,
        ) && Value::IsString(Local_Value::op_arrow(&raw const messageValue))
    } {
        let mut msg = rt::room!(String16);
        toProtocolStringWithTypeCheck(&raw mut msg, isolate, messageValue);
        let _msg = rt::guard(&raw mut msg);
        if !String16::isEmpty(&raw const msg) {
            optional_String16::__Cr_op_assign_String16_ref_0_String16_ref_444_0b2b8(&raw mut message, &raw mut msg);
        }
    }
    if TryCatch::HasTerminated(&raw const tryCatch) {
        String16::ctor(ret);
        return;
    }
    String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const name);
    let _description = rt::guard(ret);
    if __optional_storage_base_String16::has_value(&raw const message.base.base.base.base.base)
        && String16::length(optional_String16::op_arrow(&raw mut message)) > 0
    {
        {
            rt::temp!(t_8, String16);
            op_add(t_8.p(), c": ".as_ptr(), optional_String16::op_deref(&raw mut message));
            String16::op_add_assign(ret, t_8.live())
        };
    }
    if __optional_storage_base_String16::has_value(&raw const stack.base.base.base.base.base)
        && String16::length(optional_String16::op_arrow(&raw mut stack)) > 0
    {
        String16::op_add_assign(ret, optional_String16::op_deref(&raw mut stack));
    }
    _description.forget();
}

pub unsafe fn descriptionForObject(ret: *mut String16, isolate: *mut Isolate, object: Local_Object) {
    constructorNameForObject(ret, isolate, object);
}

pub unsafe fn descriptionForProxy(ret: *mut String16, isolate: *mut Isolate, proxy: Local_Proxy) {
    let target = Proxy::GetTarget(Local_Proxy::op_arrow(&raw const proxy));
    if Value::IsObject(Local_Value::op_arrow(&raw const target)) {
        {
            rt::temp!(t_1, String16);
            String16::concat_const_i8_ptr_3238(
                ret,
                c"Proxy(".as_ptr(),
                {
                    descriptionForObject(t_1.p(), isolate, target.As_Object());
                    t_1.live()
                },
                c")".as_ptr(),
            );
        }
        return;
    }
    String16::ctor_i8_ptr(ret, c"Proxy".as_ptr());
}

pub unsafe fn descriptionForDate(ret: *mut String16, context: Local_Context, date: Local_Date) {
    let isolate = Isolate::GetCurrent();
    let description = GetDateDescription(date);
    toProtocolString(ret, isolate, description);
}

pub unsafe fn descriptionForScopeList(ret: *mut String16, list: Local_Array) {
    {
        rt::temp!(t_1, String16);
        String16::concat_const_i8_ptr_String16_i8(
            ret,
            c"Scopes[".as_ptr(),
            {
                String16::fromInteger_usize(t_1.p(), Array::Length(Local_Array::op_arrow(&raw const list)) as usize);
                t_1.live()
            },
            b']' as i8,
        );
    }
}

pub unsafe fn descriptionForScope(ret: *mut String16, context: Local_Context, object: Local_Object) {
    let isolate = Isolate::GetCurrent();
    let mut value = Local_Value::new();
    if {
        rt::temp!(t_1, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::GetRealNamedProperty(
                Local_Object::op_arrow(&raw const object),
                context,
                Local_Name::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_1.p(), c"description".as_ptr());
                    t_1.live()
                })),
            ),
            &raw mut value,
        )
    } {
        String16::ctor(ret);
        return;
    }
    toProtocolStringWithTypeCheck(ret, isolate, value);
}

pub unsafe fn descriptionForCollection(ret: *mut String16, isolate: *mut Isolate, object: Local_Object, length: usize) {
    let mut className = rt::room!(String16);
    constructorNameForObject(&raw mut className, isolate, object);
    let _className = rt::guard(&raw mut className);
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        String16::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), &raw const className);
        String16::concat_String16_i8_String16_i8(
            ret,
            t_1.live(),
            b'(' as i8,
            {
                String16::fromInteger_usize(t_2.p(), length);
                t_2.live()
            },
            b')' as i8,
        );
    }
}

pub unsafe fn descriptionForWasmValueObject(ret: *mut String16, context: Local_Context, object: Local_WasmValueObject) {
    let isolate = Isolate::GetCurrent();
    toProtocolString(ret, isolate, WasmValueObject::type_(Local_WasmValueObject::op_arrow(&raw const object)));
}

pub unsafe fn descriptionForEntry(ret: *mut String16, context: Local_Context, object: Local_Object) {
    let isolate = Isolate::GetCurrent();
    // Inspector clients can modify the "key" and "value" of entry wrappers, so
    // they might form a cycle, either directly or indirectly (e.g. via properties
    // of other objects). To avoid unbounded recursion between
    // descriptionForEntry() and ValueMirror::create(), break cycles by describing
    // already-active entry wrappers like regular objects instead.
    let mut entry = *descriptionForEntry_activeEntries.p();
    while !entry.is_null() {
        if Value::StrictEquals(
            Local_Object::op_arrow(&raw const (*entry).object) as *const Value,
            Local_Value::new_Object(object),
        ) {
            descriptionForObject(ret, isolate, object);
            return;
        }
        entry = (*entry).previous;
    }
    let currentEntry = descriptionForEntry_ActiveEntry { object, previous: *descriptionForEntry_activeEntries.p() };
    *descriptionForEntry_activeEntries.p() = &raw const currentEntry;
    let mut key = rt::room!(String16);
    String16::ctor(&raw mut key);
    let _key = rt::guard(&raw mut key);
    let mut tmp = Local_Value::new();
    if {
        rt::temp!(t_1, String16);
        MaybeLocal_Value::ToLocal_Value(
            &Object::GetRealNamedProperty(
                Local_Object::op_arrow(&raw const object),
                context,
                Local_Name::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_1.p(), c"key".as_ptr());
                    t_1.live()
                })),
            ),
            &raw mut tmp,
        )
    } {
        let mut wrapper = ValueMirror::create(context, tmp);
        let _wrapper = rt::guard(&raw mut wrapper);
        if wrapper.to_bool() {
            let mut preview = unique_ptr_ObjectPreview::new_default_delete_ObjectPreview_0();
            let _preview = rt::guard(&raw mut preview);
            let mut limit: i32 = 5;
            let this_2 = wrapper.op_arrow() as *const ValueMirror;
            ((**(this_2 as *const *const ValueMirror_vtable)).buildEntryPreview)(
                this_2,
                rt::same_bytes(context),
                &raw mut limit,
                &raw mut limit,
                &raw mut preview,
            );
            if preview.to_bool() {
                {
                    rt::temp!(t_4, String16);
                    rt::temp!(t_3, String16);
                    ObjectPreview::getDescription(t_3.p(), preview.op_arrow(), {
                        String16::ctor(t_4.p());
                        t_4.live()
                    });
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut key, t_3.live())
                };
                if {
                    rt::temp!(t_5, String16);
                    rt::temp!(t_6, String16);
                    ObjectPreview::getType(t_5.p(), preview.op_arrow());
                    String16::op_eq(t_5.live(), {
                        String16::ctor_i8_ptr(t_6.p(), *RemoteObject_TypeEnum_String_.p());
                        t_6.live()
                    })
                } {
                    {
                        rt::temp!(t_8, String16);
                        rt::temp!(t_7, String16);
                        String16::concat_i8_String16_i8(
                            t_7.p(),
                            b'"' as i8,
                            {
                                String16::v8_inspector_ctor_String16_ref_58ce5(t_8.p(), &raw const key);
                                t_8.live()
                            },
                            b'"' as i8,
                        );
                        String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut key, t_7.live())
                    };
                }
            }
        }
    }
    // Describing the key can terminate execution (e.g. when a side-effect check
    // fails). Don't call into V8 again in that case, since the next V8 API call
    // would clear the pending termination exception.
    let mut value = rt::room!(String16);
    String16::ctor(&raw mut value);
    let _value = rt::guard(&raw mut value);
    if {
        rt::temp!(t_9, String16);
        !Isolate::IsExecutionTerminating(isolate)
            && MaybeLocal_Value::ToLocal_Value(
                &Object::GetRealNamedProperty(
                    Local_Object::op_arrow(&raw const object),
                    context,
                    Local_Name::new_String_(toV8String(isolate, {
                        String16::ctor_i8_ptr(t_9.p(), c"value".as_ptr());
                        t_9.live()
                    })),
                ),
                &raw mut tmp,
            )
    } {
        let mut wrapper = ValueMirror::create(context, tmp);
        let _wrapper_2 = rt::guard(&raw mut wrapper);
        if wrapper.to_bool() {
            let mut preview = unique_ptr_ObjectPreview::new_default_delete_ObjectPreview_0();
            let _preview_2 = rt::guard(&raw mut preview);
            let mut limit: i32 = 5;
            let this_10 = wrapper.op_arrow() as *const ValueMirror;
            ((**(this_10 as *const *const ValueMirror_vtable)).buildEntryPreview)(
                this_10,
                rt::same_bytes(context),
                &raw mut limit,
                &raw mut limit,
                &raw mut preview,
            );
            if preview.to_bool() {
                {
                    rt::temp!(t_12, String16);
                    rt::temp!(t_11, String16);
                    ObjectPreview::getDescription(t_11.p(), preview.op_arrow(), {
                        String16::ctor(t_12.p());
                        t_12.live()
                    });
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut value, t_11.live())
                };
                if {
                    rt::temp!(t_13, String16);
                    rt::temp!(t_14, String16);
                    ObjectPreview::getType(t_13.p(), preview.op_arrow());
                    String16::op_eq(t_13.live(), {
                        String16::ctor_i8_ptr(t_14.p(), *RemoteObject_TypeEnum_String_.p());
                        t_14.live()
                    })
                } {
                    {
                        rt::temp!(t_16, String16);
                        rt::temp!(t_15, String16);
                        String16::concat_i8_String16_i8(
                            t_15.p(),
                            b'"' as i8,
                            {
                                String16::v8_inspector_ctor_String16_ref_58ce5(t_16.p(), &raw const value);
                                t_16.live()
                            },
                            b'"' as i8,
                        );
                        String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut value, t_15.live())
                    };
                }
            }
        }
    }
    *descriptionForEntry_activeEntries.p() = currentEntry.previous;
    {
        rt::temp!(t_19, String16);
        rt::temp!(t_20, String16);
        rt::temp!(t_18, String16);
        rt::temp!(t_17, String16);
        rt::temp!(t_21, String16);
        if String16::length(&raw const key) != 0 {
            String16::op_add(
                t_17.p(),
                {
                    String16::op_add(
                        t_18.p(),
                        {
                            op_add(t_19.p(), c"{".as_ptr(), &raw const key);
                            t_19.live()
                        },
                        {
                            String16::ctor_i8_ptr(t_20.p(), c" => ".as_ptr());
                            t_20.live()
                        },
                    );
                    t_18.live()
                },
                &raw const value,
            );
            String16::op_add(ret, t_17.live(), {
                String16::ctor_i8_ptr(t_21.p(), c"}".as_ptr());
                t_21.live()
            });
        } else {
            String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const value);
        }
    }
}

// Inspector clients can modify the "key" and "value" of entry wrappers, so
// they might form a cycle, either directly or indirectly (e.g. via properties
// of other objects). To avoid unbounded recursion between
// descriptionForEntry() and ValueMirror::create(), break cycles by describing
// already-active entry wrappers like regular objects instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct descriptionForEntry_ActiveEntry {
    pub object: Local_Object,
    pub previous: *const descriptionForEntry_ActiveEntry,
}

rt::thread_local! { pub static descriptionForEntry_activeEntries: *const descriptionForEntry_ActiveEntry; }

pub unsafe fn descriptionForFunction(ret: *mut String16, value: Local_Function) {
    let isolate = Isolate::GetCurrent();
    let description = GetFunctionDescription(value);
    toProtocolString(ret, isolate, description);
}

pub unsafe fn descriptionForPrivateMethodList(ret: *mut String16, list: Local_Array) {
    {
        rt::temp!(t_1, String16);
        String16::concat_const_i8_ptr_String16_i8(
            ret,
            c"PrivateMethods[".as_ptr(),
            {
                String16::fromInteger_usize(t_1.p(), Array::Length(Local_Array::op_arrow(&raw const list)) as usize);
                t_1.live()
            },
            b']' as i8,
        );
    }
}

pub unsafe fn descriptionForPrivateMethod(ret: *mut String16, context: Local_Context, object: Local_Object) {
    let isolate = Isolate::GetCurrent();
    let mut value = Local_Value::new();
    if {
        rt::temp!(t_1, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::GetRealNamedProperty(
                Local_Object::op_arrow(&raw const object),
                context,
                Local_Name::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_1.p(), c"value".as_ptr());
                    t_1.live()
                })),
            ),
            &raw mut value,
        )
    } {
        String16::ctor(ret);
        return;
    }
    if !Value::IsFunction(Local_Value::op_arrow(&raw const value)) {
        String16::ctor(ret);
        return;
    }
    descriptionForFunction(ret, value.As_Function());
}

pub unsafe fn descriptionForNumber(ret: *mut String16, value: Local_Number, unserializable: *mut bool) {
    *unserializable = true;
    let rawValue = Number::Value(Local_Number::op_arrow(&raw const value));
    if isnan_f64(rawValue) {
        String16::ctor_i8_ptr(ret, c"NaN".as_ptr());
        return;
    }
    if rawValue == 0.0 && signbit_void_f64(rawValue) {
        String16::ctor_i8_ptr(ret, c"-0".as_ptr());
        return;
    }
    if isinf_f64(rawValue) {
        String16::ctor_i8_ptr(
            ret,
            if signbit_void_f64(rawValue) { c"-Infinity".as_ptr() } else { c"Infinity".as_ptr() },
        );
        return;
    }
    *unserializable = false;
    String16::fromDouble(ret, rawValue);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorBase {
    pub base: ValueMirror,
    pub m_value: Global_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirrorBase_vtable {
    pub destroy: unsafe fn(*mut ValueMirrorBase),
    pub delete: unsafe fn(*mut ValueMirrorBase),
    pub buildRemoteObject: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirrorBase,
        usize,
        *const WrapOptions,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub buildPropertyPreview:
        unsafe fn(*const ValueMirrorBase, usize, *const String16, *mut unique_ptr_PropertyPreview),
    pub buildObjectPreview:
        unsafe fn(*const ValueMirrorBase, usize, bool, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub buildEntryPreview: unsafe fn(*const ValueMirrorBase, usize, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub v8Value: unsafe fn(*const ValueMirrorBase, *mut Isolate) -> Local_Value,
    pub buildDeepSerializedValue: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirrorBase,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr_DictionaryValue,
    ),
}

pub static ValueMirrorBase_VTABLE: rt::Const<(rt::VTable<ValueMirrorBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueMirrorBase_vtable {
        destroy: ValueMirrorBase::dtor,
        delete: |p0| unsafe {
            ValueMirrorBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildRemoteObject: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        buildPropertyPreview: |p0, p1, p2, p3| unsafe {
            ValueMirror::buildPropertyPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3)
        },
        buildObjectPreview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::buildObjectPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        buildEntryPreview: |p0, p1, p2, p3, p4| unsafe {
            ValueMirror::buildEntryPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4)
        },
        v8Value: ValueMirrorBase::v8Value,
        buildDeepSerializedValue: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
    },
},));

impl ValueMirrorBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ValueMirrorBase_VTABLE.0.0.slots as *const rt::Table;
        Global_Value::dtor(&raw mut (*this).m_value);
        ValueMirror::dtor(this as *mut ValueMirror);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local_Value) -> Self {
        let mut this = Self { base: ValueMirror::new(), m_value: Global_Value::new_Value(isolate, value) };
        this.base.vptr = &raw const ValueMirrorBase_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn v8Value(this: *const Self, isolate: *mut Isolate) -> Local_Value {
        PersistentBase_Value::Get(&raw const (*this).m_value.base, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveValueMirror {
    pub base: ValueMirrorBase,
    pub m_type: String16,
    pub m_subtype: String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveValueMirror_vtable {
    pub destroy: unsafe fn(*mut PrimitiveValueMirror),
    pub delete: unsafe fn(*mut PrimitiveValueMirror),
    pub buildRemoteObject: unsafe fn(
        *mut DispatchResponse,
        *const PrimitiveValueMirror,
        usize,
        *const WrapOptions,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub buildPropertyPreview:
        unsafe fn(*const PrimitiveValueMirror, usize, *const String16, *mut unique_ptr_PropertyPreview),
    pub buildObjectPreview:
        unsafe fn(*const PrimitiveValueMirror, usize, bool, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub buildEntryPreview:
        unsafe fn(*const PrimitiveValueMirror, usize, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub v8Value: unsafe fn(*const PrimitiveValueMirror, *mut Isolate) -> Local_Value,
    pub buildDeepSerializedValue: unsafe fn(
        *mut DispatchResponse,
        *const PrimitiveValueMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr_DictionaryValue,
    ),
}

pub static PrimitiveValueMirror_VTABLE: rt::Const<(rt::VTable<PrimitiveValueMirror_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrimitiveValueMirror_vtable {
            destroy: PrimitiveValueMirror::dtor,
            delete: |p0| unsafe {
                PrimitiveValueMirror::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            buildRemoteObject: |p0, p1, p2, p3, p4| unsafe {
                PrimitiveValueMirror::buildRemoteObject(p0, p1, rt::same_bytes(p2), p3, p4)
            },
            buildPropertyPreview: |p0, p1, p2, p3| unsafe {
                PrimitiveValueMirror::buildPropertyPreview(p0, rt::same_bytes(p1), p2, p3)
            },
            buildObjectPreview: |p0, p1, p2, p3, p4, p5| unsafe {
                ValueMirror::buildObjectPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
            },
            buildEntryPreview: |p0, p1, p2, p3, p4| unsafe {
                PrimitiveValueMirror::buildEntryPreview(p0, rt::same_bytes(p1), p2, p3, p4)
            },
            v8Value: |p0, p1| unsafe { ValueMirrorBase::v8Value(p0 as *const ValueMirrorBase, p1) },
            buildDeepSerializedValue: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                PrimitiveValueMirror::buildDeepSerializedValue(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
        },
    },));

impl PrimitiveValueMirror {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).m_subtype);
        String16::dtor(&raw mut (*this).m_type);
        ValueMirrorBase::dtor(this as *mut ValueMirrorBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, value: Local_Primitive, type_: *const String16) {
        *(this as *mut ValueMirrorBase) = ValueMirrorBase::new(isolate, Local_Value::new_Primitive(value));
        (*this).base.base.vptr = &raw const PrimitiveValueMirror_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_type, type_);
        String16::ctor(&raw mut (*this).m_subtype);
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let mut protocolValue = unique_ptr_Value::new_default_delete_Value_0();
        let _protocolValue = rt::guard(&raw mut protocolValue);
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent());
        {
            rt::temp!(t_1, DispatchResponse);
            toProtocolValue_Local_Context_Local_Value_unique_ptr_Value_ptr(
                t_1.p(),
                context,
                value,
                &raw mut protocolValue,
            );
            t_1.live()
        };
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign(
            result,
            &mut rt::scoped(RemoteObject_RemoteObjectBuilder_2::build(RemoteObject_RemoteObjectBuilder_2::setValue(
                RemoteObject_RemoteObjectBuilder_0::setType(
                    &mut rt::scoped(RemoteObject::create()).0,
                    &raw const (*this).m_type,
                ),
                unique_ptr_Value::new(&raw mut protocolValue),
            )))
            .0,
        );
        if Value::IsNull(Local_Value::op_arrow(&raw const value)) {
            {
                rt::temp!(t_2, String16);
                RemoteObject::setSubtype((*result).op_arrow(), {
                    String16::ctor_i8_ptr(t_2.p(), *RemoteObject_SubtypeEnum_Null.p());
                    t_2.live()
                });
            }
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local_Context,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent());
        {
            rt::temp!(t_2, ObjectPreview_ObjectPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, unique_ptr_ObjectPreview);
            *t_2.p() = ObjectPreview::create();
            *t_3.p() =
                ObjectPreview_ObjectPreviewBuilder_14::build(ObjectPreview_ObjectPreviewBuilder_6::setProperties(
                    ObjectPreview_ObjectPreviewBuilder_2::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder_2::setDescription(
                            ObjectPreview_ObjectPreviewBuilder_0::setType(t_2.live(), &raw const (*this).m_type),
                            {
                                descriptionForPrimitiveType(t_1.p(), context, value);
                                t_1.live()
                            },
                        ),
                        false,
                    ),
                    make_unique_8418(),
                ));
            unique_ptr_ObjectPreview::op_assign(preview, t_3.live())
        };
        if Value::IsNull(Local_Value::op_arrow(&raw const value)) {
            {
                rt::temp!(t_4, String16);
                ObjectPreview::setSubtype((*preview).op_arrow(), {
                    String16::ctor_i8_ptr(t_4.p(), *RemoteObject_SubtypeEnum_Null.p());
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local_Context,
        name: *const String16,
        preview: *mut unique_ptr_PropertyPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent());
        {
            rt::temp!(t_3, PropertyPreview_PropertyPreviewBuilder_0);
            rt::temp!(t_2, String16);
            rt::temp!(t_1, String16);
            rt::temp!(t_4, unique_ptr_PropertyPreview);
            *t_3.p() = PropertyPreview::create();
            *t_4.p() =
                PropertyPreview_PropertyPreviewBuilder_6::build(PropertyPreview_PropertyPreviewBuilder_2::setType(
                    PropertyPreview_PropertyPreviewBuilder_2::setValue(
                        PropertyPreview_PropertyPreviewBuilder_0::setName(t_3.live(), name),
                        {
                            abbreviateString(
                                t_1.p(),
                                {
                                    descriptionForPrimitiveType(t_2.p(), context, value);
                                    t_2.live()
                                },
                                kMiddle,
                            );
                            t_1.live()
                        },
                    ),
                    &raw const (*this).m_type,
                ));
            unique_ptr_PropertyPreview::op_assign(preview, t_4.live())
        };
        if Value::IsNull(Local_Value::op_arrow(&raw const value)) {
            {
                rt::temp!(t_5, String16);
                PropertyPreview::setSubtype((*preview).op_arrow(), {
                    String16::ctor_i8_ptr(t_5.p(), *RemoteObject_SubtypeEnum_Null.p());
                    t_5.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        maxDepth: i32,
        additionalParameters: Local_Object,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr_DictionaryValue,
    ) {
        V8DeepSerializer::serializeV8Value_Local_Value(
            ret,
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()),
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberMirror {
    pub base: ValueMirrorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberMirror_vtable {
    pub destroy: unsafe fn(*mut NumberMirror),
    pub delete: unsafe fn(*mut NumberMirror),
    pub buildRemoteObject: unsafe fn(
        *mut DispatchResponse,
        *const NumberMirror,
        usize,
        *const WrapOptions,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub buildPropertyPreview: unsafe fn(*const NumberMirror, usize, *const String16, *mut unique_ptr_PropertyPreview),
    pub buildObjectPreview:
        unsafe fn(*const NumberMirror, usize, bool, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub buildEntryPreview: unsafe fn(*const NumberMirror, usize, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub v8Value: unsafe fn(*const NumberMirror, *mut Isolate) -> Local_Value,
    pub buildDeepSerializedValue: unsafe fn(
        *mut DispatchResponse,
        *const NumberMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr_DictionaryValue,
    ),
}

pub static NumberMirror_VTABLE: rt::Const<(rt::VTable<NumberMirror_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NumberMirror_vtable {
        destroy: NumberMirror::dtor,
        delete: |p0| unsafe {
            NumberMirror::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildRemoteObject: |p0, p1, p2, p3, p4| unsafe {
            NumberMirror::buildRemoteObject(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        buildPropertyPreview: |p0, p1, p2, p3| unsafe {
            NumberMirror::buildPropertyPreview(p0, rt::same_bytes(p1), p2, p3)
        },
        buildObjectPreview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::buildObjectPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        buildEntryPreview: |p0, p1, p2, p3, p4| unsafe {
            NumberMirror::buildEntryPreview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8Value: |p0, p1| unsafe { ValueMirrorBase::v8Value(p0 as *const ValueMirrorBase, p1) },
        buildDeepSerializedValue: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            NumberMirror::buildDeepSerializedValue(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

impl NumberMirror {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueMirrorBase::dtor(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local_Number) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local_Value::new_Number(value)) };
        this.base.base.vptr = &raw const NumberMirror_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let value: Local_Number =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_Number();
        let mut unserializable: bool = false;
        let mut descriptionValue = rt::room!(String16);
        descriptionForNumber(&raw mut descriptionValue, value, &raw mut unserializable);
        let _descriptionValue = rt::guard(&raw mut descriptionValue);
        {
            rt::temp!(t_2, RemoteObject_RemoteObjectBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, __Cr_unique_ptr_RemoteObject_46b3c);
            *t_2.p() = RemoteObject::create();
            *t_3.p() = RemoteObject_RemoteObjectBuilder_2::build(RemoteObject_RemoteObjectBuilder_2::setDescription(
                RemoteObject_RemoteObjectBuilder_0::setType(t_2.live(), {
                    String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Number.p());
                    t_1.live()
                }),
                &raw const descriptionValue,
            ));
            __Cr_unique_ptr_RemoteObject_46b3c::op_assign(result, t_3.live())
        };
        if unserializable {
            RemoteObject::setUnserializableValue((*result).op_arrow(), &raw const descriptionValue);
        } else {
            RemoteObject::setValue(
                (*result).op_arrow(),
                unique_ptr_Value::new_FundamentalValue_ac0d(
                    &mut rt::scoped(FundamentalValue::create(Number::Value(Local_Number::op_arrow(&raw const value))))
                        .0,
                ),
            );
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local_Context,
        name: *const String16,
        result: *mut unique_ptr_PropertyPreview,
    ) {
        let value: Local_Number =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_Number();
        let mut unserializable: bool = false;
        {
            rt::temp!(t_3, PropertyPreview_PropertyPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_PropertyPreview);
            *t_3.p() = PropertyPreview::create();
            *t_4.p() =
                PropertyPreview_PropertyPreviewBuilder_6::build(PropertyPreview_PropertyPreviewBuilder_6::setValue(
                    PropertyPreview_PropertyPreviewBuilder_2::setType(
                        PropertyPreview_PropertyPreviewBuilder_0::setName(t_3.live(), name),
                        {
                            String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Number.p());
                            t_1.live()
                        },
                    ),
                    {
                        descriptionForNumber(t_2.p(), value, &raw mut unserializable);
                        t_2.live()
                    },
                ));
            unique_ptr_PropertyPreview::op_assign(result, t_4.live())
        };
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local_Context,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value: Local_Number =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_Number();
        let mut unserializable: bool = false;
        {
            rt::temp!(t_3, ObjectPreview_ObjectPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_ObjectPreview);
            *t_3.p() = ObjectPreview::create();
            *t_4.p() =
                ObjectPreview_ObjectPreviewBuilder_14::build(ObjectPreview_ObjectPreviewBuilder_6::setProperties(
                    ObjectPreview_ObjectPreviewBuilder_2::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder_2::setDescription(
                            ObjectPreview_ObjectPreviewBuilder_0::setType(t_3.live(), {
                                String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Number.p());
                                t_1.live()
                            }),
                            {
                                descriptionForNumber(t_2.p(), value, &raw mut unserializable);
                                t_2.live()
                            },
                        ),
                        false,
                    ),
                    make_unique_8418(),
                ));
            unique_ptr_ObjectPreview::op_assign(preview, t_4.live())
        };
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        maxDepth: i32,
        additionalParameters: Local_Object,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr_DictionaryValue,
    ) {
        V8DeepSerializer::serializeV8Value_Local_Value(
            ret,
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()),
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntMirror {
    pub base: ValueMirrorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntMirror_vtable {
    pub destroy: unsafe fn(*mut BigIntMirror),
    pub delete: unsafe fn(*mut BigIntMirror),
    pub buildRemoteObject: unsafe fn(
        *mut DispatchResponse,
        *const BigIntMirror,
        usize,
        *const WrapOptions,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub buildPropertyPreview: unsafe fn(*const BigIntMirror, usize, *const String16, *mut unique_ptr_PropertyPreview),
    pub buildObjectPreview:
        unsafe fn(*const BigIntMirror, usize, bool, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub buildEntryPreview: unsafe fn(*const BigIntMirror, usize, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub v8Value: unsafe fn(*const BigIntMirror, *mut Isolate) -> Local_Value,
    pub buildDeepSerializedValue: unsafe fn(
        *mut DispatchResponse,
        *const BigIntMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr_DictionaryValue,
    ),
}

pub static BigIntMirror_VTABLE: rt::Const<(rt::VTable<BigIntMirror_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BigIntMirror_vtable {
        destroy: BigIntMirror::dtor,
        delete: |p0| unsafe {
            BigIntMirror::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildRemoteObject: |p0, p1, p2, p3, p4| unsafe {
            BigIntMirror::buildRemoteObject(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        buildPropertyPreview: |p0, p1, p2, p3| unsafe {
            BigIntMirror::buildPropertyPreview(p0, rt::same_bytes(p1), p2, p3)
        },
        buildObjectPreview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::buildObjectPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        buildEntryPreview: |p0, p1, p2, p3, p4| unsafe {
            BigIntMirror::buildEntryPreview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8Value: |p0, p1| unsafe { ValueMirrorBase::v8Value(p0 as *const ValueMirrorBase, p1) },
        buildDeepSerializedValue: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            BigIntMirror::buildDeepSerializedValue(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

impl BigIntMirror {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueMirrorBase::dtor(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local_BigInt) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local_Value::new_BigInt(value)) };
        this.base.base.vptr = &raw const BigIntMirror_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let value: Local_BigInt =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_BigInt();
        let mut description = rt::room!(String16);
        descriptionForBigInt(&raw mut description, context, value);
        let _description = rt::guard(&raw mut description);
        {
            rt::temp!(t_3, RemoteObject_RemoteObjectBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, __Cr_unique_ptr_RemoteObject_46b3c);
            *t_3.p() = RemoteObject::create();
            *t_4.p() = RemoteObject_RemoteObjectBuilder_2::build(RemoteObject_RemoteObjectBuilder_2::setDescription(
                RemoteObject_RemoteObjectBuilder_2::setUnserializableValue(
                    RemoteObject_RemoteObjectBuilder_0::setType(t_3.live(), {
                        String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Bigint.p());
                        t_1.live()
                    }),
                    &raw const description,
                ),
                {
                    abbreviateString(t_2.p(), &raw const description, kMiddle);
                    t_2.live()
                },
            ));
            __Cr_unique_ptr_RemoteObject_46b3c::op_assign(result, t_4.live())
        };
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local_Context,
        name: *const String16,
        preview: *mut unique_ptr_PropertyPreview,
    ) {
        let value: Local_BigInt =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_BigInt();
        {
            rt::temp!(t_4, PropertyPreview_PropertyPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr_PropertyPreview);
            *t_4.p() = PropertyPreview::create();
            *t_5.p() =
                PropertyPreview_PropertyPreviewBuilder_6::build(PropertyPreview_PropertyPreviewBuilder_6::setValue(
                    PropertyPreview_PropertyPreviewBuilder_2::setType(
                        PropertyPreview_PropertyPreviewBuilder_0::setName(t_4.live(), name),
                        {
                            String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Bigint.p());
                            t_1.live()
                        },
                    ),
                    {
                        abbreviateString(
                            t_2.p(),
                            {
                                descriptionForBigInt(t_3.p(), context, value);
                                t_3.live()
                            },
                            kMiddle,
                        );
                        t_2.live()
                    },
                ));
            unique_ptr_PropertyPreview::op_assign(preview, t_5.live())
        };
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local_Context,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value: Local_BigInt =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_BigInt();
        {
            rt::temp!(t_4, ObjectPreview_ObjectPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr_ObjectPreview);
            *t_4.p() = ObjectPreview::create();
            *t_5.p() =
                ObjectPreview_ObjectPreviewBuilder_14::build(ObjectPreview_ObjectPreviewBuilder_6::setProperties(
                    ObjectPreview_ObjectPreviewBuilder_2::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder_2::setDescription(
                            ObjectPreview_ObjectPreviewBuilder_0::setType(t_4.live(), {
                                String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Bigint.p());
                                t_1.live()
                            }),
                            {
                                abbreviateString(
                                    t_2.p(),
                                    {
                                        descriptionForBigInt(t_3.p(), context, value);
                                        t_3.live()
                                    },
                                    kMiddle,
                                );
                                t_2.live()
                            },
                        ),
                        false,
                    ),
                    make_unique_8418(),
                ));
            unique_ptr_ObjectPreview::op_assign(preview, t_5.live())
        };
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        maxDepth: i32,
        additionalParameters: Local_Object,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr_DictionaryValue,
    ) {
        V8DeepSerializer::serializeV8Value_Local_Value(
            ret,
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()),
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolMirror {
    pub base: ValueMirrorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolMirror_vtable {
    pub destroy: unsafe fn(*mut SymbolMirror),
    pub delete: unsafe fn(*mut SymbolMirror),
    pub buildRemoteObject: unsafe fn(
        *mut DispatchResponse,
        *const SymbolMirror,
        usize,
        *const WrapOptions,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub buildPropertyPreview: unsafe fn(*const SymbolMirror, usize, *const String16, *mut unique_ptr_PropertyPreview),
    pub buildObjectPreview:
        unsafe fn(*const SymbolMirror, usize, bool, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub buildEntryPreview: unsafe fn(*const SymbolMirror, usize, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub v8Value: unsafe fn(*const SymbolMirror, *mut Isolate) -> Local_Value,
    pub buildDeepSerializedValue: unsafe fn(
        *mut DispatchResponse,
        *const SymbolMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr_DictionaryValue,
    ),
}

pub static SymbolMirror_VTABLE: rt::Const<(rt::VTable<SymbolMirror_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SymbolMirror_vtable {
        destroy: SymbolMirror::dtor,
        delete: |p0| unsafe {
            SymbolMirror::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildRemoteObject: |p0, p1, p2, p3, p4| unsafe {
            SymbolMirror::buildRemoteObject(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        buildPropertyPreview: |p0, p1, p2, p3| unsafe {
            SymbolMirror::buildPropertyPreview(p0, rt::same_bytes(p1), p2, p3)
        },
        buildObjectPreview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::buildObjectPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        buildEntryPreview: |p0, p1, p2, p3, p4| unsafe {
            SymbolMirror::buildEntryPreview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8Value: |p0, p1| unsafe { ValueMirrorBase::v8Value(p0 as *const ValueMirrorBase, p1) },
        buildDeepSerializedValue: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            SymbolMirror::buildDeepSerializedValue(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

impl SymbolMirror {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueMirrorBase::dtor(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local_Symbol) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local_Value::new_Symbol(value)) };
        this.base.base.vptr = &raw const SymbolMirror_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        if (*wrapOptions).mode == wrap_mode::kJson {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Object couldn't be returned by value".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let value: Local_Symbol =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_Symbol();
        {
            rt::temp!(t_4, RemoteObject_RemoteObjectBuilder_0);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_5, __Cr_unique_ptr_RemoteObject_46b3c);
            *t_4.p() = RemoteObject::create();
            *t_5.p() = RemoteObject_RemoteObjectBuilder_2::build(RemoteObject_RemoteObjectBuilder_2::setDescription(
                RemoteObject_RemoteObjectBuilder_0::setType(t_4.live(), {
                    String16::ctor_i8_ptr(t_2.p(), *RemoteObject_TypeEnum_Symbol.p());
                    t_2.live()
                }),
                {
                    descriptionForSymbol(t_3.p(), context, value);
                    t_3.live()
                },
            ));
            __Cr_unique_ptr_RemoteObject_46b3c::op_assign(result, t_5.live())
        };
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local_Context,
        name: *const String16,
        preview: *mut unique_ptr_PropertyPreview,
    ) {
        let value: Local_Symbol =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_Symbol();
        {
            rt::temp!(t_4, PropertyPreview_PropertyPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr_PropertyPreview);
            *t_4.p() = PropertyPreview::create();
            *t_5.p() =
                PropertyPreview_PropertyPreviewBuilder_6::build(PropertyPreview_PropertyPreviewBuilder_6::setValue(
                    PropertyPreview_PropertyPreviewBuilder_2::setType(
                        PropertyPreview_PropertyPreviewBuilder_0::setName(t_4.live(), name),
                        {
                            String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Symbol.p());
                            t_1.live()
                        },
                    ),
                    {
                        abbreviateString(
                            t_2.p(),
                            {
                                descriptionForSymbol(t_3.p(), context, value);
                                t_3.live()
                            },
                            kEnd,
                        );
                        t_2.live()
                    },
                ));
            unique_ptr_PropertyPreview::op_assign(preview, t_5.live())
        };
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local_Context,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value: Local_Symbol =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_Symbol();
        {
            rt::temp!(t_3, ObjectPreview_ObjectPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_ObjectPreview);
            *t_3.p() = ObjectPreview::create();
            *t_4.p() =
                ObjectPreview_ObjectPreviewBuilder_14::build(ObjectPreview_ObjectPreviewBuilder_6::setProperties(
                    ObjectPreview_ObjectPreviewBuilder_2::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder_2::setDescription(
                            ObjectPreview_ObjectPreviewBuilder_0::setType(t_3.live(), {
                                String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Symbol.p());
                                t_1.live()
                            }),
                            {
                                descriptionForSymbol(t_2.p(), context, value);
                                t_2.live()
                            },
                        ),
                        false,
                    ),
                    make_unique_8418(),
                ));
            unique_ptr_ObjectPreview::op_assign(preview, t_4.live())
        };
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        maxDepth: i32,
        additionalParameters: Local_Object,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr_DictionaryValue,
    ) {
        V8DeepSerializer::serializeV8Value_Local_Value(
            ret,
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()),
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationMirror {
    pub base: ValueMirrorBase,
    pub m_scriptId: i32,
    pub m_lineNumber: i32,
    pub m_columnNumber: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationMirror_vtable {
    pub destroy: unsafe fn(*mut LocationMirror),
    pub delete: unsafe fn(*mut LocationMirror),
    pub buildRemoteObject: unsafe fn(
        *mut DispatchResponse,
        *const LocationMirror,
        usize,
        *const WrapOptions,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub buildPropertyPreview: unsafe fn(*const LocationMirror, usize, *const String16, *mut unique_ptr_PropertyPreview),
    pub buildObjectPreview:
        unsafe fn(*const LocationMirror, usize, bool, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub buildEntryPreview: unsafe fn(*const LocationMirror, usize, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub v8Value: unsafe fn(*const LocationMirror, *mut Isolate) -> Local_Value,
    pub buildDeepSerializedValue: unsafe fn(
        *mut DispatchResponse,
        *const LocationMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr_DictionaryValue,
    ),
}

pub static LocationMirror_VTABLE: rt::Const<(rt::VTable<LocationMirror_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocationMirror_vtable {
        destroy: LocationMirror::dtor,
        delete: |p0| unsafe {
            LocationMirror::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildRemoteObject: |p0, p1, p2, p3, p4| unsafe {
            LocationMirror::buildRemoteObject(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        buildPropertyPreview: |p0, p1, p2, p3| unsafe {
            ValueMirror::buildPropertyPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3)
        },
        buildObjectPreview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::buildObjectPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        buildEntryPreview: |p0, p1, p2, p3, p4| unsafe {
            ValueMirror::buildEntryPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4)
        },
        v8Value: |p0, p1| unsafe { ValueMirrorBase::v8Value(p0 as *const ValueMirrorBase, p1) },
        buildDeepSerializedValue: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            LocationMirror::buildDeepSerializedValue(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

impl LocationMirror {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueMirrorBase::dtor(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn create(function: Local_Function) -> unique_ptr_LocationMirror {
        Self::create_Local_Object(
            Local_Object::new_Function(function),
            Function::ScriptId(Local_Function::op_arrow(&raw const function)),
            Function::GetScriptLineNumber(Local_Function::op_arrow(&raw const function)),
            Function::GetScriptColumnNumber(Local_Function::op_arrow(&raw const function)),
        )
    }

    #[inline]
    pub unsafe fn createForGenerator(value: Local_Object) -> unique_ptr_LocationMirror {
        let generatorObject = GeneratorObject::Cast(Local_Value::new_Object(value));
        if !GeneratorObject::IsSuspended(Local_GeneratorObject::op_arrow(&raw const generatorObject)) {
            return Self::create(GeneratorObject::Function(Local_GeneratorObject::op_arrow(
                &raw const generatorObject,
            )));
        }
        let mut script = v8_Local_Script_dacc5::new();
        if !v8_MaybeLocal_Script_4e315::ToLocal_Script(
            &GeneratorObject::Script(Local_GeneratorObject::op_arrow(&raw const generatorObject)),
            &raw mut script,
        ) {
            return unique_ptr_LocationMirror::new_default_delete_LocationMirror_0(std::ptr::null_mut::<rt::c_void>());
        }
        let suspendedLocation =
            GeneratorObject::SuspendedLocation(Local_GeneratorObject::op_arrow(&raw const generatorObject));
        Self::create_Local_Object(
            value,
            Script::Id(v8_Local_Script_dacc5::op_arrow(&raw const script)),
            Location::GetLineNumber(&raw const suspendedLocation),
            Location::GetColumnNumber(&raw const suspendedLocation),
        )
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let mut location = DictionaryValue::create();
        let _location = rt::guard(&raw mut location);
        {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            DictionaryValue::setString(
                location.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_1.p(), c"scriptId".as_ptr());
                    t_1.live()
                },
                {
                    String16::fromInteger(t_2.p(), (*this).m_scriptId);
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t_3, String16);
            DictionaryValue::setInteger(
                location.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_3.p(), c"lineNumber".as_ptr());
                    t_3.live()
                },
                (*this).m_lineNumber,
            );
        }
        {
            rt::temp!(t_4, String16);
            DictionaryValue::setInteger(
                location.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_4.p(), c"columnNumber".as_ptr());
                    t_4.live()
                },
                (*this).m_columnNumber,
            );
        }
        {
            rt::temp!(t_8, RemoteObject_RemoteObjectBuilder_0);
            rt::temp!(t_5, String16);
            rt::temp!(t_6, String16);
            rt::temp!(t_7, String16);
            rt::temp!(t_9, __Cr_unique_ptr_RemoteObject_46b3c);
            *t_8.p() = RemoteObject::create();
            *t_9.p() = RemoteObject_RemoteObjectBuilder_2::build(RemoteObject_RemoteObjectBuilder_2::setValue(
                RemoteObject_RemoteObjectBuilder_2::setDescription(
                    RemoteObject_RemoteObjectBuilder_2::setSubtype(
                        RemoteObject_RemoteObjectBuilder_0::setType(t_8.live(), {
                            String16::ctor_i8_ptr(t_5.p(), *RemoteObject_TypeEnum_Object.p());
                            t_5.live()
                        }),
                        {
                            String16::ctor_i8_ptr(t_6.p(), c"internal#location".as_ptr());
                            t_6.live()
                        },
                    ),
                    {
                        String16::ctor_i8_ptr(t_7.p(), c"Object".as_ptr());
                        t_7.live()
                    },
                ),
                unique_ptr_Value::new_DictionaryValue_d2cc(&raw mut location),
            ));
            __Cr_unique_ptr_RemoteObject_46b3c::op_assign(result, t_9.live())
        };
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        maxDepth: i32,
        additionalParameters: Local_Object,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr_DictionaryValue,
    ) {
        let mut isKnown = false;
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent());
        unique_ptr_DictionaryValue::op_assign(
            result,
            &mut rt::scoped(V8SerializationDuplicateTracker::LinkExistingOrCreate(
                duplicateTracker,
                value,
                &raw mut isKnown,
            ))
            .0,
        );
        // Fail serialization if duplicate tracker Map operations threw.
        if !(*result).to_bool() {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"exception during deep serialization".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if isKnown {
            DispatchResponse::Success(ret);
            return;
        }
        {
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            DictionaryValue::setString(
                (*result).op_arrow(),
                {
                    String16::ctor_i8_ptr(t_2.p(), c"type".as_ptr());
                    t_2.live()
                },
                {
                    String16::ctor_i8_ptr(t_3.p(), *DeepSerializedValue_TypeEnum_Object.p());
                    t_3.live()
                },
            );
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn create_Local_Object(
        value: Local_Object,
        scriptId: i32,
        lineNumber: i32,
        columnNumber: i32,
    ) -> unique_ptr_LocationMirror {
        if scriptId == UnboundScript::kNoScriptId {
            return unique_ptr_LocationMirror::new_default_delete_LocationMirror_0(std::ptr::null_mut::<rt::c_void>());
        }
        if lineNumber == *Function_kLineOffsetNotFound.p() || columnNumber == *Function_kLineOffsetNotFound.p() {
            return unique_ptr_LocationMirror::new_default_delete_LocationMirror_0(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_LocationMirror::new_default_delete_LocationMirror_0_LocationMirror_ptr(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(value, scriptId, lineNumber, columnNumber),
        ))
    }

    #[inline]
    pub unsafe fn new(value: Local_Object, scriptId: i32, lineNumber: i32, columnNumber: i32) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(Isolate::GetCurrent(), Local_Value::new_Object(value)),
            m_scriptId: scriptId,
            m_lineNumber: lineNumber,
            m_columnNumber: columnNumber,
        };
        this.base.base.vptr = &raw const LocationMirror_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMirror {
    pub base: ValueMirrorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMirror_vtable {
    pub destroy: unsafe fn(*mut FunctionMirror),
    pub delete: unsafe fn(*mut FunctionMirror),
    pub buildRemoteObject: unsafe fn(
        *mut DispatchResponse,
        *const FunctionMirror,
        usize,
        *const WrapOptions,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub buildPropertyPreview: unsafe fn(*const FunctionMirror, usize, *const String16, *mut unique_ptr_PropertyPreview),
    pub buildObjectPreview:
        unsafe fn(*const FunctionMirror, usize, bool, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub buildEntryPreview: unsafe fn(*const FunctionMirror, usize, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub v8Value: unsafe fn(*const FunctionMirror, *mut Isolate) -> Local_Value,
    pub buildDeepSerializedValue: unsafe fn(
        *mut DispatchResponse,
        *const FunctionMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr_DictionaryValue,
    ),
}

pub static FunctionMirror_VTABLE: rt::Const<(rt::VTable<FunctionMirror_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMirror_vtable {
        destroy: FunctionMirror::dtor,
        delete: |p0| unsafe {
            FunctionMirror::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildRemoteObject: |p0, p1, p2, p3, p4| unsafe {
            FunctionMirror::buildRemoteObject(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        buildPropertyPreview: |p0, p1, p2, p3| unsafe {
            FunctionMirror::buildPropertyPreview(p0, rt::same_bytes(p1), p2, p3)
        },
        buildObjectPreview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::buildObjectPreview(p0 as *const ValueMirror, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        buildEntryPreview: |p0, p1, p2, p3, p4| unsafe {
            FunctionMirror::buildEntryPreview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8Value: |p0, p1| unsafe { ValueMirrorBase::v8Value(p0 as *const ValueMirrorBase, p1) },
        buildDeepSerializedValue: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            FunctionMirror::buildDeepSerializedValue(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

impl FunctionMirror {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueMirrorBase::dtor(this as *mut ValueMirrorBase); }

    #[inline]
    pub unsafe fn new(value: Local_Function) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(Isolate::GetCurrent(), Local_Value::new_Function(value)) };
        this.base.base.vptr = &raw const FunctionMirror_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let value: Local_Function =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_Function();
        // TODO(alph): drop this functionality.
        if (*wrapOptions).mode == wrap_mode::kJson {
            let mut protocolValue = unique_ptr_Value::new_default_delete_Value_0();
            let _protocolValue = rt::guard(&raw mut protocolValue);
            toProtocolValue_Local_Context_Local_Value_unique_ptr_Value_ptr(
                ret,
                context,
                Local_Value::new_Function(value),
                &raw mut protocolValue,
            );
            let _response = rt::guard(ret);
            if !DispatchResponse::IsSuccess(ret) {
                _response.forget();
                return;
            }
            {
                rt::temp!(t_2, RemoteObject_RemoteObjectBuilder_0);
                rt::temp!(t_1, String16);
                rt::temp!(t_3, __Cr_unique_ptr_RemoteObject_46b3c);
                *t_2.p() = RemoteObject::create();
                *t_3.p() = RemoteObject_RemoteObjectBuilder_2::build(RemoteObject_RemoteObjectBuilder_2::setValue(
                    RemoteObject_RemoteObjectBuilder_0::setType(t_2.live(), {
                        String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Function.p());
                        t_1.live()
                    }),
                    unique_ptr_Value::new(&raw mut protocolValue),
                ));
                __Cr_unique_ptr_RemoteObject_46b3c::op_assign(result, t_3.live())
            };
        } else {
            {
                rt::temp!(t_7, RemoteObject_RemoteObjectBuilder_0);
                rt::temp!(t_4, String16);
                rt::temp!(t_5, String16);
                rt::temp!(t_6, String16);
                rt::temp!(t_8, __Cr_unique_ptr_RemoteObject_46b3c);
                *t_7.p() = RemoteObject::create();
                *t_8.p() =
                    RemoteObject_RemoteObjectBuilder_2::build(RemoteObject_RemoteObjectBuilder_2::setDescription(
                        RemoteObject_RemoteObjectBuilder_2::setClassName(
                            RemoteObject_RemoteObjectBuilder_0::setType(t_7.live(), {
                                String16::ctor_i8_ptr(t_4.p(), *RemoteObject_TypeEnum_Function.p());
                                t_4.live()
                            }),
                            {
                                constructorNameForObject(
                                    t_5.p(),
                                    Isolate::GetCurrent(),
                                    Local_Object::new_Function(value),
                                );
                                t_5.live()
                            },
                        ),
                        {
                            descriptionForFunction(t_6.p(), value);
                            t_6.live()
                        },
                    ));
                __Cr_unique_ptr_RemoteObject_46b3c::op_assign(result, t_8.live())
            };
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local_Context,
        name: *const String16,
        result: *mut unique_ptr_PropertyPreview,
    ) {
        {
            rt::temp!(t_3, PropertyPreview_PropertyPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_PropertyPreview);
            *t_3.p() = PropertyPreview::create();
            *t_4.p() =
                PropertyPreview_PropertyPreviewBuilder_6::build(PropertyPreview_PropertyPreviewBuilder_6::setValue(
                    PropertyPreview_PropertyPreviewBuilder_2::setType(
                        PropertyPreview_PropertyPreviewBuilder_0::setName(t_3.live(), name),
                        {
                            String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Function.p());
                            t_1.live()
                        },
                    ),
                    {
                        String16::ctor(t_2.p());
                        t_2.live()
                    },
                ));
            unique_ptr_PropertyPreview::op_assign(result, t_4.live())
        };
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local_Context,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value: Local_Function =
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()).As_Function();
        {
            rt::temp!(t_3, ObjectPreview_ObjectPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_ObjectPreview);
            *t_3.p() = ObjectPreview::create();
            *t_4.p() =
                ObjectPreview_ObjectPreviewBuilder_14::build(ObjectPreview_ObjectPreviewBuilder_6::setProperties(
                    ObjectPreview_ObjectPreviewBuilder_2::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder_2::setDescription(
                            ObjectPreview_ObjectPreviewBuilder_0::setType(t_3.live(), {
                                String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Function.p());
                                t_1.live()
                            }),
                            {
                                descriptionForFunction(t_2.p(), value);
                                t_2.live()
                            },
                        ),
                        false,
                    ),
                    make_unique_8418(),
                ));
            unique_ptr_ObjectPreview::op_assign(preview, t_4.live())
        };
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        maxDepth: i32,
        additionalParameters: Local_Object,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr_DictionaryValue,
    ) {
        V8DeepSerializer::serializeV8Value_Local_Value(
            ret,
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()),
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            result,
        );
    }
}

pub unsafe fn isArrayLike(context: Local_Context, object: Local_Object, length: *mut usize) -> bool {
    if Value::IsArray(Local_Object::op_arrow(&raw const object) as *const Value) {
        *length = Array::Length(Local_Array::op_arrow(&object.As_Array())) as usize;
        return true;
    }
    if Value::IsArgumentsObject(Local_Object::op_arrow(&raw const object) as *const Value) {
        let isolate = Isolate::GetCurrent();
        let mut tryCatch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut tryCatch, isolate);
        let _tryCatch = rt::guard(&raw mut tryCatch);
        let mut microtasksScope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(&raw mut microtasksScope);
        let mut lengthDescriptor = Local_Value::new();
        if {
            rt::temp!(t_1, String16);
            !MaybeLocal_Value::ToLocal_Value(
                &Object::GetOwnPropertyDescriptor(
                    Local_Object::op_arrow(&raw const object),
                    context,
                    Local_Name::new_String_(toV8String(isolate, {
                        String16::ctor_i8_ptr(t_1.p(), c"length".as_ptr());
                        t_1.live()
                    })),
                ),
                &raw mut lengthDescriptor,
            )
        } {
            return false;
        }
        let mut lengthValue = Local_Value::new();
        if {
            rt::temp!(t_2, String16);
            !Value::IsObject(Local_Value::op_arrow(&raw const lengthDescriptor))
                || !MaybeLocal_Value::ToLocal_Value(
                    &Object::Get_Local_Context_Local_Value(
                        Local_Object::op_arrow(&lengthDescriptor.As_Object()),
                        context,
                        Local_Value::new_String_(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_2.p(), c"value".as_ptr());
                            t_2.live()
                        })),
                    ),
                    &raw mut lengthValue,
                )
                || !Value::IsUint32(Local_Value::op_arrow(&raw const lengthValue))
        } {
            return false;
        }
        *length = Uint32::Value(Local_Uint32::op_arrow(&lengthValue.As_Uint32())) as usize;
        return true;
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryMirror {
    pub key: unique_ptr_ValueMirror,
    pub value: unique_ptr_ValueMirror,
}

impl rt::Destroy for EntryMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut EntryMirror) { EntryMirror::dtor(this) }
}

impl EntryMirror {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            key: unique_ptr_ValueMirror::new(&raw mut (*p1).key),
            value: unique_ptr_ValueMirror::new(&raw mut (*p1).value),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ValueMirror::dtor(&raw mut (*this).value);
        unique_ptr_ValueMirror::dtor(&raw mut (*this).key);
    }

    #[inline]
    pub unsafe fn getEntries(
        context: Local_Context,
        object: Local_Object,
        limit: usize,
        overflow: *mut bool,
        mirrors: *mut vector_EntryMirror,
    ) -> bool {
        let isolate = Isolate::GetCurrent();
        let mut isKeyValue: bool = false;
        let mut entries = Local_Array::new();
        if !MaybeLocal_Array::ToLocal_Array(
            &Object::PreviewEntries(Local_Object::op_arrow(&raw const object), &raw mut isKeyValue),
            &raw mut entries,
        ) {
            return false;
        }
        let mut i: u32 = 0;
        while i < Array::Length(Local_Array::op_arrow(&raw const entries)) {
            'next: {
                let mut tmp = Local_Value::new();
                let mut keyMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
                let _keyMirror = rt::guard(&raw mut keyMirror);
                if isKeyValue
                    && MaybeLocal_Value::ToLocal_Value(
                        &Object::Get(Local_Array::op_arrow(&raw const entries) as *mut Object, context, i),
                        &raw mut tmp,
                    )
                {
                    unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                        &raw mut keyMirror,
                        &mut rt::scoped(ValueMirror::create(context, tmp)).0,
                    );
                    // Creating the mirror can run JavaScript, which might terminate
                    // execution. Don't call into V8 anymore in that case, since the next
                    // V8 API call would clear the pending termination exception.
                    if Isolate::IsExecutionTerminating(isolate) {
                        return false;
                    }
                }
                let mut valueMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
                let _valueMirror = rt::guard(&raw mut valueMirror);
                if MaybeLocal_Value::ToLocal_Value(
                    &Object::Get(
                        Local_Array::op_arrow(&raw const entries) as *mut Object,
                        context,
                        if isKeyValue { i.wrapping_add(1) } else { i },
                    ),
                    &raw mut tmp,
                ) {
                    unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                        &raw mut valueMirror,
                        &mut rt::scoped(ValueMirror::create(context, tmp)).0,
                    );
                    if Isolate::IsExecutionTerminating(isolate) {
                        return false;
                    }
                }
                if !valueMirror.to_bool() {
                    break 'next;
                }
                if vector_EntryMirror::size(mirrors) == limit {
                    *overflow = true;
                    return true;
                }
                vector_EntryMirror::emplace_back_EntryMirror(
                    mirrors,
                    &mut rt::scoped(Self {
                        key: unique_ptr_ValueMirror::new(&raw mut keyMirror),
                        value: unique_ptr_ValueMirror::new(&raw mut valueMirror),
                    })
                    .0,
                );
            }
            i = i.wrapping_add(if isKeyValue { 2i32 } else { 1i32 } as u32);
        }
        !vector_EntryMirror::empty(mirrors)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreviewPropertyAccumulator {
    pub base: ValueMirror_PropertyAccumulator,
    pub m_isolate: *mut Isolate,
    pub m_blocklist: vector_String16,
    pub m_skipIndex: i32,
    pub m_nameLimit: *mut i32,
    pub m_indexLimit: *mut i32,
    pub m_overflow: *mut bool,
    pub m_mirrors: *mut vector_PropertyMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreviewPropertyAccumulator_vtable {
    pub destroy: unsafe fn(*mut PreviewPropertyAccumulator),
    pub delete: unsafe fn(*mut PreviewPropertyAccumulator),
    pub Add: unsafe fn(*mut PreviewPropertyAccumulator, *mut PropertyMirror) -> bool,
}

impl rt::Destroy for PreviewPropertyAccumulator {
    #[inline(always)]
    unsafe fn destroy(this: *mut PreviewPropertyAccumulator) { PreviewPropertyAccumulator::dtor(this) }
}

pub static PreviewPropertyAccumulator_VTABLE: rt::Const<(rt::VTable<PreviewPropertyAccumulator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PreviewPropertyAccumulator_vtable {
            destroy: PreviewPropertyAccumulator::dtor,
            delete: |p0| unsafe {
                PreviewPropertyAccumulator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Add: PreviewPropertyAccumulator::Add,
        },
    },));

impl PreviewPropertyAccumulator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const PreviewPropertyAccumulator_VTABLE.0.0.slots as *const rt::Table;
        vector_String16::dtor(&raw mut (*this).m_blocklist);
        ValueMirror_PropertyAccumulator::dtor(this as *mut ValueMirror_PropertyAccumulator);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        blocklist: *const vector_String16,
        skipIndex: i32,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        overflow: *mut bool,
        mirrors: *mut vector_PropertyMirror,
    ) {
        *(this as *mut ValueMirror_PropertyAccumulator) = ValueMirror_PropertyAccumulator::new();
        (*this).base.vptr = &raw const PreviewPropertyAccumulator_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_isolate = isolate;
        vector_String16::ctor(&raw mut (*this).m_blocklist, blocklist);
        (*this).m_skipIndex = skipIndex;
        (*this).m_nameLimit = nameLimit;
        (*this).m_indexLimit = indexLimit;
        (*this).m_overflow = overflow;
        (*this).m_mirrors = mirrors;
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, mirror: *mut PropertyMirror) -> bool {
        if (*mirror).exception.to_bool() {
            return true;
        }
        if (!(*mirror).getter.to_bool()
            || !Value::IsFunction(Local_Value::op_arrow(&{
                let this_1 = (*mirror).getter.op_arrow() as *const ValueMirror;
                ValueMirrorBase::v8Value(this_1 as *const ValueMirrorBase, (*this).m_isolate)
            })))
            && !(*mirror).value.to_bool()
        {
            return true;
        }
        if !(*mirror).isOwn && !(*mirror).isSynthetic {
            return true;
        }
        if !op_eq___wrap_iter_String16_ptr_ref(
            find_1e5c(
                vector_String16::begin(&raw mut (*this).m_blocklist),
                vector_String16::end(&raw mut (*this).m_blocklist),
                &raw const (*mirror).name,
            ),
            vector_String16::end(&raw mut (*this).m_blocklist),
        ) {
            return true;
        }
        if (*mirror).isIndex && (*this).m_skipIndex > 0 {
            (*this).m_skipIndex = (*this).m_skipIndex.wrapping_sub(1);
            if (*this).m_skipIndex > 0 {
                return true;
            }
        }
        let limit: *mut i32 = if (*mirror).isIndex { (*this).m_indexLimit } else { (*this).m_nameLimit };
        if *limit == 0 {
            *(*this).m_overflow = true;
            return false;
        }
        *limit = (*limit).wrapping_sub(1);
        vector_PropertyMirror::push_back((*this).m_mirrors, mirror);
        true
    }
}

pub unsafe fn getPropertiesForPreview(
    context: Local_Context,
    object: Local_Object,
    nameLimit: *mut i32,
    indexLimit: *mut i32,
    overflow: *mut bool,
    properties: *mut vector_PropertyMirror,
) -> bool {
    let mut blocklist = vector_String16::new();
    let _blocklist = rt::guard(&raw mut blocklist);
    let mut length: usize = 0;
    if isArrayLike(context, object, &raw mut length)
        || Value::IsStringObject(Local_Object::op_arrow(&raw const object) as *const Value)
    {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"length".as_ptr());
            vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_1.live());
        }
    } else if WasmValueObject::IsWasmValueObject(Local_Value::new_Object(object)) {
        {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"type".as_ptr());
            vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_2.live());
        }
    } else {
        let this_3 = clientFor(context);
        let mut clientSubtype: unique_ptr_StringBuffer = ((**(this_3 as *const *const V8InspectorClient_vtable))
            .valueSubtype)(
            this_3, rt::same_bytes(Local_Value::new_Object(object))
        );
        let _clientSubtype = rt::guard(&raw mut clientSubtype);
        if {
            let mut t_7 = rt::room!(StringView);
            rt::temp!(t_4, String16);
            rt::temp!(t_6, String16);
            clientSubtype.to_bool()
                && String16::op_eq(
                    {
                        toString16(t_4.p(), {
                            let this_5 = clientSubtype.op_arrow() as *const StringBuffer;
                            t_7 = ((**(this_5 as *const *const StringBuffer_vtable)).string)(this_5);
                            &raw const t_7
                        });
                        t_4.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_6.p(), c"array".as_ptr());
                        t_6.live()
                    },
                )
        } {
            {
                rt::temp!(t_8, String16);
                String16::ctor_i8_ptr(t_8.p(), c"length".as_ptr());
                vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_8.live());
            }
        }
    }
    if Value::IsArrayBuffer(Local_Object::op_arrow(&raw const object) as *const Value)
        || Value::IsSharedArrayBuffer(Local_Object::op_arrow(&raw const object) as *const Value)
    {
        {
            rt::temp!(t_9, String16);
            String16::ctor_i8_ptr(t_9.p(), c"[[Int8Array]]".as_ptr());
            vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_9.live());
        }
        {
            rt::temp!(t_10, String16);
            String16::ctor_i8_ptr(t_10.p(), c"[[Uint8Array]]".as_ptr());
            vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_10.live());
        }
        {
            rt::temp!(t_11, String16);
            String16::ctor_i8_ptr(t_11.p(), c"[[Int16Array]]".as_ptr());
            vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_11.live());
        }
        {
            rt::temp!(t_12, String16);
            String16::ctor_i8_ptr(t_12.p(), c"[[Int32Array]]".as_ptr());
            vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_12.live());
        }
    }
    {
        rt::temp!(t_13, String16);
        String16::ctor_i8_ptr(t_13.p(), c"constructor".as_ptr());
        vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_13.live());
    }
    let skipIndex: i32 = if Value::IsStringObject(Local_Object::op_arrow(&raw const object) as *const Value) {
        String_::Length(Local_String_::op_arrow(&StringObject::ValueOf(Local_StringObject::op_arrow(
            &object.As_StringObject(),
        ))))
        .wrapping_add(1)
    } else {
        -1
    };
    let mut accumulator = rt::room!(PreviewPropertyAccumulator);
    PreviewPropertyAccumulator::ctor(
        &raw mut accumulator,
        Isolate::GetCurrent(),
        &raw const blocklist,
        skipIndex,
        nameLimit,
        indexLimit,
        overflow,
        properties,
    );
    let _accumulator = rt::guard(&raw mut accumulator);
    ValueMirror::getProperties(
        context,
        object,
        false,
        false,
        false,
        &raw mut accumulator as *mut ValueMirror_PropertyAccumulator,
    )
}

pub unsafe fn getInternalPropertiesForPreview(
    context: Local_Context,
    object: Local_Object,
    nameLimit: *mut i32,
    overflow: *mut bool,
    properties: *mut vector_InternalPropertyMirror,
) {
    let mut mirrors = vector_InternalPropertyMirror::new();
    let _mirrors = rt::guard(&raw mut mirrors);
    ValueMirror::getInternalProperties(context, object, &raw mut mirrors);
    let mut allowlist = vector_String16::new();
    let _allowlist = rt::guard(&raw mut allowlist);
    if Value::IsBooleanObject(Local_Object::op_arrow(&raw const object) as *const Value)
        || Value::IsNumberObject(Local_Object::op_arrow(&raw const object) as *const Value)
        || Value::IsStringObject(Local_Object::op_arrow(&raw const object) as *const Value)
        || Value::IsSymbolObject(Local_Object::op_arrow(&raw const object) as *const Value)
        || Value::IsBigIntObject(Local_Object::op_arrow(&raw const object) as *const Value)
    {
        vector_String16::__Cr_emplace_back_i8_array_ref_i8_array_ref_1084_f9554(
            &raw mut allowlist,
            c"[[PrimitiveValue]]".as_ptr() as *const [i8; 19],
        );
    } else if Value::IsPromise(Local_Object::op_arrow(&raw const object) as *const Value) {
        vector_String16::__Cr_emplace_back_i8_array_ref_i8_array_ref_1084_619b3(
            &raw mut allowlist,
            c"[[PromiseState]]".as_ptr() as *const [i8; 17],
        );
        vector_String16::__Cr_emplace_back_i8_array_ref_i8_array_ref_1084_9ef28(
            &raw mut allowlist,
            c"[[PromiseResult]]".as_ptr() as *const [i8; 18],
        );
    } else if Value::IsGeneratorObject(Local_Object::op_arrow(&raw const object) as *const Value) {
        vector_String16::__Cr_emplace_back_i8_array_ref_i8_array_ref_1084_f9554(
            &raw mut allowlist,
            c"[[GeneratorState]]".as_ptr() as *const [i8; 19],
        );
    } else if Value::IsWeakRef(Local_Object::op_arrow(&raw const object) as *const Value) {
        vector_String16::__Cr_emplace_back_i8_array_ref_i8_array_ref_1084_9ef28(
            &raw mut allowlist,
            c"[[WeakRefTarget]]".as_ptr() as *const [i8; 18],
        );
    } else if Value::IsModuleNamespaceObject(Local_Object::op_arrow(&raw const object) as *const Value) {
        // Having it in the preview lets the front-end tell an unevaluated namespace
        // from an evaluated one without a second round trip.
        vector_String16::__Cr_emplace_back_i8_array_ref_i8_array_ref_1084_619b3(
            &raw mut allowlist,
            c"[[ModuleStatus]]".as_ptr() as *const [i8; 17],
        );
    }
    for mirror in rt::each(
        vector_InternalPropertyMirror::begin(&raw mut mirrors).__i_,
        vector_InternalPropertyMirror::end(&raw mut mirrors).__i_,
    ) {
        if op_eq___wrap_iter_String16_ptr_ref(
            find_1e5c(
                vector_String16::begin(&raw mut allowlist),
                vector_String16::end(&raw mut allowlist),
                &raw const (*mirror).name,
            ),
            vector_String16::end(&raw mut allowlist),
        ) {
            continue;
        }
        if *nameLimit == 0 {
            *overflow = true;
            return;
        }
        *nameLimit = (*nameLimit).wrapping_sub(1);
        vector_InternalPropertyMirror::push_back(properties, mirror);
    }
}

pub unsafe fn getPrivatePropertiesForPreview(
    context: Local_Context,
    object: Local_Object,
    nameLimit: *mut i32,
    overflow: *mut bool,
    privateProperties: *mut vector_unique_ptr_PropertyPreview,
) {
    let mut mirrors = rt::room!(vector_PrivatePropertyMirror);
    ValueMirror::getPrivateProperties(&raw mut mirrors, context, object, false);
    let _mirrors = rt::guard(&raw mut mirrors);
    for mirror in rt::each(
        vector_PrivatePropertyMirror::begin(&raw mut mirrors).__i_,
        vector_PrivatePropertyMirror::end(&raw mut mirrors).__i_,
    ) {
        let mut propertyPreview = unique_ptr_PropertyPreview::new_default_delete_PropertyPreview_0();
        let _propertyPreview = rt::guard(&raw mut propertyPreview);
        if (*mirror).value.to_bool() {
            let this_1 = (*mirror).value.op_arrow() as *const ValueMirror;
            ((**(this_1 as *const *const ValueMirror_vtable)).buildPropertyPreview)(
                this_1,
                rt::same_bytes(context),
                &raw const (*mirror).name,
                &raw mut propertyPreview,
            );
        } else {
            {
                rt::temp!(t_3, PropertyPreview_PropertyPreviewBuilder_0);
                rt::temp!(t_2, String16);
                rt::temp!(t_4, unique_ptr_PropertyPreview);
                *t_3.p() = PropertyPreview::create();
                *t_4.p() =
                    PropertyPreview_PropertyPreviewBuilder_6::build(PropertyPreview_PropertyPreviewBuilder_2::setType(
                        PropertyPreview_PropertyPreviewBuilder_0::setName(t_3.live(), &raw const (*mirror).name),
                        {
                            String16::ctor_i8_ptr(t_2.p(), *PropertyPreview_TypeEnum_Accessor.p());
                            t_2.live()
                        },
                    ));
                unique_ptr_PropertyPreview::op_assign(&raw mut propertyPreview, t_4.live())
            };
        }
        if !propertyPreview.to_bool() {
            continue;
        }
        if *nameLimit == 0 {
            *overflow = true;
            return;
        }
        *nameLimit = (*nameLimit).wrapping_sub(1);
        vector_unique_ptr_PropertyPreview::emplace_back_unique_ptr_PropertyPreview(
            privateProperties,
            &raw mut propertyPreview,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectMirror {
    pub base: ValueMirrorBase,
    pub m_description: String16,
    pub m_hasSubtype: bool,
    pub m_subtype: String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectMirror_vtable {
    pub destroy: unsafe fn(*mut ObjectMirror),
    pub delete: unsafe fn(*mut ObjectMirror),
    pub buildRemoteObject: unsafe fn(
        *mut DispatchResponse,
        *const ObjectMirror,
        usize,
        *const WrapOptions,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub buildPropertyPreview: unsafe fn(*const ObjectMirror, usize, *const String16, *mut unique_ptr_PropertyPreview),
    pub buildObjectPreview:
        unsafe fn(*const ObjectMirror, usize, bool, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub buildEntryPreview: unsafe fn(*const ObjectMirror, usize, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub v8Value: unsafe fn(*const ObjectMirror, *mut Isolate) -> Local_Value,
    pub buildDeepSerializedValue: unsafe fn(
        *mut DispatchResponse,
        *const ObjectMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr_DictionaryValue,
    ),
}

pub static ObjectMirror_VTABLE: rt::Const<(rt::VTable<ObjectMirror_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectMirror_vtable {
        destroy: ObjectMirror::dtor,
        delete: |p0| unsafe {
            ObjectMirror::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildRemoteObject: |p0, p1, p2, p3, p4| unsafe {
            ObjectMirror::buildRemoteObject(p0, p1, rt::same_bytes(p2), p3, p4)
        },
        buildPropertyPreview: |p0, p1, p2, p3| unsafe {
            ObjectMirror::buildPropertyPreview(p0, rt::same_bytes(p1), p2, p3)
        },
        buildObjectPreview: |p0, p1, p2, p3, p4, p5| unsafe {
            ObjectMirror::buildObjectPreview(p0, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        buildEntryPreview: |p0, p1, p2, p3, p4| unsafe {
            ObjectMirror::buildEntryPreview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8Value: |p0, p1| unsafe { ValueMirrorBase::v8Value(p0 as *const ValueMirrorBase, p1) },
        buildDeepSerializedValue: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            ObjectMirror::buildDeepSerializedValue(p0, p1, rt::same_bytes(p2), p3, rt::same_bytes(p4), p5, p6)
        },
    },
},));

impl ObjectMirror {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).m_subtype);
        String16::dtor(&raw mut (*this).m_description);
        ValueMirrorBase::dtor(this as *mut ValueMirrorBase);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Local_Object, description: *const String16) {
        *(this as *mut ValueMirrorBase) = ValueMirrorBase::new(Isolate::GetCurrent(), Local_Value::new_Object(value));
        (*this).base.base.vptr = &raw const ObjectMirror_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_description, description);
        (*this).m_hasSubtype = false;
        String16::ctor(&raw mut (*this).m_subtype);
    }

    #[inline]
    pub unsafe fn ctor_String16_ref(
        this: *mut Self,
        value: Local_Object,
        subtype: *const String16,
        description: *const String16,
    ) {
        *(this as *mut ValueMirrorBase) = ValueMirrorBase::new(Isolate::GetCurrent(), Local_Value::new_Object(value));
        (*this).base.base.vptr = &raw const ObjectMirror_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_description, description);
        (*this).m_hasSubtype = true;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_subtype, subtype);
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Execution was terminated".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let value: Local_Object = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, isolate).As_Object();
        if (*wrapOptions).mode == wrap_mode::kJson {
            let mut protocolValue = unique_ptr_Value::new_default_delete_Value_0();
            let _protocolValue = rt::guard(&raw mut protocolValue);
            toProtocolValue_Local_Context_Local_Value_unique_ptr_Value_ptr(
                ret,
                context,
                Local_Value::new_Object(value),
                &raw mut protocolValue,
            );
            let _response = rt::guard(ret);
            if !DispatchResponse::IsSuccess(ret) {
                _response.forget();
                return;
            }
            {
                rt::temp!(t_3, RemoteObject_RemoteObjectBuilder_0);
                rt::temp!(t_2, String16);
                rt::temp!(t_4, __Cr_unique_ptr_RemoteObject_46b3c);
                *t_3.p() = RemoteObject::create();
                *t_4.p() = RemoteObject_RemoteObjectBuilder_2::build(RemoteObject_RemoteObjectBuilder_2::setValue(
                    RemoteObject_RemoteObjectBuilder_0::setType(t_3.live(), {
                        String16::ctor_i8_ptr(t_2.p(), *RemoteObject_TypeEnum_Object.p());
                        t_2.live()
                    }),
                    unique_ptr_Value::new(&raw mut protocolValue),
                ));
                __Cr_unique_ptr_RemoteObject_46b3c::op_assign(result, t_4.live())
            };
        } else {
            {
                rt::temp!(t_7, RemoteObject_RemoteObjectBuilder_0);
                rt::temp!(t_5, String16);
                rt::temp!(t_6, String16);
                rt::temp!(t_8, __Cr_unique_ptr_RemoteObject_46b3c);
                *t_7.p() = RemoteObject::create();
                *t_8.p() =
                    RemoteObject_RemoteObjectBuilder_2::build(RemoteObject_RemoteObjectBuilder_2::setDescription(
                        RemoteObject_RemoteObjectBuilder_2::setClassName(
                            RemoteObject_RemoteObjectBuilder_0::setType(t_7.live(), {
                                String16::ctor_i8_ptr(t_5.p(), *RemoteObject_TypeEnum_Object.p());
                                t_5.live()
                            }),
                            {
                                constructorNameForObject(t_6.p(), isolate, value);
                                t_6.live()
                            },
                        ),
                        &raw const (*this).m_description,
                    ));
                __Cr_unique_ptr_RemoteObject_46b3c::op_assign(result, t_8.live())
            };
            if (*this).m_hasSubtype {
                RemoteObject::setSubtype((*result).op_arrow(), &raw const (*this).m_subtype);
            }
            if (*wrapOptions).mode == wrap_mode::kPreview {
                let mut previewValue = unique_ptr_ObjectPreview::new_default_delete_ObjectPreview_0();
                let _previewValue = rt::guard(&raw mut previewValue);
                let mut nameLimit: i32 = 5;
                let mut indexLimit: i32 = 100;
                Self::buildObjectPreview(
                    this,
                    context,
                    false,
                    &raw mut nameLimit,
                    &raw mut indexLimit,
                    &raw mut previewValue,
                );
                if Isolate::IsExecutionTerminating(isolate) {
                    {
                        rt::temp!(t_9, string);
                        string::ctor_0(t_9.p(), c"Execution was terminated".as_ptr(), rt::zeroed!(allocator_i8));
                        DispatchResponse::ServerError(ret, t_9.live());
                    }
                    return;
                }
                RemoteObject::setPreview((*result).op_arrow(), unique_ptr_ObjectPreview::new(&raw mut previewValue));
            }
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildObjectPreview(
        this: *const Self,
        context: Local_Context,
        generatePreviewForTable: bool,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        result: *mut unique_ptr_ObjectPreview,
    ) {
        Self::buildObjectPreviewInternal(this, context, false, generatePreviewForTable, nameLimit, indexLimit, result);
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local_Context,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        result: *mut unique_ptr_ObjectPreview,
    ) {
        Self::buildObjectPreviewInternal(this, context, true, false, nameLimit, indexLimit, result);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local_Context,
        name: *const String16,
        result: *mut unique_ptr_PropertyPreview,
    ) {
        {
            rt::temp!(t_4, PropertyPreview_PropertyPreviewBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr_PropertyPreview);
            *t_4.p() = PropertyPreview::create();
            *t_5.p() =
                PropertyPreview_PropertyPreviewBuilder_6::build(PropertyPreview_PropertyPreviewBuilder_6::setValue(
                    PropertyPreview_PropertyPreviewBuilder_2::setType(
                        PropertyPreview_PropertyPreviewBuilder_0::setName(t_4.live(), name),
                        {
                            String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Object.p());
                            t_1.live()
                        },
                    ),
                    {
                        abbreviateString(
                            t_2.p(),
                            &raw const (*this).m_description,
                            if String16::op_eq(&raw const (*this).m_subtype, {
                                String16::ctor_i8_ptr(t_3.p(), *RemoteObject_SubtypeEnum_Regexp.p());
                                t_3.live()
                            }) {
                                kMiddle
                            } else {
                                kEnd
                            },
                        );
                        t_2.live()
                    },
                ));
            unique_ptr_PropertyPreview::op_assign(result, t_5.live())
        };
        if (*this).m_hasSubtype {
            PropertyPreview::setSubtype((*result).op_arrow(), &raw const (*this).m_subtype);
        }
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local_Context,
        maxDepth: i32,
        additionalParameters: Local_Object,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr_DictionaryValue,
    ) {
        V8DeepSerializer::serializeV8Value_Local_Value(
            ret,
            ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent()),
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            result,
        );
    }

    #[inline]
    pub unsafe fn buildObjectPreviewInternal(
        this: *const Self,
        context: Local_Context,
        forEntry: bool,
        generatePreviewForTable: bool,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        result: *mut unique_ptr_ObjectPreview,
    ) {
        // Building the preview can run JavaScript (e.g. getters on Error objects),
        // which might terminate execution. Don't call into V8 anymore in that case,
        // since the next V8 API call would clear the pending termination exception.
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            return;
        }
        let mut properties = make_unique_8418();
        let _properties = rt::guard(&raw mut properties);
        let mut entriesPreview = unique_ptr_vector_unique_ptr_EntryPreview::new_ffdd();
        let _entriesPreview = rt::guard(&raw mut entriesPreview);
        let mut overflow: bool = false;
        let mut value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, isolate);
        while Value::IsProxy(Local_Value::op_arrow(&raw const value)) {
            value = Proxy::GetTarget(Local_Proxy::op_arrow(&value.As_Proxy()));
        }
        if Value::IsObject(Local_Value::op_arrow(&raw const value))
            && !Value::IsProxy(Local_Value::op_arrow(&raw const value))
        {
            let objectForPreview: Local_Object = value.As_Object();
            let mut internalProperties = vector_InternalPropertyMirror::new();
            let _internalProperties = rt::guard(&raw mut internalProperties);
            getInternalPropertiesForPreview(
                context,
                objectForPreview,
                nameLimit,
                &raw mut overflow,
                &raw mut internalProperties,
            );
            if Isolate::IsExecutionTerminating(isolate) {
                return;
            }
            let mut i: usize = 0;
            while i < vector_InternalPropertyMirror::size(&raw const internalProperties) {
                {
                    let mut propertyPreview = unique_ptr_PropertyPreview::new_default_delete_PropertyPreview_0();
                    let _propertyPreview = rt::guard(&raw mut propertyPreview);
                    let this_1 = (*vector_InternalPropertyMirror::op_index(&raw mut internalProperties, i))
                        .value
                        .op_arrow() as *const ValueMirror;
                    ((**(this_1 as *const *const ValueMirror_vtable)).buildPropertyPreview)(
                        this_1,
                        rt::same_bytes(context),
                        &raw const (*vector_InternalPropertyMirror::op_index(&raw mut internalProperties, i)).name,
                        &raw mut propertyPreview,
                    );
                    if propertyPreview.to_bool() {
                        vector_unique_ptr_PropertyPreview::emplace_back_unique_ptr_PropertyPreview(
                            properties.op_arrow(),
                            &raw mut propertyPreview,
                        );
                    }
                }
                i = i.wrapping_add(1);
            }
            getPrivatePropertiesForPreview(context, objectForPreview, nameLimit, &raw mut overflow, properties.get());
            if Isolate::IsExecutionTerminating(isolate) {
                return;
            }
            let mut mirrors = vector_PropertyMirror::new();
            let _mirrors = rt::guard(&raw mut mirrors);
            if getPropertiesForPreview(
                context,
                objectForPreview,
                nameLimit,
                indexLimit,
                &raw mut overflow,
                &raw mut mirrors,
            ) {
                let mut i: usize = 0;
                while i < vector_PropertyMirror::size(&raw const mirrors) {
                    {
                        let mut preview = unique_ptr_PropertyPreview::new_default_delete_PropertyPreview_0();
                        let _preview = rt::guard(&raw mut preview);
                        let mut valuePreview = unique_ptr_ObjectPreview::new_default_delete_ObjectPreview_0();
                        let _valuePreview = rt::guard(&raw mut valuePreview);
                        if (*vector_PropertyMirror::op_index(&raw mut mirrors, i)).value.to_bool() {
                            let this_2 = (*vector_PropertyMirror::op_index(&raw mut mirrors, i)).value.op_arrow()
                                as *const ValueMirror;
                            ((**(this_2 as *const *const ValueMirror_vtable)).buildPropertyPreview)(
                                this_2,
                                rt::same_bytes(context),
                                &raw const (*vector_PropertyMirror::op_index(&raw mut mirrors, i)).name,
                                &raw mut preview,
                            );
                            if generatePreviewForTable {
                                let mut tableLimit: i32 = 1000;
                                let this_3 = (*vector_PropertyMirror::op_index(&raw mut mirrors, i)).value.op_arrow()
                                    as *const ValueMirror;
                                ((**(this_3 as *const *const ValueMirror_vtable)).buildObjectPreview)(
                                    this_3,
                                    rt::same_bytes(context),
                                    false,
                                    &raw mut tableLimit,
                                    &raw mut tableLimit,
                                    &raw mut valuePreview,
                                );
                            }
                        } else {
                            {
                                rt::temp!(t_5, PropertyPreview_PropertyPreviewBuilder_0);
                                rt::temp!(t_4, String16);
                                rt::temp!(t_6, unique_ptr_PropertyPreview);
                                *t_5.p() = PropertyPreview::create();
                                *t_6.p() = PropertyPreview_PropertyPreviewBuilder_6::build(
                                    PropertyPreview_PropertyPreviewBuilder_2::setType(
                                        PropertyPreview_PropertyPreviewBuilder_0::setName(
                                            t_5.live(),
                                            &raw const (*vector_PropertyMirror::op_index(&raw mut mirrors, i)).name,
                                        ),
                                        {
                                            String16::ctor_i8_ptr(t_4.p(), *PropertyPreview_TypeEnum_Accessor.p());
                                            t_4.live()
                                        },
                                    ),
                                );
                                unique_ptr_PropertyPreview::op_assign(&raw mut preview, t_6.live())
                            };
                        }
                        if valuePreview.to_bool() {
                            PropertyPreview::setValuePreview(
                                preview.op_arrow(),
                                unique_ptr_ObjectPreview::new(&raw mut valuePreview),
                            );
                        }
                        vector_unique_ptr_PropertyPreview::emplace_back_unique_ptr_PropertyPreview(
                            properties.op_arrow(),
                            &raw mut preview,
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
            if Isolate::IsExecutionTerminating(isolate) {
                return;
            }
            let mut entries = vector_EntryMirror::new();
            let _entries = rt::guard(&raw mut entries);
            if EntryMirror::getEntries(context, objectForPreview, 5, &raw mut overflow, &raw mut entries) {
                if forEntry {
                    overflow = true;
                } else {
                    unique_ptr_vector_unique_ptr_EntryPreview::op_assign(
                        &raw mut entriesPreview,
                        &mut rt::scoped(make_unique_vector_unique_ptr_EntryPreview_0()).0,
                    );
                    for entry in rt::each(
                        vector_EntryMirror::begin(&raw mut entries).__i_,
                        vector_EntryMirror::end(&raw mut entries).__i_,
                    ) {
                        let mut valuePreview = unique_ptr_ObjectPreview::new_default_delete_ObjectPreview_0();
                        let _valuePreview_2 = rt::guard(&raw mut valuePreview);
                        let this_7 = (*entry).value.op_arrow() as *const ValueMirror;
                        ((**(this_7 as *const *const ValueMirror_vtable)).buildEntryPreview)(
                            this_7,
                            rt::same_bytes(context),
                            nameLimit,
                            indexLimit,
                            &raw mut valuePreview,
                        );
                        if !valuePreview.to_bool() {
                            continue;
                        }
                        let mut keyPreview = unique_ptr_ObjectPreview::new_default_delete_ObjectPreview_0();
                        let _keyPreview = rt::guard(&raw mut keyPreview);
                        if (*entry).key.to_bool() {
                            let this_8 = (*entry).key.op_arrow() as *const ValueMirror;
                            ((**(this_8 as *const *const ValueMirror_vtable)).buildEntryPreview)(
                                this_8,
                                rt::same_bytes(context),
                                nameLimit,
                                indexLimit,
                                &raw mut keyPreview,
                            );
                            if !keyPreview.to_bool() {
                                continue;
                            }
                        }
                        let mut entryPreview =
                            EntryPreview_EntryPreviewBuilder_2::build(EntryPreview_EntryPreviewBuilder_0::setValue(
                                &mut rt::scoped(EntryPreview::create()).0,
                                unique_ptr_ObjectPreview::new(&raw mut valuePreview),
                            ));
                        let _entryPreview = rt::guard(&raw mut entryPreview);
                        if keyPreview.to_bool() {
                            EntryPreview::setKey(
                                entryPreview.op_arrow(),
                                unique_ptr_ObjectPreview::new(&raw mut keyPreview),
                            );
                        }
                        vector_unique_ptr_EntryPreview::emplace_back_unique_ptr_EntryPreview(
                            entriesPreview.op_arrow(),
                            &raw mut entryPreview,
                        );
                    }
                }
            }
            if Isolate::IsExecutionTerminating(isolate) {
                return;
            }
        }
        {
            rt::temp!(t_10, ObjectPreview_ObjectPreviewBuilder_0);
            rt::temp!(t_9, String16);
            rt::temp!(t_11, unique_ptr_ObjectPreview);
            *t_10.p() = ObjectPreview::create();
            *t_11.p() =
                ObjectPreview_ObjectPreviewBuilder_14::build(ObjectPreview_ObjectPreviewBuilder_6::setProperties(
                    ObjectPreview_ObjectPreviewBuilder_2::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder_2::setDescription(
                            ObjectPreview_ObjectPreviewBuilder_0::setType(t_10.live(), {
                                String16::ctor_i8_ptr(t_9.p(), *RemoteObject_TypeEnum_Object.p());
                                t_9.live()
                            }),
                            &raw const (*this).m_description,
                        ),
                        overflow,
                    ),
                    unique_ptr_1129::new(&raw mut properties),
                ));
            unique_ptr_ObjectPreview::op_assign(result, t_11.live())
        };
        if (*this).m_hasSubtype {
            ObjectPreview::setSubtype((*result).op_arrow(), &raw const (*this).m_subtype);
        }
        if entriesPreview.to_bool() {
            ObjectPreview::setEntries(
                (*result).op_arrow(),
                unique_ptr_vector_unique_ptr_EntryPreview::new(&raw mut entriesPreview),
            );
        }
    }
}

pub unsafe fn nativeGetterCallback(info: *const FunctionCallbackInfo_Value) {
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    let mut name = Local_Value::new();
    let mut object = Local_Value::new();
    {
        let mut throwJs = rt::room!(Isolate_DisallowJavascriptExecutionScope);
        Isolate_DisallowJavascriptExecutionScope::ctor(
            &raw mut throwJs,
            isolate,
            Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
        );
        let _throwJs = rt::guard(&raw mut throwJs);
        let data: Local_Array = FunctionCallbackInfo_Value::DataV2(info).As_Value().As_Array();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get(Local_Array::op_arrow(&raw const data) as *mut Object, context, 0),
            &raw mut name,
        ) {
            return;
        }
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get(Local_Array::op_arrow(&raw const data) as *mut Object, context, 1),
            &raw mut object,
        ) || !Value::IsObject(Local_Value::op_arrow(&raw const object))
        {
            return;
        }
    }
    let mut value = Local_Value::new();
    if !MaybeLocal_Value::ToLocal_Value(
        &Object::Get_Local_Context_Local_Value(Local_Object::op_arrow(&object.As_Object()), context, name),
        &raw mut value,
    ) {
        return;
    }
    ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), value);
}

pub unsafe fn createNativeGetter(
    context: Local_Context,
    object: Local_Value,
    name: Local_Name,
) -> unique_ptr_ValueMirror {
    let isolate = Isolate::GetCurrent();
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    let data = Array::New(isolate, 2);
    if createDataProperty(context, data, 0, Local_Value::new_Name(name)).IsNothing() {
        return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if createDataProperty(context, data, 1, object).IsNothing() {
        return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    let mut function = Local_Function::new();
    if !MaybeLocal_Function::ToLocal_Function(
        &Function::New(
            context,
            Some(nativeGetterCallback),
            Local_Data::new_Array(data),
            0,
            constructor_behavior::kThrow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut function,
    ) {
        return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    ValueMirror::create(context, Local_Value::new_Function(function))
}

pub unsafe fn nativeSetterCallback(info: *const FunctionCallbackInfo_Value) {
    if FunctionCallbackInfo_Value::Length(info) < 1 {
        return;
    }
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    let context = Isolate::GetCurrentContext(isolate);
    let mut name = Local_Value::new();
    let mut object = Local_Value::new();
    {
        let mut throwJs = rt::room!(Isolate_DisallowJavascriptExecutionScope);
        Isolate_DisallowJavascriptExecutionScope::ctor(
            &raw mut throwJs,
            isolate,
            Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
        );
        let _throwJs = rt::guard(&raw mut throwJs);
        let data: Local_Array = FunctionCallbackInfo_Value::DataV2(info).As_Value().As_Array();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get(Local_Array::op_arrow(&raw const data) as *mut Object, context, 0),
            &raw mut name,
        ) {
            return;
        }
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get(Local_Array::op_arrow(&raw const data) as *mut Object, context, 1),
            &raw mut object,
        ) || !Value::IsObject(Local_Value::op_arrow(&raw const object))
        {
            return;
        }
    }
    if !Object::Set_Local_Context_Local_Value_Local_Value(
        Local_Object::op_arrow(&object.As_Object()),
        context,
        name,
        FunctionCallbackInfo_Value::op_index(info, 0),
    )
    .IsNothing()
    {}
}

pub unsafe fn createNativeSetter(
    context: Local_Context,
    object: Local_Value,
    name: Local_Name,
) -> unique_ptr_ValueMirror {
    let isolate = Isolate::GetCurrent();
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    let data = Array::New(isolate, 2);
    if createDataProperty(context, data, 0, Local_Value::new_Name(name)).IsNothing() {
        return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if createDataProperty(context, data, 1, object).IsNothing() {
        return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    let mut function = Local_Function::new();
    if !MaybeLocal_Function::ToLocal_Function(
        &Function::New(
            context,
            Some(nativeSetterCallback),
            Local_Data::new_Array(data),
            1,
            constructor_behavior::kThrow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut function,
    ) {
        return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    ValueMirror::create(context, Local_Value::new_Function(function))
}

pub unsafe fn doesAttributeHaveObservableSideEffectOnGet(
    context: Local_Context,
    object: Local_Object,
    name: Local_Name,
) -> bool {
    // TODO(dgozman): we should remove this, annotate more embedder properties as
    // side-effect free, and call all getters which do not produce side effects.
    if !Value::IsString(Local_Name::op_arrow(&raw const name) as *const Value) {
        return false;
    }
    let isolate = Isolate::GetCurrent();
    if {
        rt::temp!(t_1, String16);
        !String_::StringEquals(
            Local_String_::op_arrow(&name.As_String_()),
            toV8String(isolate, {
                String16::ctor_i8_ptr(t_1.p(), c"body".as_ptr());
                t_1.live()
            }),
        )
    } {
        return false;
    }
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    let mut request = Local_Value::new();
    if {
        rt::temp!(t_2, String16);
        MaybeLocal_Value::ToLocal_Value(
            &Object::GetRealNamedProperty(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Name::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_2.p(), c"Request".as_ptr());
                    t_2.live()
                })),
            ),
            &raw mut request,
        )
    } {
        if Value::IsObject(Local_Value::op_arrow(&raw const request))
            && Value::InstanceOf(Local_Object::op_arrow(&raw const object) as *mut Value, context, request.As_Object())
                .FromMaybe(&false)
        {
            return true;
        }
    }
    if TryCatch::HasCaught(&raw const tryCatch) {
        if TryCatch::HasTerminated(&raw const tryCatch) {
            return true;
        }
        TryCatch::Reset(&raw mut tryCatch);
    }
    let mut response = Local_Value::new();
    if {
        rt::temp!(t_3, String16);
        MaybeLocal_Value::ToLocal_Value(
            &Object::GetRealNamedProperty(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Name::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_3.p(), c"Response".as_ptr());
                    t_3.live()
                })),
            ),
            &raw mut response,
        )
    } {
        if Value::IsObject(Local_Value::op_arrow(&raw const response))
            && Value::InstanceOf(Local_Object::op_arrow(&raw const object) as *mut Value, context, response.As_Object())
                .FromMaybe(&false)
        {
            return true;
        }
    }
    TryCatch::HasTerminated(&raw const tryCatch)
}

impl ValueMirror {
    pub unsafe fn dtor(this: *mut Self) { (*this).vptr = &raw const ValueMirror_VTABLE.0.0.slots as *const rt::Table; }

    // static
    pub unsafe fn getProperties(
        context: Local_Context,
        mut object: Local_Object,
        ownProperties: bool,
        accessorPropertiesOnly: bool,
        nonIndexedPropertiesOnly: bool,
        accumulator: *mut ValueMirror_PropertyAccumulator,
    ) -> bool {
        let isolate = Isolate::GetCurrent();
        // Don't call into V8 when execution is terminating, since that would clear
        // the pending termination exception (and PropertyIterator::Create() would
        // fail without throwing).
        if Isolate::IsExecutionTerminating(isolate) {
            return false;
        }
        let mut tryCatch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut tryCatch, isolate);
        let _tryCatch = rt::guard(&raw mut tryCatch);
        let mut set = Set::New(isolate);
        let mut microtasksScope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(&raw mut microtasksScope);
        let internalType = v8InternalValueTypeFrom(context, Local_Value::new_Object(object));
        if internalType == v8_internal_value_type::kScope {
            let mut value = Local_Value::new();
            if {
                rt::temp!(t_1, String16);
                !MaybeLocal_Value::ToLocal_Value(
                    &Object::Get_Local_Context_Local_Value(
                        Local_Object::op_arrow(&raw const object),
                        context,
                        Local_Value::new_String_(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_1.p(), c"object".as_ptr());
                            t_1.live()
                        })),
                    ),
                    &raw mut value,
                ) || !Value::IsObject(Local_Value::op_arrow(&raw const value))
            } {
                return false;
            } else {
                object = value.As_Object();
            }
        }
        if internalType == v8_internal_value_type::kScopeList
            || internalType == v8_internal_value_type::kPrivateMethodList
        {
            if {
                rt::temp!(t_2, String16);
                !MaybeLocal_Set::ToLocal_Set(
                    &Set::Add(
                        Local_Set::op_arrow(&raw const set),
                        context,
                        Local_Value::new_String_(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_2.p(), c"length".as_ptr());
                            t_2.live()
                        })),
                    ),
                    &raw mut set,
                )
            } {
                return false;
            }
        }
        let mut iterator = PropertyIterator::Create(context, object, nonIndexedPropertiesOnly);
        let _iterator = rt::guard(&raw mut iterator);
        if !iterator.to_bool() {
            rt::check!(TryCatch::HasCaught(&raw const tryCatch), V8_Fatal, c"tryCatch.HasCaught()");
            return false;
        }
        while !{
            let this_3 = iterator.op_arrow() as *const PropertyIterator;
            DebugPropertyIterator::Done(this_3 as *const DebugPropertyIterator)
        } {
            let this_4 = iterator.op_arrow();
            let isOwn: bool = DebugPropertyIterator::is_own(this_4 as *mut DebugPropertyIterator);
            if !isOwn && ownProperties {
                break;
            }
            let this_5 = iterator.op_arrow() as *const PropertyIterator;
            let v8Name: Local_Name = DebugPropertyIterator::name(this_5 as *const DebugPropertyIterator);
            let result = Set::Has(Local_Set::op_arrow(&raw const set), context, Local_Value::new_Name(v8Name));
            if result.IsNothing() {
                return false;
            }
            if Maybe_bool::FromJust_const(&raw const result) {
                let this_6 = iterator.op_arrow();
                if !DebugPropertyIterator::Advance(this_6 as *mut DebugPropertyIterator).FromMaybe(&false) {
                    rt::check!(TryCatch::HasCaught(&raw const tryCatch), V8_Fatal, c"tryCatch.HasCaught()");
                    return false;
                }
                continue;
            }
            if !MaybeLocal_Set::ToLocal_Set(
                &Set::Add(Local_Set::op_arrow(&raw const set), context, Local_Value::new_Name(v8Name)),
                &raw mut set,
            ) {
                return false;
            }
            let mut name = rt::room!(String16);
            String16::ctor(&raw mut name);
            let _name = rt::guard(&raw mut name);
            let mut symbolMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
            let _symbolMirror = rt::guard(&raw mut symbolMirror);
            if Value::IsString(Local_Name::op_arrow(&raw const v8Name) as *const Value) {
                {
                    rt::temp!(t_7, String16);
                    toProtocolString(t_7.p(), isolate, v8Name.As_String_());
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut name, t_7.live())
                };
            } else {
                let symbol: Local_Symbol = v8Name.As_Symbol();
                {
                    rt::temp!(t_8, String16);
                    descriptionForSymbol(t_8.p(), context, symbol);
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut name, t_8.live())
                };
                unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                    &raw mut symbolMirror,
                    &mut rt::scoped(Self::create(context, Local_Value::new_Symbol(symbol))).0,
                );
            }
            let mut attributes: PropertyAttribute = 0;
            let mut valueMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
            let _valueMirror = rt::guard(&raw mut valueMirror);
            let mut getterMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
            let _getterMirror = rt::guard(&raw mut getterMirror);
            let mut setterMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
            let _setterMirror = rt::guard(&raw mut setterMirror);
            let mut exceptionMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
            let _exceptionMirror = rt::guard(&raw mut exceptionMirror);
            let mut writable: bool = false;
            let mut enumerable: bool = false;
            let mut configurable: bool = false;
            let mut isAccessorProperty: bool = false;
            let mut tryCatchAttributes = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut tryCatchAttributes, isolate);
            let _tryCatchAttributes = rt::guard(&raw mut tryCatchAttributes);
            let this_9 = iterator.op_arrow();
            if !Maybe_PropertyAttribute::To(
                &DebugPropertyIterator::attributes(this_9 as *mut DebugPropertyIterator),
                &raw mut attributes,
            ) {
                unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                    &raw mut exceptionMirror,
                    &mut rt::scoped(Self::create(context, TryCatch::Exception(&raw const tryCatchAttributes))).0,
                );
            } else {
                let this_10 = iterator.op_arrow();
                if DebugPropertyIterator::is_native_accessor(this_10 as *mut DebugPropertyIterator) {
                    let this_11 = iterator.op_arrow();
                    if DebugPropertyIterator::has_native_getter(this_11 as *mut DebugPropertyIterator) {
                        unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                            &raw mut getterMirror,
                            &mut rt::scoped(createNativeGetter(context, Local_Value::new_Object(object), v8Name)).0,
                        );
                    }
                    let this_12 = iterator.op_arrow();
                    if DebugPropertyIterator::has_native_setter(this_12 as *mut DebugPropertyIterator) {
                        unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                            &raw mut setterMirror,
                            &mut rt::scoped(createNativeSetter(context, Local_Value::new_Object(object), v8Name)).0,
                        );
                    }
                    writable = (attributes as i32 & ReadOnly as i32) == 0;
                    enumerable = (attributes as i32 & DontEnum as i32) == 0;
                    configurable = (attributes as i32 & DontDelete as i32) == 0;
                    isAccessorProperty = getterMirror.to_bool() || setterMirror.to_bool();
                } else {
                    let mut tryCatchDescriptor = rt::room!(TryCatch);
                    TryCatch::ctor(&raw mut tryCatchDescriptor, isolate);
                    let _tryCatchDescriptor = rt::guard(&raw mut tryCatchDescriptor);
                    let mut descriptor = PropertyDescriptor::new();
                    let this_13 = iterator.op_arrow();
                    if !Maybe_PropertyDescriptor::To(
                        &DebugPropertyIterator::descriptor(this_13 as *mut DebugPropertyIterator),
                        &raw mut descriptor,
                    ) {
                        unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                            &raw mut exceptionMirror,
                            &mut rt::scoped(Self::create(context, TryCatch::Exception(&raw const tryCatchDescriptor)))
                                .0,
                        );
                    } else {
                        writable = if descriptor.has_writable() { descriptor.writable() } else { false };
                        enumerable = if descriptor.has_enumerable() { descriptor.enumerable() } else { false };
                        configurable = if descriptor.has_configurable() { descriptor.configurable() } else { false };
                        if !descriptor.value.base.base.IsEmpty() {
                            unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                                &raw mut valueMirror,
                                &mut rt::scoped(Self::create(context, descriptor.value)).0,
                            );
                        }
                        let mut getterFunction = Local_Function::new();
                        if !descriptor.get.base.base.IsEmpty() {
                            let get = descriptor.get;
                            unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                                &raw mut getterMirror,
                                &mut rt::scoped(Self::create(context, get)).0,
                            );
                            if Value::IsFunction(Local_Value::op_arrow(&raw const get)) {
                                getterFunction = get.As_Function();
                            }
                        }
                        if !descriptor.set.base.base.IsEmpty() {
                            unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                                &raw mut setterMirror,
                                &mut rt::scoped(Self::create(context, descriptor.set)).0,
                            );
                        }
                        isAccessorProperty = getterMirror.to_bool() || setterMirror.to_bool();
                        if {
                            rt::temp!(t_14, String16);
                            String16::ctor_i8_ptr(t_14.p(), c"__proto__".as_ptr());
                            String16::op_ne(&raw const name, t_14.live())
                                && !getterFunction.base.base.IsEmpty()
                                && isBuiltinGetter(getterFunction)
                                && !doesAttributeHaveObservableSideEffectOnGet(context, object, v8Name)
                        } {
                            let mut tryCatchFunction = rt::room!(TryCatch);
                            TryCatch::ctor(&raw mut tryCatchFunction, isolate);
                            let _tryCatchFunction = rt::guard(&raw mut tryCatchFunction);
                            let mut value = Local_Value::new();
                            if MaybeLocal_Value::ToLocal_Value(
                                &Object::Get_Local_Context_Local_Value(
                                    Local_Object::op_arrow(&raw const object),
                                    context,
                                    Local_Value::new_Name(v8Name),
                                ),
                                &raw mut value,
                            ) {
                                if Value::IsPromise(Local_Value::op_arrow(&raw const value))
                                    && Promise::State(Local_Promise::op_arrow(&value.As_Promise())) as i32
                                        == Promise::kRejected as i32
                                {
                                    Promise::MarkAsHandled(Local_Promise::op_arrow(&value.As_Promise()));
                                } else {
                                    unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                                        &raw mut valueMirror,
                                        &mut rt::scoped(Self::create(context, value)).0,
                                    );
                                    unique_ptr_ValueMirror::op_assign(
                                        &raw mut setterMirror,
                                        std::ptr::null_mut::<rt::c_void>(),
                                    );
                                    unique_ptr_ValueMirror::op_assign(
                                        &raw mut getterMirror,
                                        std::ptr::null_mut::<rt::c_void>(),
                                    );
                                }
                            }
                        }
                    }
                }
            }
            // Creating the mirrors can run JavaScript, which might terminate
            // execution. Don't call into V8 anymore in that case, since the next V8
            // API call would clear the pending termination exception.
            if Isolate::IsExecutionTerminating(isolate) {
                return false;
            }
            if accessorPropertiesOnly && !isAccessorProperty {
                continue;
            }
            let mut mirror = rt::room!(PropertyMirror);
            String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut mirror.name, &raw const name);
            mirror.writable = writable;
            mirror.configurable = configurable;
            mirror.enumerable = enumerable;
            mirror.isOwn = isOwn;
            let this_15 = iterator.op_arrow();
            mirror.isIndex = DebugPropertyIterator::is_array_index(this_15 as *mut DebugPropertyIterator);
            mirror.isSynthetic = isAccessorProperty && valueMirror.to_bool();
            mirror.value = unique_ptr_ValueMirror::new(&raw mut valueMirror);
            mirror.getter = unique_ptr_ValueMirror::new(&raw mut getterMirror);
            mirror.setter = unique_ptr_ValueMirror::new(&raw mut setterMirror);
            mirror.symbol = unique_ptr_ValueMirror::new(&raw mut symbolMirror);
            mirror.exception = unique_ptr_ValueMirror::new(&raw mut exceptionMirror);
            let _mirror = rt::guard(&raw mut mirror);
            if {
                rt::temp!(t_16, PropertyMirror);
                !((**(accumulator as *const *const ValueMirror_PropertyAccumulator_vtable)).Add)(accumulator, {
                    PropertyMirror::ctor(t_16.p(), &raw mut mirror);
                    t_16.live()
                })
            } {
                return true;
            }
            let this_17 = iterator.op_arrow();
            if !DebugPropertyIterator::Advance(this_17 as *mut DebugPropertyIterator).FromMaybe(&false) {
                rt::check!(
                    TryCatch::HasCaught(&raw const tryCatchAttributes),
                    V8_Fatal,
                    c"tryCatchAttributes.HasCaught()"
                );
                return false;
            }
        }
        true
    }

    // static
    pub unsafe fn getInternalProperties(
        context: Local_Context,
        object: Local_Object,
        mirrors: *mut vector_InternalPropertyMirror,
    ) {
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            return;
        }
        let mut microtasksScope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(&raw mut microtasksScope);
        let mut tryCatch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut tryCatch, isolate);
        let _tryCatch = rt::guard(&raw mut tryCatch);
        if Value::IsFunction(Local_Object::op_arrow(&raw const object) as *const Value) {
            let function: Local_Function = object.As_Function();
            let mut location = LocationMirror::create(function);
            let _location = rt::guard(&raw mut location);
            if location.to_bool() {
                {
                    rt::temp!(t_1, InternalPropertyMirror);
                    let v_2 = t_1.p();
                    String16::ctor_i8_ptr(&raw mut (*v_2).name, c"[[FunctionLocation]]".as_ptr());
                    (*v_2).value = unique_ptr_ValueMirror::new_LocationMirror_3fff(&raw mut location);
                    vector_InternalPropertyMirror::emplace_back_InternalPropertyMirror(mirrors, t_1.live())
                };
            }
            if Value::IsGeneratorFunction(Local_Function::op_arrow(&raw const function) as *const Value) {
                {
                    rt::temp!(t_3, InternalPropertyMirror);
                    let v_4 = t_3.p();
                    String16::ctor_i8_ptr(&raw mut (*v_4).name, c"[[IsGenerator]]".as_ptr());
                    (*v_4).value = Self::create(context, Local_Value::new_Boolean(True(Isolate::GetCurrent())));
                    vector_InternalPropertyMirror::emplace_back_InternalPropertyMirror(mirrors, t_3.live())
                };
            }
        }
        if Value::IsGeneratorObject(Local_Object::op_arrow(&raw const object) as *const Value) {
            let mut location = LocationMirror::createForGenerator(object);
            let _location_2 = rt::guard(&raw mut location);
            if location.to_bool() {
                {
                    rt::temp!(t_5, InternalPropertyMirror);
                    let v_6 = t_5.p();
                    String16::ctor_i8_ptr(&raw mut (*v_6).name, c"[[GeneratorLocation]]".as_ptr());
                    (*v_6).value = unique_ptr_ValueMirror::new_LocationMirror_3fff(&raw mut location);
                    vector_InternalPropertyMirror::emplace_back_InternalPropertyMirror(mirrors, t_5.live())
                };
            }
        }
        if Isolate::IsExecutionTerminating(isolate) {
            return;
        }
        let debugger = V8InspectorImpl::debugger(GetInspector(isolate) as *mut V8InspectorImpl);
        let mut properties = Local_Array::new();
        if MaybeLocal_Array::ToLocal_Array(
            &V8Debugger::internalProperties(debugger, context, Local_Value::new_Object(object)),
            &raw mut properties,
        ) {
            if Isolate::IsExecutionTerminating(isolate) {
                return;
            }
            let mut i: u32 = 0;
            while i < Array::Length(Local_Array::op_arrow(&raw const properties)) {
                'next: {
                    if Isolate::IsExecutionTerminating(isolate) {
                        return;
                    }
                    let mut name = Local_Value::new();
                    if !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get(Local_Array::op_arrow(&raw const properties) as *mut Object, context, i),
                        &raw mut name,
                    ) || !Value::IsString(Local_Value::op_arrow(&raw const name))
                    {
                        TryCatch::Reset(&raw mut tryCatch);
                        if Isolate::IsExecutionTerminating(isolate) {
                            return;
                        }
                        break 'next;
                    }
                    if Isolate::IsExecutionTerminating(isolate) {
                        return;
                    }
                    let mut value = Local_Value::new();
                    if !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get(
                            Local_Array::op_arrow(&raw const properties) as *mut Object,
                            context,
                            i.wrapping_add(1),
                        ),
                        &raw mut value,
                    ) {
                        TryCatch::Reset(&raw mut tryCatch);
                        if Isolate::IsExecutionTerminating(isolate) {
                            return;
                        }
                        break 'next;
                    }
                    if Isolate::IsExecutionTerminating(isolate) {
                        return;
                    }
                    let mut wrapper = Self::create(context, value);
                    let _wrapper = rt::guard(&raw mut wrapper);
                    // Creating the mirror can run JavaScript, which might terminate
                    // execution. Don't call into V8 anymore in that case, since the next V8
                    // API call would clear the pending termination exception.
                    if Isolate::IsExecutionTerminating(isolate) {
                        return;
                    }
                    if wrapper.to_bool() {
                        {
                            rt::temp!(t_7, InternalPropertyMirror);
                            let v_8 = t_7.p();
                            toProtocolStringWithTypeCheck(&raw mut (*v_8).name, Isolate::GetCurrent(), name);
                            (*v_8).value = unique_ptr_ValueMirror::new(&raw mut wrapper);
                            vector_InternalPropertyMirror::emplace_back_InternalPropertyMirror(mirrors, t_7.live())
                        };
                    }
                }
                i = i.wrapping_add(2);
            }
        }
    }

    // static
    pub unsafe fn getPrivateProperties(
        ret: *mut vector_PrivatePropertyMirror,
        context: Local_Context,
        object: Local_Object,
        accessorPropertiesOnly: bool,
    ) {
        let mut mirrors = vector_PrivatePropertyMirror::new();
        let _mirrors = rt::guard(&raw mut mirrors);
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            *ret = vector_PrivatePropertyMirror::new_vector_PrivatePropertyMirror_ref(&raw mut mirrors);
            return;
        }
        let mut microtasksScope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(&raw mut microtasksScope);
        let mut tryCatch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut tryCatch, isolate);
        let _tryCatch = rt::guard(&raw mut tryCatch);
        let mut names = LocalVector_Value::new(isolate);
        let _names = rt::guard(&raw mut names);
        let mut values = LocalVector_Value::new(isolate);
        let _values = rt::guard(&raw mut values);
        let filter: i32 = private_member_filter::kPrivateAccessors | private_member_filter::kPrivateFields;
        if !GetPrivateMembers(context, object, filter, &raw mut names, &raw mut values) {
            *ret = vector_PrivatePropertyMirror::new_vector_PrivatePropertyMirror_ref(&raw mut mirrors);
            return;
        }
        let len = LocalVector_Value::size(&raw const values);
        for i in 0..len {
            let name = *LocalVector_Value::op_index(&raw mut names, i);
            let value = *LocalVector_Value::op_index(&raw mut values, i);
            let mut valueMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
            let _valueMirror = rt::guard(&raw mut valueMirror);
            let mut getterMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
            let _getterMirror = rt::guard(&raw mut getterMirror);
            let mut setterMirror = unique_ptr_ValueMirror::new_default_delete_ValueMirror_0();
            let _setterMirror = rt::guard(&raw mut setterMirror);
            if AccessorPair::IsAccessorPair(value) {
                let accessors: Local_AccessorPair = value.As_AccessorPair();
                let getter = AccessorPair::getter(Local_AccessorPair::op_arrow(&raw const accessors));
                let setter = AccessorPair::setter(Local_AccessorPair::op_arrow(&raw const accessors));
                if !Value::IsNull(Local_Value::op_arrow(&raw const getter)) {
                    unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                        &raw mut getterMirror,
                        &mut rt::scoped(Self::create(context, getter)).0,
                    );
                    if Isolate::IsExecutionTerminating(isolate) {
                        *ret = vector_PrivatePropertyMirror::new();
                        return;
                    }
                }
                if !Value::IsNull(Local_Value::op_arrow(&raw const setter)) {
                    unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                        &raw mut setterMirror,
                        &mut rt::scoped(Self::create(context, setter)).0,
                    );
                    if Isolate::IsExecutionTerminating(isolate) {
                        *ret = vector_PrivatePropertyMirror::new();
                        return;
                    }
                }
            } else if accessorPropertiesOnly {
                continue;
            } else {
                unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                    &raw mut valueMirror,
                    &mut rt::scoped(Self::create(context, value)).0,
                );
                if Isolate::IsExecutionTerminating(isolate) {
                    *ret = vector_PrivatePropertyMirror::new();
                    return;
                }
            }
            // Creating the mirrors can run JavaScript, which might terminate
            // execution. Don't call into V8 anymore in that case, since the next V8
            // API call would clear the pending termination exception.
            if Isolate::IsExecutionTerminating(isolate) {
                *ret = vector_PrivatePropertyMirror::new();
                return;
            }
            {
                rt::temp!(t_1, PrivatePropertyMirror);
                let v_2 = t_1.p();
                toProtocolStringWithTypeCheck(&raw mut (*v_2).name, Isolate::GetCurrent(), name);
                (*v_2).value = unique_ptr_ValueMirror::new(&raw mut valueMirror);
                (*v_2).getter = unique_ptr_ValueMirror::new(&raw mut getterMirror);
                (*v_2).setter = unique_ptr_ValueMirror::new(&raw mut setterMirror);
                vector_PrivatePropertyMirror::emplace_back_PrivatePropertyMirror(&raw mut mirrors, t_1.live())
            };
        }
        *ret = vector_PrivatePropertyMirror::new_vector_PrivatePropertyMirror_ref(&raw mut mirrors);
    }
}

pub unsafe fn clientMirror(
    context: Local_Context,
    value: Local_Object,
    subtype: *const String16,
) -> unique_ptr_ValueMirror {
    let this_1 = clientFor(context);
    let mut descriptionForValueSubtype: unique_ptr_StringBuffer =
        ((**(this_1 as *const *const V8InspectorClient_vtable)).descriptionForValueSubtype)(
            this_1,
            rt::same_bytes(context),
            rt::same_bytes(Local_Value::new_Object(value)),
        );
    let _descriptionForValueSubtype = rt::guard(&raw mut descriptionForValueSubtype);
    if descriptionForValueSubtype.to_bool() {
        return {
            let mut t_7 = rt::room!(StringView);
            rt::temp!(t_4, String16);
            rt::temp!(t_8, unique_ptr_ObjectMirror);
            toString16(t_4.p(), {
                let this_5 = descriptionForValueSubtype.op_arrow() as *const StringBuffer;
                t_7 = ((**(this_5 as *const *const StringBuffer_vtable)).string)(this_5);
                &raw const t_7
            });
            let a_6 = t_4.live();
            *t_8.p() = make_unique_ObjectMirror_e788(value, subtype, a_6);
            unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_8.live())
        };
    }
    if {
        rt::temp!(t_9, String16);
        String16::ctor_i8_ptr(t_9.p(), c"error".as_ptr());
        String16::op_eq(subtype, t_9.live())
    } {
        let mut description = rt::room!(String16);
        descriptionForError(&raw mut description, context, value);
        let _description = rt::guard(&raw mut description);
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        return unique_ptr_ValueMirror::new_ObjectMirror_d3c8(
            &mut rt::scoped(make_unique_ObjectMirror_8d75(
                value,
                *RemoteObject_SubtypeEnum_Error.p(),
                &raw mut description,
            ))
            .0,
        );
    }
    if {
        rt::temp!(t_10, String16);
        String16::ctor_i8_ptr(t_10.p(), c"array".as_ptr());
        String16::op_eq(subtype, t_10.live())
            && Value::IsObject(Local_Object::op_arrow(&raw const value) as *const Value)
    } {
        let isolate = Isolate::GetCurrent();
        let mut tryCatch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut tryCatch, isolate);
        let _tryCatch = rt::guard(&raw mut tryCatch);
        let mut lengthValue = Local_Value::new();
        if {
            rt::temp!(t_11, String16);
            MaybeLocal_Value::ToLocal_Value(
                &Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const value),
                    context,
                    Local_Value::new_String_(toV8String(isolate, {
                        String16::ctor_i8_ptr(t_11.p(), c"length".as_ptr());
                        t_11.live()
                    })),
                ),
                &raw mut lengthValue,
            )
        } {
            if Value::IsInt32(Local_Value::op_arrow(&raw const lengthValue)) {
                return {
                    let mut t_16 = rt::room!(Local_Int32);
                    rt::temp!(t_14, String16);
                    rt::temp!(t_17, unique_ptr_ObjectMirror);
                    descriptionForCollection(
                        t_14.p(),
                        isolate,
                        value,
                        Int32::Value(Local_Int32::op_arrow({
                            t_16 = lengthValue.As_Int32();
                            &raw const t_16
                        })) as usize,
                    );
                    let a_15 = t_14.live();
                    *t_17.p() = make_unique_ObjectMirror_9790(value, *RemoteObject_SubtypeEnum_Array.p(), a_15);
                    unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_17.live())
                };
            }
        }
        if TryCatch::HasTerminated(&raw const tryCatch) || Isolate::IsExecutionTerminating(isolate) {
            return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }
    {
        rt::temp!(t_19, String16);
        rt::temp!(t_21, unique_ptr_ObjectMirror);
        descriptionForObject(t_19.p(), Isolate::GetCurrent(), value);
        let a_20 = t_19.live();
        *t_21.p() = make_unique_ObjectMirror_a08b(value, a_20);
        unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_21.live())
    }
}

impl ValueMirror {
    pub unsafe fn create(context: Local_Context, value: Local_Value) -> unique_ptr_ValueMirror {
        let isolate = Isolate::GetCurrent();
        if Value::IsNull(Local_Value::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_59c1(
                &mut rt::scoped(make_unique_fe31(isolate, value.As_Primitive(), *RemoteObject_TypeEnum_Object.p())).0,
            );
        }
        if Value::IsBoolean(Local_Value::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_59c1(
                &mut rt::scoped(make_unique_fe31(isolate, value.As_Primitive(), *RemoteObject_TypeEnum_Boolean.p())).0,
            );
        }
        if Value::IsNumber(Local_Value::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_NumberMirror_abc6(
                &mut rt::scoped(make_unique_NumberMirror_49b6(isolate, value.As_Number())).0,
            );
        }
        if Value::IsString(Local_Value::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_59c1(
                &mut rt::scoped(make_unique_fe31(isolate, value.As_Primitive(), *RemoteObject_TypeEnum_String_.p())).0,
            );
        }
        if Value::IsBigInt(Local_Value::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_BigIntMirror_92cf(
                &mut rt::scoped(make_unique_BigIntMirror_6ac0(isolate, value.As_BigInt())).0,
            );
        }
        if Value::IsSymbol(Local_Value::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_SymbolMirror_6228(
                &mut rt::scoped(make_unique_SymbolMirror_f3ad(isolate, value.As_Symbol())).0,
            );
        }
        if Value::IsUndefined(Local_Value::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_59c1(
                &mut rt::scoped(make_unique_fe31(isolate, value.As_Primitive(), *RemoteObject_TypeEnum_Undefined.p()))
                    .0,
            );
        }
        if !Value::IsObject(Local_Value::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let object: Local_Object = value.As_Object();
        let this_1 = clientFor(context);
        let mut clientSubtype: unique_ptr_StringBuffer = ((**(this_1 as *const *const V8InspectorClient_vtable))
            .valueSubtype)(
            this_1, rt::same_bytes(Local_Value::new_Object(object))
        );
        let _clientSubtype = rt::guard(&raw mut clientSubtype);
        if clientSubtype.to_bool() {
            let mut subtype = rt::room!(String16);
            let this_2 = clientSubtype.op_arrow() as *const StringBuffer;
            toString16(&raw mut subtype, &((**(this_2 as *const *const StringBuffer_vtable)).string)(this_2));
            let _subtype = rt::guard(&raw mut subtype);
            return clientMirror(context, object, &raw const subtype);
        }
        if Value::IsDeferredModuleNamespaceObject(Local_Object::op_arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t_5, String16);
                rt::temp!(t_7, unique_ptr_ObjectMirror);
                descriptionForObject(t_5.p(), isolate, object);
                let a_6 = t_5.live();
                *t_7.p() = make_unique_ObjectMirror_9790(object, *RemoteObject_SubtypeEnum_Deferredmodule.p(), a_6);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_7.live())
            };
        }
        if Value::IsRegExp(Local_Object::op_arrow(&raw const object) as *const Value) {
            let regexp: Local_RegExp = object.As_RegExp();
            return {
                rt::temp!(t_10, String16);
                rt::temp!(t_12, unique_ptr_ObjectMirror);
                descriptionForRegExp(t_10.p(), isolate, regexp);
                let a_11 = t_10.live();
                *t_12.p() = make_unique_ObjectMirror_af6f(regexp, *RemoteObject_SubtypeEnum_Regexp.p(), a_11);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_12.live())
            };
        }
        if Value::IsProxy(Local_Object::op_arrow(&raw const object) as *const Value) {
            let proxy: Local_Proxy = object.As_Proxy();
            return {
                rt::temp!(t_15, String16);
                rt::temp!(t_17, unique_ptr_ObjectMirror);
                descriptionForProxy(t_15.p(), isolate, proxy);
                let a_16 = t_15.live();
                *t_17.p() = make_unique_ObjectMirror_c9d9(proxy, *RemoteObject_SubtypeEnum_Proxy.p(), a_16);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_17.live())
            };
        }
        if Value::IsFunction(Local_Object::op_arrow(&raw const object) as *const Value) {
            let function: Local_Function = object.As_Function();
            return unique_ptr_ValueMirror::new_FunctionMirror_9ee3(
                &mut rt::scoped(make_unique_FunctionMirror_9006(function)).0,
            );
        }
        if Value::IsDate(Local_Object::op_arrow(&raw const object) as *const Value) {
            let date: Local_Date = object.As_Date();
            return {
                rt::temp!(t_20, String16);
                rt::temp!(t_22, unique_ptr_ObjectMirror);
                descriptionForDate(t_20.p(), context, date);
                let a_21 = t_20.live();
                *t_22.p() = make_unique_ObjectMirror_97d2(date, *RemoteObject_SubtypeEnum_Date.p(), a_21);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_22.live())
            };
        }
        if Value::IsPromise(Local_Object::op_arrow(&raw const object) as *const Value) {
            let promise: Local_Promise = object.As_Promise();
            return {
                rt::temp!(t_25, String16);
                rt::temp!(t_27, unique_ptr_ObjectMirror);
                descriptionForObject(t_25.p(), isolate, Local_Object::new_Promise(promise));
                let a_26 = t_25.live();
                *t_27.p() = make_unique_ObjectMirror_f607(promise, *RemoteObject_SubtypeEnum_Promise.p(), a_26);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_27.live())
            };
        }
        if Value::IsNativeError(Local_Object::op_arrow(&raw const object) as *const Value) {
            let mut description = rt::room!(String16);
            descriptionForError(&raw mut description, context, object);
            let _description = rt::guard(&raw mut description);
            if Isolate::IsExecutionTerminating(isolate) {
                return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >());
            }
            return unique_ptr_ValueMirror::new_ObjectMirror_d3c8(
                &mut rt::scoped(make_unique_ObjectMirror_8d75(
                    object,
                    *RemoteObject_SubtypeEnum_Error.p(),
                    &raw mut description,
                ))
                .0,
            );
        }
        if Value::IsMap(Local_Object::op_arrow(&raw const object) as *const Value) {
            let map: Local_Map = object.As_Map();
            return {
                rt::temp!(t_30, String16);
                rt::temp!(t_32, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_30.p(),
                    isolate,
                    Local_Object::new_Map(map),
                    Map::Size(Local_Map::op_arrow(&raw const map)),
                );
                let a_31 = t_30.live();
                *t_32.p() = make_unique_ObjectMirror_ca7c(map, *RemoteObject_SubtypeEnum_Map.p(), a_31);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_32.live())
            };
        }
        if Value::IsSet(Local_Object::op_arrow(&raw const object) as *const Value) {
            let set: Local_Set = object.As_Set();
            return {
                rt::temp!(t_35, String16);
                rt::temp!(t_37, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_35.p(),
                    isolate,
                    Local_Object::new_Set(set),
                    Set::Size(Local_Set::op_arrow(&raw const set)),
                );
                let a_36 = t_35.live();
                *t_37.p() = make_unique_ObjectMirror_2d9c(set, *RemoteObject_SubtypeEnum_Set.p(), a_36);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_37.live())
            };
        }
        if Value::IsWeakMap(Local_Object::op_arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t_40, String16);
                rt::temp!(t_42, unique_ptr_ObjectMirror);
                descriptionForObject(t_40.p(), isolate, object);
                let a_41 = t_40.live();
                *t_42.p() = make_unique_ObjectMirror_9790(object, *RemoteObject_SubtypeEnum_Weakmap.p(), a_41);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_42.live())
            };
        }
        if Value::IsWeakSet(Local_Object::op_arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t_45, String16);
                rt::temp!(t_47, unique_ptr_ObjectMirror);
                descriptionForObject(t_45.p(), isolate, object);
                let a_46 = t_45.live();
                *t_47.p() = make_unique_ObjectMirror_9790(object, *RemoteObject_SubtypeEnum_Weakset.p(), a_46);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_47.live())
            };
        }
        if Value::IsMapIterator(Local_Object::op_arrow(&raw const object) as *const Value)
            || Value::IsSetIterator(Local_Object::op_arrow(&raw const object) as *const Value)
        {
            return {
                rt::temp!(t_50, String16);
                rt::temp!(t_52, unique_ptr_ObjectMirror);
                descriptionForObject(t_50.p(), isolate, object);
                let a_51 = t_50.live();
                *t_52.p() = make_unique_ObjectMirror_9790(object, *RemoteObject_SubtypeEnum_Iterator_.p(), a_51);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_52.live())
            };
        }
        if Value::IsGeneratorObject(Local_Object::op_arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t_55, String16);
                rt::temp!(t_57, unique_ptr_ObjectMirror);
                descriptionForObject(t_55.p(), isolate, object);
                let a_56 = t_55.live();
                *t_57.p() = make_unique_ObjectMirror_9790(object, *RemoteObject_SubtypeEnum_Generator.p(), a_56);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_57.live())
            };
        }
        if Value::IsTypedArray(Local_Object::op_arrow(&raw const object) as *const Value) {
            let array: Local_TypedArray = object.As_TypedArray();
            return {
                rt::temp!(t_60, String16);
                rt::temp!(t_62, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_60.p(),
                    isolate,
                    Local_Object::new_TypedArray(array),
                    TypedArray::Length(Local_TypedArray::op_arrow(&raw const array)),
                );
                let a_61 = t_60.live();
                *t_62.p() = make_unique_ObjectMirror_c362(array, *RemoteObject_SubtypeEnum_Typedarray.p(), a_61);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_62.live())
            };
        }
        if Value::IsArrayBuffer(Local_Object::op_arrow(&raw const object) as *const Value) {
            let buffer: Local_ArrayBuffer = object.As_ArrayBuffer();
            return {
                rt::temp!(t_65, String16);
                rt::temp!(t_67, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_65.p(),
                    isolate,
                    Local_Object::new_ArrayBuffer(buffer),
                    ArrayBufferBase::ByteLength(
                        Local_ArrayBuffer::op_arrow(&raw const buffer) as *const ArrayBufferBase
                    ),
                );
                let a_66 = t_65.live();
                *t_67.p() = make_unique_ObjectMirror_31e7(buffer, *RemoteObject_SubtypeEnum_Arraybuffer.p(), a_66);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_67.live())
            };
        }
        if Value::IsSharedArrayBuffer(Local_Object::op_arrow(&raw const object) as *const Value) {
            let buffer: Local_SharedArrayBuffer = object.As_SharedArrayBuffer();
            return {
                rt::temp!(t_70, String16);
                rt::temp!(t_72, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_70.p(),
                    isolate,
                    Local_Object::new_SharedArrayBuffer(buffer),
                    ArrayBufferBase::ByteLength(
                        Local_SharedArrayBuffer::op_arrow(&raw const buffer) as *const ArrayBufferBase
                    ),
                );
                let a_71 = t_70.live();
                *t_72.p() = make_unique_ObjectMirror_3750(buffer, *RemoteObject_SubtypeEnum_Arraybuffer.p(), a_71);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_72.live())
            };
        }
        if Value::IsDataView(Local_Object::op_arrow(&raw const object) as *const Value) {
            let view: Local_DataView = object.As_DataView();
            return {
                rt::temp!(t_75, String16);
                rt::temp!(t_77, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_75.p(),
                    isolate,
                    Local_Object::new_DataView(view),
                    ArrayBufferView::ByteLength(Local_DataView::op_arrow(&raw const view) as *mut ArrayBufferView),
                );
                let a_76 = t_75.live();
                *t_77.p() = make_unique_ObjectMirror_ea9b(view, *RemoteObject_SubtypeEnum_Dataview.p(), a_76);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_77.live())
            };
        }
        if Value::IsWasmMemoryObject(Local_Object::op_arrow(&raw const object) as *const Value) {
            let memory: Local_WasmMemoryObject = object.As_WasmMemoryObject();
            return {
                let mut t_82 = rt::room!(Local_ArrayBufferBase);
                rt::temp!(t_80, String16);
                rt::temp!(t_83, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_80.p(),
                    isolate,
                    Local_Object::new_WasmMemoryObject(memory),
                    ArrayBufferBase::ByteLength(Local_ArrayBufferBase::op_arrow({
                        t_82 = WasmMemoryObject::GetBuffer(Local_WasmMemoryObject::op_arrow(&raw const memory));
                        &raw const t_82
                    })) / kWasmPageSize,
                );
                let a_81 = t_80.live();
                *t_83.p() =
                    make_unique_ObjectMirror_67bf(memory, *RemoteObject_SubtypeEnum_Webassemblymemory.p(), a_81);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_83.live())
            };
        }
        if WasmValueObject::IsWasmValueObject(Local_Value::new_Object(object)) {
            let value_object: Local_WasmValueObject = object.As_WasmValueObject();
            return {
                rt::temp!(t_86, String16);
                rt::temp!(t_88, unique_ptr_ObjectMirror);
                descriptionForWasmValueObject(t_86.p(), context, value_object);
                let a_87 = t_86.live();
                *t_88.p() = make_unique_ObjectMirror_7c43(value_object, *RemoteObject_SubtypeEnum_Wasmvalue.p(), a_87);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_88.live())
            };
        }
        if !Value::IsObject(Local_Value::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let internalType = v8InternalValueTypeFrom(context, Local_Value::new_Object(object));
        if internalType == v8_internal_value_type::kScopeList {
            let array: Local_Array = value.As_Array();
            return {
                rt::temp!(t_91, String16);
                rt::temp!(t_93, unique_ptr_ObjectMirror);
                let a_90 = c"internal#scopeList".as_ptr() as *const [i8; 19];
                descriptionForScopeList(t_91.p(), array);
                let a_92 = t_91.live();
                *t_93.p() = make_unique_ObjectMirror_e76d(array, a_90, a_92);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_93.live())
            };
        }
        if internalType == v8_internal_value_type::kPrivateMethodList {
            let array: Local_Array = object.As_Array();
            return {
                rt::temp!(t_96, String16);
                rt::temp!(t_98, unique_ptr_ObjectMirror);
                let a_95 = c"internal#privateMethodList".as_ptr() as *const [i8; 27];
                descriptionForPrivateMethodList(t_96.p(), array);
                let a_97 = t_96.live();
                *t_98.p() = make_unique_ObjectMirror_de1f(array, a_95, a_97);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_98.live())
            };
        }
        if internalType == v8_internal_value_type::kEntry {
            let mut description = rt::room!(String16);
            descriptionForEntry(&raw mut description, context, object);
            let _description_2 = rt::guard(&raw mut description);
            if Isolate::IsExecutionTerminating(isolate) {
                return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >());
            }
            return unique_ptr_ValueMirror::new_ObjectMirror_d3c8(
                &mut rt::scoped(make_unique_ObjectMirror_3207(
                    object,
                    c"internal#entry".as_ptr() as *const [i8; 15],
                    &raw mut description,
                ))
                .0,
            );
        }
        if internalType == v8_internal_value_type::kScope {
            let mut description = rt::room!(String16);
            descriptionForScope(&raw mut description, context, object);
            let _description_3 = rt::guard(&raw mut description);
            if Isolate::IsExecutionTerminating(isolate) {
                return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >());
            }
            return unique_ptr_ValueMirror::new_ObjectMirror_d3c8(
                &mut rt::scoped(make_unique_ObjectMirror_3207(
                    object,
                    c"internal#scope".as_ptr() as *const [i8; 15],
                    &raw mut description,
                ))
                .0,
            );
        }
        if internalType == v8_internal_value_type::kPrivateMethod {
            let mut description = rt::room!(String16);
            descriptionForPrivateMethod(&raw mut description, context, object);
            let _description_4 = rt::guard(&raw mut description);
            if Isolate::IsExecutionTerminating(isolate) {
                return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >());
            }
            return unique_ptr_ValueMirror::new_ObjectMirror_d3c8(
                &mut rt::scoped(make_unique_ObjectMirror_599e(
                    object,
                    c"internal#privateMethod".as_ptr() as *const [i8; 23],
                    &raw mut description,
                ))
                .0,
            );
        }
        let mut length: usize = 0;
        if isArrayLike(context, object, &raw mut length) {
            return {
                rt::temp!(t_101, String16);
                rt::temp!(t_103, unique_ptr_ObjectMirror);
                descriptionForCollection(t_101.p(), isolate, object, length);
                let a_102 = t_101.live();
                *t_103.p() = make_unique_ObjectMirror_9790(object, *RemoteObject_SubtypeEnum_Array.p(), a_102);
                unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_103.live())
            };
        }
        if Isolate::IsExecutionTerminating(isolate) {
            return unique_ptr_ValueMirror::new_default_delete_ValueMirror_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        {
            rt::temp!(t_105, String16);
            rt::temp!(t_107, unique_ptr_ObjectMirror);
            descriptionForObject(t_105.p(), isolate, object);
            let a_106 = t_105.live();
            *t_107.p() = make_unique_ObjectMirror_a08b(object, a_106);
            unique_ptr_ValueMirror::new_ObjectMirror_d3c8(t_107.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyMirror {
    pub name: String16,
    pub value: unique_ptr_ValueMirror,
    pub getter: unique_ptr_ValueMirror,
    pub setter: unique_ptr_ValueMirror,
}

impl rt::Destroy for PrivatePropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrivatePropertyMirror) { PrivatePropertyMirror::dtor(this) }
}

impl PrivatePropertyMirror {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).value = unique_ptr_ValueMirror::new(&raw mut (*p1).value);
        (*this).getter = unique_ptr_ValueMirror::new(&raw mut (*p1).getter);
        (*this).setter = unique_ptr_ValueMirror::new(&raw mut (*p1).setter);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ValueMirror::dtor(&raw mut (*this).setter);
        unique_ptr_ValueMirror::dtor(&raw mut (*this).getter);
        unique_ptr_ValueMirror::dtor(&raw mut (*this).value);
        String16::dtor(&raw mut (*this).name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyMirror {
    pub name: String16,
    pub value: unique_ptr_ValueMirror,
}

impl rt::Destroy for InternalPropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalPropertyMirror) { InternalPropertyMirror::dtor(this) }
}

impl InternalPropertyMirror {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).value = unique_ptr_ValueMirror::new(&raw mut (*p1).value);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ValueMirror::dtor(&raw mut (*this).value);
        String16::dtor(&raw mut (*this).name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyMirror {
    pub name: String16,
    pub writable: bool,
    pub configurable: bool,
    pub enumerable: bool,
    pub isOwn: bool,
    pub isIndex: bool,
    pub isSynthetic: bool,
    pub value: unique_ptr_ValueMirror,
    pub getter: unique_ptr_ValueMirror,
    pub setter: unique_ptr_ValueMirror,
    pub symbol: unique_ptr_ValueMirror,
    pub exception: unique_ptr_ValueMirror,
}

impl rt::Destroy for PropertyMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyMirror) { PropertyMirror::dtor(this) }
}

impl PropertyMirror {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).writable = (*p1).writable;
        (*this).configurable = (*p1).configurable;
        (*this).enumerable = (*p1).enumerable;
        (*this).isOwn = (*p1).isOwn;
        (*this).isIndex = (*p1).isIndex;
        (*this).isSynthetic = (*p1).isSynthetic;
        (*this).value = unique_ptr_ValueMirror::new(&raw mut (*p1).value);
        (*this).getter = unique_ptr_ValueMirror::new(&raw mut (*p1).getter);
        (*this).setter = unique_ptr_ValueMirror::new(&raw mut (*p1).setter);
        (*this).symbol = unique_ptr_ValueMirror::new(&raw mut (*p1).symbol);
        (*this).exception = unique_ptr_ValueMirror::new(&raw mut (*p1).exception);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ValueMirror::dtor(&raw mut (*this).exception);
        unique_ptr_ValueMirror::dtor(&raw mut (*this).symbol);
        unique_ptr_ValueMirror::dtor(&raw mut (*this).setter);
        unique_ptr_ValueMirror::dtor(&raw mut (*this).getter);
        unique_ptr_ValueMirror::dtor(&raw mut (*this).value);
        String16::dtor(&raw mut (*this).name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirror_vtable {
    pub destroy: unsafe fn(*mut ValueMirror),
    pub delete: unsafe fn(*mut ValueMirror),
    pub buildRemoteObject: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirror,
        usize,
        *const WrapOptions,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub buildPropertyPreview: unsafe fn(*const ValueMirror, usize, *const String16, *mut unique_ptr_PropertyPreview),
    pub buildObjectPreview:
        unsafe fn(*const ValueMirror, usize, bool, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub buildEntryPreview: unsafe fn(*const ValueMirror, usize, *mut i32, *mut i32, *mut unique_ptr_ObjectPreview),
    pub v8Value: unsafe fn(*const ValueMirror, *mut Isolate) -> Local_Value,
    pub buildDeepSerializedValue: unsafe fn(
        *mut DispatchResponse,
        *const ValueMirror,
        usize,
        i32,
        usize,
        *mut V8SerializationDuplicateTracker,
        *mut unique_ptr_DictionaryValue,
    ),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirror {
    pub vptr: *const rt::Table,
}

pub static ValueMirror_VTABLE: rt::Const<(rt::VTable<ValueMirror_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueMirror_vtable {
        destroy: ValueMirror::dtor,
        delete: |p0| unsafe {
            ValueMirror::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildRemoteObject: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        buildPropertyPreview: |p0, p1, p2, p3| unsafe {
            ValueMirror::buildPropertyPreview(p0, rt::same_bytes(p1), p2, p3)
        },
        buildObjectPreview: |p0, p1, p2, p3, p4, p5| unsafe {
            ValueMirror::buildObjectPreview(p0, rt::same_bytes(p1), p2, p3, p4, p5)
        },
        buildEntryPreview: |p0, p1, p2, p3, p4| unsafe {
            ValueMirror::buildEntryPreview(p0, rt::same_bytes(p1), p2, p3, p4)
        },
        v8Value: |p0, p1| rt::pure_virtual(),
        buildDeepSerializedValue: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
    },
},));

impl ValueMirror {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ValueMirror_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local_Context,
        name: *const String16,
        p3: *mut unique_ptr_PropertyPreview,
    ) {
    }

    #[inline]
    pub unsafe fn buildObjectPreview(
        this: *const Self,
        context: Local_Context,
        generatePreviewForTable: bool,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        p5: *mut unique_ptr_ObjectPreview,
    ) {
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local_Context,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        p4: *mut unique_ptr_ObjectPreview,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirror_PropertyAccumulator_vtable {
    pub destroy: unsafe fn(*mut ValueMirror_PropertyAccumulator),
    pub delete: unsafe fn(*mut ValueMirror_PropertyAccumulator),
    pub Add: unsafe fn(*mut ValueMirror_PropertyAccumulator, *mut PropertyMirror) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMirror_PropertyAccumulator {
    pub vptr: *const rt::Table,
}

pub static ValueMirror_PropertyAccumulator_VTABLE: rt::Const<(rt::VTable<ValueMirror_PropertyAccumulator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueMirror_PropertyAccumulator_vtable {
            destroy: ValueMirror_PropertyAccumulator::dtor,
            delete: |p0| unsafe {
                ValueMirror_PropertyAccumulator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Add: |p0, p1| rt::pure_virtual(),
        },
    },));

impl ValueMirror_PropertyAccumulator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ValueMirror_PropertyAccumulator_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub const kMaxArrayLength: u32 = 10_000_000;

pub const kMaxProtocolDepth: i32 = 1000;
