// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/value-mirror.cc, src/inspector/value-mirror.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    DeepSerializedValue_TypeEnum_Object, EntryPreview, EntryPreview_EntryPreviewBuilder, ObjectPreview,
    ObjectPreview_ObjectPreviewBuilder, PropertyPreview, PropertyPreview_PropertyPreviewBuilder,
    PropertyPreview_TypeEnum_Accessor, RemoteObject, RemoteObject_RemoteObjectBuilder, RemoteObject_SubtypeEnum_Array,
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
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, ArrayBufferView, DataView, SharedArrayBuffer};
use crate::include::v8_container::{Array, Map, Set};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_date::Date;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_inspector::{
    StringBuffer, StringBuffer_vtable, StringView, V8InspectorClient, V8InspectorClient_vtable,
};
use crate::include::v8_isolate::{Isolate, Isolate_DisallowJavascriptExecutionScope};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::{DontDelete, DontEnum, Object, PropertyAttribute, ReadOnly, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{BigInt, Boolean, Int32, Name, Number, Primitive, String_, Symbol, True, Uint32};
use crate::include::v8_primitive_object::StringObject;
use crate::include::v8_promise::Promise;
use crate::include::v8_proxy::Proxy;
use crate::include::v8_regexp::RegExp;
use crate::include::v8_script::UnboundScript;
use crate::include::v8_template::constructor_behavior;
use crate::include::v8_typed_array::TypedArray;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmMemoryObject;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_bc68b;
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_RemoteObject_46b3c, make_unique_Local_Array_ref,
    make_unique_Local_Object_ref_i8_array_ref_String16_ref_712,
    make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712, make_unique_T_712,
    make_unique_T_i8_ptr_ref_String16_ref_712, unique_ptr_1129, unique_ptr_DictionaryValue,
    unique_ptr_FundamentalValue, unique_ptr_ListValue, unique_ptr_LocationMirror, unique_ptr_ObjectMirror,
    unique_ptr_ObjectPreview, unique_ptr_PropertyPreview, unique_ptr_StringBuffer, unique_ptr_StringValue,
    unique_ptr_Value, unique_ptr_ValueMirror, unique_ptr_vector_unique_ptr_EntryPreview,
};
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_String16_0, __optional_storage_base_String16,
};
use crate::lib::__vector::vector::{
    vector_EntryMirror, vector_InternalPropertyMirror, vector_PrivatePropertyMirror, vector_PropertyMirror,
    vector_String16, vector_unique_ptr_EntryPreview, vector_unique_ptr_PropertyPreview,
};
use crate::lib::string::basic_string;
use crate::src::api::api::Function_kLineOffsetNotFound;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::copies::lib::__algorithm::find::find_1e5c;
use crate::src::copies::lib::__math::traits::signbit_void_f64;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_ObjectMirror_0, make_unique_ObjectMirror_0_String16_ref, make_unique_fe31,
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
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"Object is too large to be returned by value".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        DispatchResponse::ServerError(ret, t_1.live());
    }
}

pub unsafe fn arrayToProtocolValueImpl(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    array: Local<Array>,
    maxDepth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr_ListValue,
) {
    let isolate = Isolate::GetCurrent();
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut inspectorArray = ListValue::create();
    let _inspectorArray = rt::guard(&raw mut inspectorArray);
    let length = Array::Length(Local::<Array>::op_arrow(&raw const array));
    if length > kMaxArrayLength {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"Array length exceeds maximum limit".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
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
        let mut value = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const array) as *mut Object, context, i),
            &raw mut value,
        ) {
            DispatchResponse::InternalError(ret);
            return;
        }
        let mut element = unique_ptr_Value::new_157();
        let _element = rt::guard(&raw mut element);
        toProtocolValueImpl(ret, context, value, maxDepth.wrapping_sub(1), budget, &raw mut element);
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            core::mem::forget(_response);
            return;
        }
        ListValue::pushValue(inspectorArray.op_arrow(), unique_ptr_Value::new(&raw mut element));
    }
    unique_ptr_ListValue::op_assign_unique_ptr_ListValue_ref(result, &raw mut inspectorArray);
    DispatchResponse::Success(ret);
}

pub unsafe fn objectToProtocolValueImpl(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    object: Local<Object>,
    maxDepth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr_DictionaryValue,
) {
    let isolate = Isolate::GetCurrent();
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut jsonObject = DictionaryValue::create();
    let _jsonObject = rt::guard(&raw mut jsonObject);
    let mut propertyNames = Local::<Array>::new();
    if !MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
        &Object::GetOwnPropertyNames(Local::<Object>::op_arrow(&raw const object), context),
        &raw mut propertyNames,
    ) {
        DispatchResponse::InternalError(ret);
        return;
    }
    let length = Array::Length(Local::<Array>::op_arrow(&raw const propertyNames));
    if !ProtocolValueBudget::takeValues(budget, length) {
        objectTooLargeError(ret);
        return;
    }
    for i in 0..length {
        let _loopHandles = rt::scoped(HandleScope::new(isolate));
        let mut name = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const propertyNames) as *mut Object, context, i),
            &raw mut name,
        ) {
            DispatchResponse::InternalError(ret);
            return;
        }
        if Value::IsString(Local::<Value>::op_arrow(&raw const name)) {
            let hasRealNamedProperty = Object::HasRealNamedProperty(
                Local::<Object>::op_arrow(&raw const object),
                context,
                Local::<Name>::new_T_373::<String_>(name.v8_As_const_432_fa655::<String_>()),
            );
            // Don't access properties with interceptors.
            if hasRealNamedProperty.v8_IsNothing_const_179c1() {
                DispatchResponse::InternalError(ret);
                return;
            }
            if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const hasRealNamedProperty) {
                continue;
            }
        }
        let mut propertyName = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &Value::ToString(Local::<Value>::op_arrow(&raw const name), context),
            &raw mut propertyName,
        ) {
            DispatchResponse::InternalError(ret);
            return;
        }
        let mut property = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(Local::<Object>::op_arrow(&raw const object), context, name),
            &raw mut property,
        ) {
            DispatchResponse::InternalError(ret);
            return;
        }
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const property)) {
            continue;
        }
        if !ProtocolValueBudget::takeCharacters(budget, propertyName) {
            objectTooLargeError(ret);
            return;
        }
        let mut propertyValue = unique_ptr_Value::new_157();
        let _propertyValue = rt::guard(&raw mut propertyValue);
        toProtocolValueImpl(ret, context, property, maxDepth.wrapping_sub(1), budget, &raw mut propertyValue);
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            core::mem::forget(_response);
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
    unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(result, &raw mut jsonObject);
    DispatchResponse::Success(ret);
}

pub unsafe fn toProtocolValue(doubleValue: f64) -> unique_ptr_FundamentalValue {
    if doubleValue >= i32::MIN as f64
        && doubleValue <= i32::MAX as f64
        && base_bit_cast_T_144_2b5b3::<f64, isize>(&raw const doubleValue)
            != base_bit_cast_T_144_2b5b3::<f64, isize>(&-0.0)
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
    context: Local<Context>,
    value: Local<Value>,
    maxDepth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr_Value,
) {
    if maxDepth <= 0 {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"Object reference chain is too long".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::ServerError(ret, t_1.live());
        }
        return;
    }
    if Value::IsNull(Local::<Value>::op_arrow(&raw const value))
        || Value::IsUndefined(Local::<Value>::op_arrow(&raw const value))
    {
        unique_ptr_Value::op_assign_unique_ptr_Value_ref(
            result,
            &mut rt::scoped(crate::gen_::src::inspector::protocol::Protocol::Value::null()).0,
        );
        DispatchResponse::Success(ret);
        return;
    }
    if Value::IsBoolean(Local::<Value>::op_arrow(&raw const value)) {
        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<FundamentalValue>(
            result,
            &mut rt::scoped(FundamentalValue::create_bool(Boolean::Value(Local::<Boolean>::op_arrow(
                &value.v8_As_const_432_fa655::<Boolean>(),
            ))))
            .0,
        );
        DispatchResponse::Success(ret);
        return;
    }
    if Value::IsNumber(Local::<Value>::op_arrow(&raw const value)) {
        let doubleValue = Number::Value(Local::<Number>::op_arrow(&value.v8_As_const_432_fa655::<Number>()));
        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<FundamentalValue>(
            result,
            &mut rt::scoped(toProtocolValue(doubleValue)).0,
        );
        DispatchResponse::Success(ret);
        return;
    }
    if Value::IsString(Local::<Value>::op_arrow(&raw const value)) {
        let string = value.v8_As_const_432_fa655::<String_>();
        if !ProtocolValueBudget::takeCharacters(budget, string) {
            objectTooLargeError(ret);
            return;
        }
        {
            rt::temp!(t_2, String16);
            rt::temp!(t_3, unique_ptr_StringValue);
            toProtocolString(t_2.p(), Isolate::GetCurrent(), string);
            *t_3.p() = StringValue::create_String16_ref(t_2.live());
            unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<StringValue>(result, t_3.live());
        }
        DispatchResponse::Success(ret);
        return;
    }
    if Value::IsArray(Local::<Value>::op_arrow(&raw const value)) {
        let array = value.v8_As_const_432_fa655::<Array>();
        let mut list_result = unique_ptr_ListValue::new_157();
        let _list_result = rt::guard(&raw mut list_result);
        arrayToProtocolValueImpl(ret, context, array, maxDepth, budget, &raw mut list_result);
        let _response = rt::guard(ret);
        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<ListValue>(result, &raw mut list_result);
        core::mem::forget(_response);
        return;
    }
    if Value::IsObject(Local::<Value>::op_arrow(&raw const value)) {
        let object = value.v8_As_const_432_fa655::<Object>();
        let mut dict_result = unique_ptr_DictionaryValue::new_157();
        let _dict_result = rt::guard(&raw mut dict_result);
        objectToProtocolValueImpl(ret, context, object, maxDepth, budget, &raw mut dict_result);
        let _response_2 = rt::guard(ret);
        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<DictionaryValue>(result, &raw mut dict_result);
        core::mem::forget(_response_2);
        return;
    }
    {
        rt::temp!(t_4, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            t_4.p(),
            c"Object couldn't be returned by value".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        DispatchResponse::ServerError(ret, t_4.live());
    }
}

pub unsafe fn arrayToProtocolValue(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    array: Local<Array>,
    maxDepth: i32,
    result: *mut unique_ptr_ListValue,
) {
    let mut budget = ProtocolValueBudget::new();
    arrayToProtocolValueImpl(ret, context, array, maxDepth, &raw mut budget, result);
}

pub unsafe fn objectToProtocolValue(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    object: Local<Object>,
    maxDepth: i32,
    result: *mut unique_ptr_DictionaryValue,
) {
    let mut budget = ProtocolValueBudget::new();
    objectToProtocolValueImpl(ret, context, object, maxDepth, &raw mut budget, result);
}

pub unsafe fn toProtocolValue_Local_Context_Local_Value_i32_ProtocolValueBudg(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    value: Local<Value>,
    maxDepth: i32,
    budget: *mut ProtocolValueBudget,
    result: *mut unique_ptr_Value,
) {
    toProtocolValueImpl(ret, context, value, maxDepth, budget, result);
}

pub unsafe fn toProtocolValue_Local_Context_Local_Value_i32_unique_ptr_Value_(
    ret: *mut DispatchResponse,
    context: Local<Context>,
    value: Local<Value>,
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
    context: Local<Context>,
    value: Local<Value>,
    result: *mut unique_ptr_Value,
) {
    if Value::IsUndefined(Local::<Value>::op_arrow(&raw const value)) {
        DispatchResponse::Success(ret);
        return;
    }
    toProtocolValue_Local_Context_Local_Value_i32_unique_ptr_Value_(ret, context, value, kMaxProtocolDepth, result);
}

/// WebAssembly memory is organized in pages of size 64KiB.
pub const kWasmPageSize: usize = 64 * 1024;

pub unsafe fn clientFor(context: Local<Context>) -> *mut V8InspectorClient {
    V8InspectorImpl::client(GetInspector(Isolate::GetCurrent()) as *mut V8InspectorImpl)
}

pub unsafe fn v8InternalValueTypeFrom(context: Local<Context>, value: Local<Value>) -> V8InternalValueType {
    if !Value::IsObject(Local::<Value>::op_arrow(&raw const value)) {
        return v8_internal_value_type::kNone;
    }
    let inspector = GetInspector(Isolate::GetCurrent()) as *mut V8InspectorImpl;
    let contextId = InspectedContext::contextId_Local_Context(context);
    let mut inspectedContext = V8InspectorImpl::getContext(inspector, contextId);
    let _inspectedContext = rt::guard(&raw mut inspectedContext);
    if !inspectedContext.__Cr_to_bool_const_8afed() {
        return v8_internal_value_type::kNone;
    }
    InspectedContext::getInternalType(inspectedContext.op_arrow(), value.v8_As_const_432_fa655::<Object>())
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
    if mode == kMiddle {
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

pub unsafe fn constructorNameForObject(ret: *mut String16, isolate: *mut Isolate, object: Local<Object>) {
    toProtocolStringTruncated(
        ret,
        isolate,
        Object::GetConstructorName(Local::<Object>::op_arrow(&raw const object)),
        kMaxConstructorNameLength,
    );
}

pub unsafe fn descriptionForSymbol(ret: *mut String16, context: Local<Context>, symbol: Local<Symbol>) {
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
                    Symbol::Description(Local::<Symbol>::op_arrow(&raw const symbol), isolate),
                );
                t_1.live()
            },
            c")".as_ptr(),
        );
    }
}

pub unsafe fn descriptionForBigInt(ret: *mut String16, context: Local<Context>, value: Local<BigInt>) {
    let isolate = Isolate::GetCurrent();
    let description = GetBigIntDescription(isolate, value);
    toProtocolString(ret, isolate, description);
}

pub unsafe fn descriptionForPrimitiveType(ret: *mut String16, context: Local<Context>, value: Local<Value>) {
    if Value::IsUndefined(Local::<Value>::op_arrow(&raw const value)) {
        String16::ctor_i8_ptr(ret, *RemoteObject_TypeEnum_Undefined.p());
        return;
    }
    if Value::IsNull(Local::<Value>::op_arrow(&raw const value)) {
        String16::ctor_i8_ptr(ret, *RemoteObject_SubtypeEnum_Null.p());
        return;
    }
    if Value::IsBoolean(Local::<Value>::op_arrow(&raw const value)) {
        String16::ctor_i8_ptr(
            ret,
            if Boolean::Value(Local::<Boolean>::op_arrow(&value.v8_As_const_432_fa655::<Boolean>())) {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            },
        );
        return;
    }
    if Value::IsString(Local::<Value>::op_arrow(&raw const value)) {
        toProtocolString(ret, Isolate::GetCurrent(), value.v8_As_const_432_fa655::<String_>());
        return;
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn descriptionForRegExp(ret: *mut String16, isolate: *mut Isolate, value: Local<RegExp>) {
    rt::local!(description, String16Builder);
    String16Builder::ctor(description);
    let _description = rt::guard(description);
    String16Builder::append(description, b'/' as i8);
    {
        rt::temp!(t_1, String16);
        toProtocolString(t_1.p(), isolate, RegExp::GetSource(Local::<RegExp>::op_arrow(&raw const value)));
        String16Builder::append_String16_ref(description, t_1.live());
    }
    String16Builder::append(description, b'/' as i8);
    let flags = RegExp::GetFlags(Local::<RegExp>::op_arrow(&raw const value));
    if (flags & RegExp::kHasIndices) as i32 != 0 {
        String16Builder::append(description, b'd' as i8);
    }
    if (flags & RegExp::kGlobal) as i32 != 0 {
        String16Builder::append(description, b'g' as i8);
    }
    if (flags & RegExp::kIgnoreCase) as i32 != 0 {
        String16Builder::append(description, b'i' as i8);
    }
    if (flags & RegExp::kLinear) as i32 != 0 {
        String16Builder::append(description, b'l' as i8);
    }
    if (flags & RegExp::kMultiline) as i32 != 0 {
        String16Builder::append(description, b'm' as i8);
    }
    if (flags & RegExp::kDotAll) as i32 != 0 {
        String16Builder::append(description, b's' as i8);
    }
    if (flags & RegExp::kUnicode) as i32 != 0 {
        String16Builder::append(description, b'u' as i8);
    }
    if (flags & RegExp::kUnicodeSets) as i32 != 0 {
        String16Builder::append(description, b'v' as i8);
    }
    if (flags & RegExp::kSticky) as i32 != 0 {
        String16Builder::append(description, b'y' as i8);
    }
    String16Builder::toString(ret, description);
}

pub unsafe fn isBuiltinGetter(function: Local<Function>) -> bool { IsBuiltinOrApiFunction_Local_Function(function) }

pub unsafe fn getErrorProperty(
    context: Local<Context>,
    object: Local<Object>,
    name: Local<String_>,
) -> MaybeLocal<Value> {
    let isolate = Isolate::GetCurrent();
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    rt::local!(microtasksScope, MicrotasksScope);
    MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
    let _microtasksScope = rt::guard(microtasksScope);
    let mut descriptor = Local::<Value>::new();
    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Object::GetOwnPropertyDescriptor(
            Local::<Object>::op_arrow(&raw const object),
            context,
            Local::<Name>::new_T_373::<String_>(name),
        ),
        &raw mut descriptor,
    ) {
        return MaybeLocal::<Value>::new();
    }
    if !Value::IsObject(Local::<Value>::op_arrow(&raw const descriptor)) {
        return Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const object),
            context,
            Local::<Value>::new_T_373::<String_>(name),
        );
    }
    let descriptorObject = descriptor.v8_As_const_432_fa655::<Object>();
    let hasGet: Maybe<bool> = {
        rt::temp!(t_1, String16);
        Object::HasOwnProperty_Local_Name(
            Local::<Object>::op_arrow(&raw const descriptorObject),
            context,
            Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
                String16::ctor_i8_ptr(t_1.p(), c"get".as_ptr());
                t_1.live()
            })),
        )
    };
    if hasGet.v8_IsNothing_const_179c1() {
        return MaybeLocal::<Value>::new();
    }
    if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const hasGet) {
        return Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const object),
            context,
            Local::<Value>::new_T_373::<String_>(name),
        );
    }
    if SideEffectCheckScope::IsActive(isolate) {
        return MaybeLocal::<Value>::new();
    }
    let mut getDescriptor = Local::<Value>::new();
    if {
        rt::temp!(t_2, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const descriptorObject),
                context,
                Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_2.p(), c"get".as_ptr());
                    t_2.live()
                })),
            ),
            &raw mut getDescriptor,
        )
    } {
        return MaybeLocal::<Value>::new();
    }
    if !Value::IsFunction(Local::<Value>::op_arrow(&raw const getDescriptor))
        || !isBuiltinGetter(getDescriptor.v8_As_const_432_fa655::<Function>())
    {
        return MaybeLocal::<Value>::new();
    }
    Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&raw const object),
        context,
        Local::<Value>::new_T_373::<String_>(name),
    )
}

/// Build a description from an exception using the following pattern:
///   * The first line is "<name || constructor name>: <message property>". We
///     use the constructor name if the "name" property is "Error". Most custom
///     Error subclasses don't overwrite the "name" property.
///   * The rest is the content of the "stack" property but only with the actual
///     stack trace part.
pub unsafe fn descriptionForError(ret: *mut String16, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::GetCurrent();
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    rt::local!(name, String16);
    constructorNameForObject(name, isolate, object);
    let _name = rt::guard(name);
    let mut nameValue = Local::<Value>::new();
    if {
        rt::temp!(t_1, String16);
        String16::ctor_i8_ptr(t_1.p(), c"name".as_ptr());
        MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &getErrorProperty(context, object, toV8String(isolate, t_1.live())),
            &raw mut nameValue,
        ) && Value::IsString(Local::<Value>::op_arrow(&raw const nameValue))
    } {
        let nameString = nameValue.v8_As_const_432_fa655::<String_>();
        if {
            rt::temp!(t_2, String16);
            String_::Length(Local::<String_>::op_arrow(&raw const nameString)) > 0
                && !String_::StringEquals(
                    Local::<String_>::op_arrow(&raw const nameString),
                    toV8String(isolate, {
                        String16::ctor_i8_ptr(t_2.p(), c"Error".as_ptr());
                        t_2.live()
                    }),
                )
        } {
            {
                rt::temp!(t_3, String16);
                toProtocolString(t_3.p(), isolate, nameString);
                String16::v8_inspector_op_assign_String16_ref_3cee2(name, t_3.live());
            }
        }
    }
    if TryCatch::HasTerminated(tryCatch) {
        String16::ctor(ret);
        return;
    }
    let mut stack = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
    let _stack = rt::guard(&raw mut stack);
    let mut stackValue = Local::<Value>::new();
    if {
        rt::temp!(t_4, String16);
        String16::ctor_i8_ptr(t_4.p(), c"stack".as_ptr());
        MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &getErrorProperty(context, object, toV8String(isolate, t_4.live())),
            &raw mut stackValue,
        ) && Value::IsString(Local::<Value>::op_arrow(&raw const stackValue))
    } {
        rt::local!(stackString, String16);
        toProtocolString(stackString, isolate, stackValue.v8_As_const_432_fa655::<String_>());
        let _stackString = rt::guard(stackString);
        let pos: usize = {
            rt::temp!(t_5, String16);
            String16::ctor_i8_ptr(t_5.p(), c"\n    at ".as_ptr());
            String16::find_String16_ref(stackString, t_5.live(), 0)
        };
        if pos != String16::kNotFound {
            {
                rt::temp!(t_6, String16);
                String16::substring(t_6.p(), stackString, pos, (2147483647u32 * 2 + 1) as usize);
                __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::op_assign_String16_0(
                    &raw mut stack,
                    t_6.live(),
                );
            }
        }
    }
    if TryCatch::HasTerminated(tryCatch) {
        String16::ctor(ret);
        return;
    }
    let mut message = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
    let _message = rt::guard(&raw mut message);
    let mut messageValue = Local::<Value>::new();
    if {
        rt::temp!(t_7, String16);
        String16::ctor_i8_ptr(t_7.p(), c"message".as_ptr());
        MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &getErrorProperty(context, object, toV8String(isolate, t_7.live())),
            &raw mut messageValue,
        ) && Value::IsString(Local::<Value>::op_arrow(&raw const messageValue))
    } {
        rt::local!(msg, String16);
        toProtocolStringWithTypeCheck(msg, isolate, messageValue);
        let _msg = rt::guard(msg);
        if !String16::isEmpty(msg) {
            __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_0b2b8(&raw mut message, msg);
        }
    }
    if TryCatch::HasTerminated(tryCatch) {
        String16::ctor(ret);
        return;
    }
    String16::v8_inspector_ctor_String16_ref_58ce5(ret, name);
    let _description = rt::guard(ret);
    if __optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const message.base.base.base.base.base)
        && String16::length(__Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_arrow_85e75(
            &raw mut message,
        )) > 0
    {
        {
            rt::temp!(t_8, String16);
            op_add(
                t_8.p(),
                c": ".as_ptr(),
                __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_deref_6c06b(&raw mut message),
            );
            String16::op_add_assign(ret, t_8.live());
        }
    }
    if __optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const stack.base.base.base.base.base)
        && String16::length(__Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_arrow_85e75(
            &raw mut stack,
        )) > 0
    {
        String16::op_add_assign(
            ret,
            __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_deref_6c06b(&raw mut stack),
        );
    }
    core::mem::forget(_description);
}

pub unsafe fn descriptionForObject(ret: *mut String16, isolate: *mut Isolate, object: Local<Object>) {
    constructorNameForObject(ret, isolate, object);
}

pub unsafe fn descriptionForProxy(ret: *mut String16, isolate: *mut Isolate, proxy: Local<Proxy>) {
    let target = Proxy::GetTarget(Local::<Proxy>::op_arrow(&raw const proxy));
    if Value::IsObject(Local::<Value>::op_arrow(&raw const target)) {
        {
            rt::temp!(t_1, String16);
            String16::concat_const_i8_ptr_3238(
                ret,
                c"Proxy(".as_ptr(),
                {
                    descriptionForObject(t_1.p(), isolate, target.v8_As_const_432_fa655::<Object>());
                    t_1.live()
                },
                c")".as_ptr(),
            );
        }
        return;
    }
    String16::ctor_i8_ptr(ret, c"Proxy".as_ptr());
}

pub unsafe fn descriptionForDate(ret: *mut String16, context: Local<Context>, date: Local<Date>) {
    let isolate = Isolate::GetCurrent();
    let description = GetDateDescription(date);
    toProtocolString(ret, isolate, description);
}

pub unsafe fn descriptionForScopeList(ret: *mut String16, list: Local<Array>) {
    {
        rt::temp!(t_1, String16);
        String16::concat_const_i8_ptr_String16_i8(
            ret,
            c"Scopes[".as_ptr(),
            {
                String16::fromInteger_usize(t_1.p(), Array::Length(Local::<Array>::op_arrow(&raw const list)) as usize);
                t_1.live()
            },
            b']' as i8,
        );
    }
}

pub unsafe fn descriptionForScope(ret: *mut String16, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::GetCurrent();
    let mut value = Local::<Value>::new();
    if {
        rt::temp!(t_1, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetRealNamedProperty(
                Local::<Object>::op_arrow(&raw const object),
                context,
                Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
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

pub unsafe fn descriptionForCollection(
    ret: *mut String16,
    isolate: *mut Isolate,
    object: Local<Object>,
    length: usize,
) {
    rt::local!(className, String16);
    constructorNameForObject(className, isolate, object);
    let _className = rt::guard(className);
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        String16::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), className);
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

pub unsafe fn descriptionForWasmValueObject(
    ret: *mut String16,
    context: Local<Context>,
    object: Local<WasmValueObject>,
) {
    let isolate = Isolate::GetCurrent();
    toProtocolString(ret, isolate, WasmValueObject::type_(Local::<WasmValueObject>::op_arrow(&raw const object)));
}

pub unsafe fn descriptionForEntry(ret: *mut String16, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::GetCurrent();
    // Inspector clients can modify the "key" and "value" of entry wrappers, so
    // they might form a cycle, either directly or indirectly (e.g. via properties
    // of other objects). To avoid unbounded recursion between
    // descriptionForEntry() and ValueMirror::create(), break cycles by describing
    // already-active entry wrappers like regular objects instead.
    let mut entry = *descriptionForEntry_activeEntries.p();
    while !entry.is_null() {
        if Value::StrictEquals(
            Local::<Object>::op_arrow(&raw const (*entry).object) as *const Value,
            Local::<Value>::new_T_373::<Object>(object),
        ) {
            descriptionForObject(ret, isolate, object);
            return;
        }
        entry = (*entry).previous;
    }
    let currentEntry = descriptionForEntry_ActiveEntry { object, previous: *descriptionForEntry_activeEntries.p() };
    *descriptionForEntry_activeEntries.p() = &raw const currentEntry;
    rt::local!(key, String16);
    String16::ctor(key);
    let _key = rt::guard(key);
    let mut tmp = Local::<Value>::new();
    if {
        rt::temp!(t_1, String16);
        MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetRealNamedProperty(
                Local::<Object>::op_arrow(&raw const object),
                context,
                Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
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
            let mut preview = unique_ptr_ObjectPreview::new_157();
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
                    String16::v8_inspector_op_assign_String16_ref_3cee2(key, t_3.live());
                }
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
                                String16::v8_inspector_ctor_String16_ref_58ce5(t_8.p(), key);
                                t_8.live()
                            },
                            b'"' as i8,
                        );
                        String16::v8_inspector_op_assign_String16_ref_3cee2(key, t_7.live());
                    }
                }
            }
        }
    }
    // Describing the key can terminate execution (e.g. when a side-effect check
    // fails). Don't call into V8 again in that case, since the next V8 API call
    // would clear the pending termination exception.
    rt::local!(value, String16);
    String16::ctor(value);
    let _value = rt::guard(value);
    if {
        rt::temp!(t_9, String16);
        !Isolate::IsExecutionTerminating(isolate)
            && MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::GetRealNamedProperty(
                    Local::<Object>::op_arrow(&raw const object),
                    context,
                    Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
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
            let mut preview = unique_ptr_ObjectPreview::new_157();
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
                    String16::v8_inspector_op_assign_String16_ref_3cee2(value, t_11.live());
                }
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
                                String16::v8_inspector_ctor_String16_ref_58ce5(t_16.p(), value);
                                t_16.live()
                            },
                            b'"' as i8,
                        );
                        String16::v8_inspector_op_assign_String16_ref_3cee2(value, t_15.live());
                    }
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
        if String16::length(key) != 0 {
            String16::op_add(
                t_17.p(),
                {
                    String16::op_add(
                        t_18.p(),
                        {
                            op_add(t_19.p(), c"{".as_ptr(), key);
                            t_19.live()
                        },
                        {
                            String16::ctor_i8_ptr(t_20.p(), c" => ".as_ptr());
                            t_20.live()
                        },
                    );
                    t_18.live()
                },
                value,
            );
            String16::op_add(ret, t_17.live(), {
                String16::ctor_i8_ptr(t_21.p(), c"}".as_ptr());
                t_21.live()
            });
        } else {
            String16::v8_inspector_ctor_String16_ref_58ce5(ret, value);
        }
    }
}

/// Inspector clients can modify the "key" and "value" of entry wrappers, so
/// they might form a cycle, either directly or indirectly (e.g. via properties
/// of other objects). To avoid unbounded recursion between
/// descriptionForEntry() and ValueMirror::create(), break cycles by describing
/// already-active entry wrappers like regular objects instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct descriptionForEntry_ActiveEntry {
    pub object: Local<Object>,
    pub previous: *const descriptionForEntry_ActiveEntry,
}

rt::thread_local! { pub static descriptionForEntry_activeEntries: *const descriptionForEntry_ActiveEntry; }

pub unsafe fn descriptionForFunction(ret: *mut String16, value: Local<Function>) {
    let isolate = Isolate::GetCurrent();
    let description = GetFunctionDescription(value);
    toProtocolString(ret, isolate, description);
}

pub unsafe fn descriptionForPrivateMethodList(ret: *mut String16, list: Local<Array>) {
    {
        rt::temp!(t_1, String16);
        String16::concat_const_i8_ptr_String16_i8(
            ret,
            c"PrivateMethods[".as_ptr(),
            {
                String16::fromInteger_usize(t_1.p(), Array::Length(Local::<Array>::op_arrow(&raw const list)) as usize);
                t_1.live()
            },
            b']' as i8,
        );
    }
}

pub unsafe fn descriptionForPrivateMethod(ret: *mut String16, context: Local<Context>, object: Local<Object>) {
    let isolate = Isolate::GetCurrent();
    let mut value = Local::<Value>::new();
    if {
        rt::temp!(t_1, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetRealNamedProperty(
                Local::<Object>::op_arrow(&raw const object),
                context,
                Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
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
    if !Value::IsFunction(Local::<Value>::op_arrow(&raw const value)) {
        String16::ctor(ret);
        return;
    }
    descriptionForFunction(ret, value.v8_As_const_432_fa655::<Function>());
}

pub unsafe fn descriptionForNumber(ret: *mut String16, value: Local<Number>, unserializable: *mut bool) {
    *unserializable = true;
    let rawValue = Number::Value(Local::<Number>::op_arrow(&raw const value));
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
    pub m_value: Global<Value>,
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
    pub v8Value: unsafe fn(*const ValueMirrorBase, *mut Isolate) -> Local<Value>,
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
        Global::<Value>::dtor(&raw mut (*this).m_value);
        ValueMirror::dtor(this as *mut ValueMirror);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Value>) -> Self {
        let mut this =
            Self { base: ValueMirror::new(), m_value: Global::<Value>::new_Isolate_ptr_T_367(isolate, value) };
        this.base.vptr = &raw const ValueMirrorBase_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn v8Value(this: *const Self, isolate: *mut Isolate) -> Local<Value> {
        PersistentBase::<Value>::Get(&raw const (*this).m_value.base, isolate)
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
    pub v8Value: unsafe fn(*const PrimitiveValueMirror, *mut Isolate) -> Local<Value>,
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
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, value: Local<Primitive>, type_: *const String16) {
        *(this as *mut ValueMirrorBase) = ValueMirrorBase::new(isolate, Local::<Value>::new_T_373::<Primitive>(value));
        (*this).base.base.vptr = &raw const PrimitiveValueMirror_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_type, type_);
        String16::ctor(&raw mut (*this).m_subtype);
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let mut protocolValue = unique_ptr_Value::new_157();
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
            t_1.live();
        }
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            result,
            &mut rt::scoped(RemoteObject_RemoteObjectBuilder::<2>::build(
                RemoteObject_RemoteObjectBuilder::<2>::setValue(
                    RemoteObject_RemoteObjectBuilder::<0>::setType(
                        &mut rt::scoped(RemoteObject::create()).0,
                        &raw const (*this).m_type,
                    ),
                    unique_ptr_Value::new(&raw mut protocolValue),
                ),
            ))
            .0,
        );
        if Value::IsNull(Local::<Value>::op_arrow(&raw const value)) {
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
        context: Local<Context>,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent());
        {
            rt::temp!(t_2, ObjectPreview_ObjectPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, unique_ptr_ObjectPreview);
            *t_2.p() = ObjectPreview::create();
            *t_3.p() = ObjectPreview_ObjectPreviewBuilder::<14>::build(
                ObjectPreview_ObjectPreviewBuilder::<6>::setProperties(
                    ObjectPreview_ObjectPreviewBuilder::<2>::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder::<2>::setDescription(
                            ObjectPreview_ObjectPreviewBuilder::<0>::setType(t_2.live(), &raw const (*this).m_type),
                            {
                                descriptionForPrimitiveType(t_1.p(), context, value);
                                t_1.live()
                            },
                        ),
                        false,
                    ),
                    make_unique_T_712::<vector_unique_ptr_PropertyPreview>(vector_unique_ptr_PropertyPreview::new()),
                ),
            );
            unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(preview, t_3.live());
        }
        if Value::IsNull(Local::<Value>::op_arrow(&raw const value)) {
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
        context: Local<Context>,
        name: *const String16,
        preview: *mut unique_ptr_PropertyPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent());
        {
            rt::temp!(t_3, PropertyPreview_PropertyPreviewBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_1, String16);
            rt::temp!(t_4, unique_ptr_PropertyPreview);
            *t_3.p() = PropertyPreview::create();
            *t_4.p() = PropertyPreview_PropertyPreviewBuilder::<6>::build(
                PropertyPreview_PropertyPreviewBuilder::<2>::setType(
                    PropertyPreview_PropertyPreviewBuilder::<2>::setValue(
                        PropertyPreview_PropertyPreviewBuilder::<0>::setName(t_3.live(), name),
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
                ),
            );
            unique_ptr_PropertyPreview::op_assign_unique_ptr_PropertyPreview_ref(preview, t_4.live());
        }
        if Value::IsNull(Local::<Value>::op_arrow(&raw const value)) {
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
        context: Local<Context>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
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
    pub v8Value: unsafe fn(*const NumberMirror, *mut Isolate) -> Local<Value>,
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
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Number>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::<Value>::new_T_373::<Number>(value)) };
        this.base.base.vptr = &raw const NumberMirror_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<Number>();
        let mut unserializable = false;
        rt::local!(descriptionValue, String16);
        descriptionForNumber(descriptionValue, value, &raw mut unserializable);
        let _descriptionValue = rt::guard(descriptionValue);
        {
            rt::temp!(t_2, RemoteObject_RemoteObjectBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, __Cr_unique_ptr_RemoteObject_46b3c);
            *t_2.p() = RemoteObject::create();
            *t_3.p() =
                RemoteObject_RemoteObjectBuilder::<2>::build(RemoteObject_RemoteObjectBuilder::<2>::setDescription(
                    RemoteObject_RemoteObjectBuilder::<0>::setType(t_2.live(), {
                        String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Number.p());
                        t_1.live()
                    }),
                    descriptionValue,
                ));
            __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(result, t_3.live());
        }
        if unserializable {
            RemoteObject::setUnserializableValue((*result).op_arrow(), descriptionValue);
        } else {
            RemoteObject::setValue(
                (*result).op_arrow(),
                unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
                    &mut rt::scoped(FundamentalValue::create(Number::Value(Local::<Number>::op_arrow(
                        &raw const value,
                    ))))
                    .0,
                ),
            );
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        result: *mut unique_ptr_PropertyPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<Number>();
        let mut unserializable = false;
        {
            rt::temp!(t_3, PropertyPreview_PropertyPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_PropertyPreview);
            *t_3.p() = PropertyPreview::create();
            *t_4.p() = PropertyPreview_PropertyPreviewBuilder::<6>::build(
                PropertyPreview_PropertyPreviewBuilder::<6>::setValue(
                    PropertyPreview_PropertyPreviewBuilder::<2>::setType(
                        PropertyPreview_PropertyPreviewBuilder::<0>::setName(t_3.live(), name),
                        {
                            String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Number.p());
                            t_1.live()
                        },
                    ),
                    {
                        descriptionForNumber(t_2.p(), value, &raw mut unserializable);
                        t_2.live()
                    },
                ),
            );
            unique_ptr_PropertyPreview::op_assign_unique_ptr_PropertyPreview_ref(result, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local<Context>,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<Number>();
        let mut unserializable = false;
        {
            rt::temp!(t_3, ObjectPreview_ObjectPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_ObjectPreview);
            *t_3.p() = ObjectPreview::create();
            *t_4.p() = ObjectPreview_ObjectPreviewBuilder::<14>::build(
                ObjectPreview_ObjectPreviewBuilder::<6>::setProperties(
                    ObjectPreview_ObjectPreviewBuilder::<2>::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder::<2>::setDescription(
                            ObjectPreview_ObjectPreviewBuilder::<0>::setType(t_3.live(), {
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
                    make_unique_T_712::<vector_unique_ptr_PropertyPreview>(vector_unique_ptr_PropertyPreview::new()),
                ),
            );
            unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(preview, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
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
    pub v8Value: unsafe fn(*const BigIntMirror, *mut Isolate) -> Local<Value>,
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
    pub unsafe fn new(isolate: *mut Isolate, value: Local<BigInt>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::<Value>::new_T_373::<BigInt>(value)) };
        this.base.base.vptr = &raw const BigIntMirror_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<BigInt>();
        rt::local!(description, String16);
        descriptionForBigInt(description, context, value);
        let _description = rt::guard(description);
        {
            rt::temp!(t_3, RemoteObject_RemoteObjectBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, __Cr_unique_ptr_RemoteObject_46b3c);
            *t_3.p() = RemoteObject::create();
            *t_4.p() =
                RemoteObject_RemoteObjectBuilder::<2>::build(RemoteObject_RemoteObjectBuilder::<2>::setDescription(
                    RemoteObject_RemoteObjectBuilder::<2>::setUnserializableValue(
                        RemoteObject_RemoteObjectBuilder::<0>::setType(t_3.live(), {
                            String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Bigint.p());
                            t_1.live()
                        }),
                        description,
                    ),
                    {
                        abbreviateString(t_2.p(), description, kMiddle);
                        t_2.live()
                    },
                ));
            __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(result, t_4.live());
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        preview: *mut unique_ptr_PropertyPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<BigInt>();
        {
            rt::temp!(t_4, PropertyPreview_PropertyPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr_PropertyPreview);
            *t_4.p() = PropertyPreview::create();
            *t_5.p() = PropertyPreview_PropertyPreviewBuilder::<6>::build(
                PropertyPreview_PropertyPreviewBuilder::<6>::setValue(
                    PropertyPreview_PropertyPreviewBuilder::<2>::setType(
                        PropertyPreview_PropertyPreviewBuilder::<0>::setName(t_4.live(), name),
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
                ),
            );
            unique_ptr_PropertyPreview::op_assign_unique_ptr_PropertyPreview_ref(preview, t_5.live());
        }
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local<Context>,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<BigInt>();
        {
            rt::temp!(t_4, ObjectPreview_ObjectPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr_ObjectPreview);
            *t_4.p() = ObjectPreview::create();
            *t_5.p() = ObjectPreview_ObjectPreviewBuilder::<14>::build(
                ObjectPreview_ObjectPreviewBuilder::<6>::setProperties(
                    ObjectPreview_ObjectPreviewBuilder::<2>::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder::<2>::setDescription(
                            ObjectPreview_ObjectPreviewBuilder::<0>::setType(t_4.live(), {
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
                    make_unique_T_712::<vector_unique_ptr_PropertyPreview>(vector_unique_ptr_PropertyPreview::new()),
                ),
            );
            unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(preview, t_5.live());
        }
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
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
    pub v8Value: unsafe fn(*const SymbolMirror, *mut Isolate) -> Local<Value>,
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
    pub unsafe fn new(isolate: *mut Isolate, value: Local<Symbol>) -> Self {
        let mut this = Self { base: ValueMirrorBase::new(isolate, Local::<Value>::new_T_373::<Symbol>(value)) };
        this.base.base.vptr = &raw const SymbolMirror_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        if (*wrapOptions).mode == wrap_mode::kJson {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Object couldn't be returned by value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<Symbol>();
        {
            rt::temp!(t_4, RemoteObject_RemoteObjectBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_5, __Cr_unique_ptr_RemoteObject_46b3c);
            *t_4.p() = RemoteObject::create();
            *t_5.p() =
                RemoteObject_RemoteObjectBuilder::<2>::build(RemoteObject_RemoteObjectBuilder::<2>::setDescription(
                    RemoteObject_RemoteObjectBuilder::<0>::setType(t_4.live(), {
                        String16::ctor_i8_ptr(t_2.p(), *RemoteObject_TypeEnum_Symbol.p());
                        t_2.live()
                    }),
                    {
                        descriptionForSymbol(t_3.p(), context, value);
                        t_3.live()
                    },
                ));
            __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(result, t_5.live());
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        preview: *mut unique_ptr_PropertyPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<Symbol>();
        {
            rt::temp!(t_4, PropertyPreview_PropertyPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr_PropertyPreview);
            *t_4.p() = PropertyPreview::create();
            *t_5.p() = PropertyPreview_PropertyPreviewBuilder::<6>::build(
                PropertyPreview_PropertyPreviewBuilder::<6>::setValue(
                    PropertyPreview_PropertyPreviewBuilder::<2>::setType(
                        PropertyPreview_PropertyPreviewBuilder::<0>::setName(t_4.live(), name),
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
                ),
            );
            unique_ptr_PropertyPreview::op_assign_unique_ptr_PropertyPreview_ref(preview, t_5.live());
        }
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local<Context>,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<Symbol>();
        {
            rt::temp!(t_3, ObjectPreview_ObjectPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_ObjectPreview);
            *t_3.p() = ObjectPreview::create();
            *t_4.p() = ObjectPreview_ObjectPreviewBuilder::<14>::build(
                ObjectPreview_ObjectPreviewBuilder::<6>::setProperties(
                    ObjectPreview_ObjectPreviewBuilder::<2>::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder::<2>::setDescription(
                            ObjectPreview_ObjectPreviewBuilder::<0>::setType(t_3.live(), {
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
                    make_unique_T_712::<vector_unique_ptr_PropertyPreview>(vector_unique_ptr_PropertyPreview::new()),
                ),
            );
            unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(preview, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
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
    pub v8Value: unsafe fn(*const LocationMirror, *mut Isolate) -> Local<Value>,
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
    pub unsafe fn create(function: Local<Function>) -> unique_ptr_LocationMirror {
        Self::create_Local_Object(
            Local::<Object>::new_T_373::<Function>(function),
            Function::ScriptId(Local::<Function>::op_arrow(&raw const function)),
            Function::GetScriptLineNumber(Local::<Function>::op_arrow(&raw const function)),
            Function::GetScriptColumnNumber(Local::<Function>::op_arrow(&raw const function)),
        )
    }

    #[inline]
    pub unsafe fn createForGenerator(value: Local<Object>) -> unique_ptr_LocationMirror {
        let generatorObject = GeneratorObject::Cast(Local::<Value>::new_T_373::<Object>(value));
        if !GeneratorObject::IsSuspended(Local::<GeneratorObject>::op_arrow(&raw const generatorObject)) {
            return Self::create(GeneratorObject::Function(Local::<GeneratorObject>::op_arrow(
                &raw const generatorObject,
            )));
        }
        let mut script = Local::<Script>::new();
        if !MaybeLocal::<Script>::v8_ToLocal_T_const_756_2b9e9(
            &GeneratorObject::Script(Local::<GeneratorObject>::op_arrow(&raw const generatorObject)),
            &raw mut script,
        ) {
            return unique_ptr_LocationMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let suspendedLocation =
            GeneratorObject::SuspendedLocation(Local::<GeneratorObject>::op_arrow(&raw const generatorObject));
        Self::create_Local_Object(
            value,
            Script::Id(Local::<Script>::op_arrow(&raw const script)),
            Location::GetLineNumber(&raw const suspendedLocation),
            Location::GetColumnNumber(&raw const suspendedLocation),
        )
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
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
            rt::temp!(t_8, RemoteObject_RemoteObjectBuilder<0>);
            rt::temp!(t_5, String16);
            rt::temp!(t_6, String16);
            rt::temp!(t_7, String16);
            rt::temp!(t_9, __Cr_unique_ptr_RemoteObject_46b3c);
            *t_8.p() = RemoteObject::create();
            *t_9.p() = RemoteObject_RemoteObjectBuilder::<2>::build(RemoteObject_RemoteObjectBuilder::<2>::setValue(
                RemoteObject_RemoteObjectBuilder::<2>::setDescription(
                    RemoteObject_RemoteObjectBuilder::<2>::setSubtype(
                        RemoteObject_RemoteObjectBuilder::<0>::setType(t_8.live(), {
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
                unique_ptr_Value::__Cr_new_T_192_5224d::<DictionaryValue>(&raw mut location),
            ));
            __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(result, t_9.live());
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr_DictionaryValue,
    ) {
        let mut isKnown = false;
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent());
        unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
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
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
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
        value: Local<Object>,
        scriptId: i32,
        lineNumber: i32,
        columnNumber: i32,
    ) -> unique_ptr_LocationMirror {
        if scriptId == UnboundScript::kNoScriptId {
            return unique_ptr_LocationMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if lineNumber == *Function_kLineOffsetNotFound.p() || columnNumber == *Function_kLineOffsetNotFound.p() {
            return unique_ptr_LocationMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_LocationMirror::new_165(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(value, scriptId, lineNumber, columnNumber),
        ))
    }

    #[inline]
    pub unsafe fn new(value: Local<Object>, scriptId: i32, lineNumber: i32, columnNumber: i32) -> Self {
        let mut this = Self {
            base: ValueMirrorBase::new(Isolate::GetCurrent(), Local::<Value>::new_T_373::<Object>(value)),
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
    pub v8Value: unsafe fn(*const FunctionMirror, *mut Isolate) -> Local<Value>,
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
    pub unsafe fn new(value: Local<Function>) -> Self {
        let mut this =
            Self { base: ValueMirrorBase::new(Isolate::GetCurrent(), Local::<Value>::new_T_373::<Function>(value)) };
        this.base.base.vptr = &raw const FunctionMirror_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<Function>();
        // TODO(alph): drop this functionality.
        if (*wrapOptions).mode == wrap_mode::kJson {
            let mut protocolValue = unique_ptr_Value::new_157();
            let _protocolValue = rt::guard(&raw mut protocolValue);
            toProtocolValue_Local_Context_Local_Value_unique_ptr_Value_ptr(
                ret,
                context,
                Local::<Value>::new_T_373::<Function>(value),
                &raw mut protocolValue,
            );
            let _response = rt::guard(ret);
            if !DispatchResponse::IsSuccess(ret) {
                core::mem::forget(_response);
                return;
            }
            {
                rt::temp!(t_2, RemoteObject_RemoteObjectBuilder<0>);
                rt::temp!(t_1, String16);
                rt::temp!(t_3, __Cr_unique_ptr_RemoteObject_46b3c);
                *t_2.p() = RemoteObject::create();
                *t_3.p() =
                    RemoteObject_RemoteObjectBuilder::<2>::build(RemoteObject_RemoteObjectBuilder::<2>::setValue(
                        RemoteObject_RemoteObjectBuilder::<0>::setType(t_2.live(), {
                            String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Function.p());
                            t_1.live()
                        }),
                        unique_ptr_Value::new(&raw mut protocolValue),
                    ));
                __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(result, t_3.live());
            }
        } else {
            {
                rt::temp!(t_7, RemoteObject_RemoteObjectBuilder<0>);
                rt::temp!(t_4, String16);
                rt::temp!(t_5, String16);
                rt::temp!(t_6, String16);
                rt::temp!(t_8, __Cr_unique_ptr_RemoteObject_46b3c);
                *t_7.p() = RemoteObject::create();
                *t_8.p() = RemoteObject_RemoteObjectBuilder::<2>::build(
                    RemoteObject_RemoteObjectBuilder::<2>::setDescription(
                        RemoteObject_RemoteObjectBuilder::<2>::setClassName(
                            RemoteObject_RemoteObjectBuilder::<0>::setType(t_7.live(), {
                                String16::ctor_i8_ptr(t_4.p(), *RemoteObject_TypeEnum_Function.p());
                                t_4.live()
                            }),
                            {
                                constructorNameForObject(
                                    t_5.p(),
                                    Isolate::GetCurrent(),
                                    Local::<Object>::new_T_373::<Function>(value),
                                );
                                t_5.live()
                            },
                        ),
                        {
                            descriptionForFunction(t_6.p(), value);
                            t_6.live()
                        },
                    ),
                );
                __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(result, t_8.live());
            }
        }
        DispatchResponse::Success(ret);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        result: *mut unique_ptr_PropertyPreview,
    ) {
        {
            rt::temp!(t_3, PropertyPreview_PropertyPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_PropertyPreview);
            *t_3.p() = PropertyPreview::create();
            *t_4.p() = PropertyPreview_PropertyPreviewBuilder::<6>::build(
                PropertyPreview_PropertyPreviewBuilder::<6>::setValue(
                    PropertyPreview_PropertyPreviewBuilder::<2>::setType(
                        PropertyPreview_PropertyPreviewBuilder::<0>::setName(t_3.live(), name),
                        {
                            String16::ctor_i8_ptr(t_1.p(), *RemoteObject_TypeEnum_Function.p());
                            t_1.live()
                        },
                    ),
                    {
                        String16::ctor(t_2.p());
                        t_2.live()
                    },
                ),
            );
            unique_ptr_PropertyPreview::op_assign_unique_ptr_PropertyPreview_ref(result, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local<Context>,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        preview: *mut unique_ptr_ObjectPreview,
    ) {
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, Isolate::GetCurrent())
            .v8_As_const_432_fa655::<Function>();
        {
            rt::temp!(t_3, ObjectPreview_ObjectPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr_ObjectPreview);
            *t_3.p() = ObjectPreview::create();
            *t_4.p() = ObjectPreview_ObjectPreviewBuilder::<14>::build(
                ObjectPreview_ObjectPreviewBuilder::<6>::setProperties(
                    ObjectPreview_ObjectPreviewBuilder::<2>::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder::<2>::setDescription(
                            ObjectPreview_ObjectPreviewBuilder::<0>::setType(t_3.live(), {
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
                    make_unique_T_712::<vector_unique_ptr_PropertyPreview>(vector_unique_ptr_PropertyPreview::new()),
                ),
            );
            unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(preview, t_4.live());
        }
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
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

pub unsafe fn isArrayLike(context: Local<Context>, object: Local<Object>, length: *mut usize) -> bool {
    if Value::IsArray(Local::<Object>::op_arrow(&raw const object) as *const Value) {
        *length = Array::Length(Local::<Array>::op_arrow(&object.v8_As_const_432_fa655::<Array>())) as usize;
        return true;
    }
    if Value::IsArgumentsObject(Local::<Object>::op_arrow(&raw const object) as *const Value) {
        let isolate = Isolate::GetCurrent();
        rt::local!(tryCatch, TryCatch);
        TryCatch::ctor(tryCatch, isolate);
        let _tryCatch = rt::guard(tryCatch);
        rt::local!(microtasksScope, MicrotasksScope);
        MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(microtasksScope);
        let mut lengthDescriptor = Local::<Value>::new();
        if {
            rt::temp!(t_1, String16);
            !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::GetOwnPropertyDescriptor(
                    Local::<Object>::op_arrow(&raw const object),
                    context,
                    Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
                        String16::ctor_i8_ptr(t_1.p(), c"length".as_ptr());
                        t_1.live()
                    })),
                ),
                &raw mut lengthDescriptor,
            )
        } {
            return false;
        }
        let mut lengthValue = Local::<Value>::new();
        if {
            rt::temp!(t_2, String16);
            !Value::IsObject(Local::<Value>::op_arrow(&raw const lengthDescriptor))
                || !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get_Local_Context_Local_Value(
                        Local::<Object>::op_arrow(&lengthDescriptor.v8_As_const_432_fa655::<Object>()),
                        context,
                        Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_2.p(), c"value".as_ptr());
                            t_2.live()
                        })),
                    ),
                    &raw mut lengthValue,
                )
                || !Value::IsUint32(Local::<Value>::op_arrow(&raw const lengthValue))
        } {
            return false;
        }
        *length = Uint32::Value(Local::<Uint32>::op_arrow(&lengthValue.v8_As_const_432_fa655::<Uint32>())) as usize;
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
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).value);
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).key);
    }

    #[inline]
    pub unsafe fn getEntries(
        context: Local<Context>,
        object: Local<Object>,
        limit: usize,
        overflow: *mut bool,
        mirrors: *mut vector_EntryMirror,
    ) -> bool {
        let isolate = Isolate::GetCurrent();
        let mut isKeyValue = false;
        let mut entries = Local::<Array>::new();
        if !MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
            &Object::PreviewEntries(Local::<Object>::op_arrow(&raw const object), &raw mut isKeyValue),
            &raw mut entries,
        ) {
            return false;
        }
        let mut i: u32 = 0;
        while i < Array::Length(Local::<Array>::op_arrow(&raw const entries)) {
            'next: {
                let mut tmp = Local::<Value>::new();
                let mut keyMirror = unique_ptr_ValueMirror::new_157();
                let _keyMirror = rt::guard(&raw mut keyMirror);
                if isKeyValue
                    && MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                        &Object::Get(Local::<Array>::op_arrow(&raw const entries) as *mut Object, context, i),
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
                let mut valueMirror = unique_ptr_ValueMirror::new_157();
                let _valueMirror = rt::guard(&raw mut valueMirror);
                if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get(
                        Local::<Array>::op_arrow(&raw const entries) as *mut Object,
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
        vector_String16::__Cr_dtor_2ee67(&raw mut (*this).m_blocklist);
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
        vector_String16::ctor_vector_String16_ref(&raw mut (*this).m_blocklist, blocklist);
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
            || !Value::IsFunction(Local::<Value>::op_arrow(&{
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
        if !__Cr_op_eq_T_T_bc68b::<String16>(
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
        vector_PropertyMirror::push_back_PropertyMirror_ref((*this).m_mirrors, mirror);
        true
    }
}

pub unsafe fn getPropertiesForPreview(
    context: Local<Context>,
    object: Local<Object>,
    nameLimit: *mut i32,
    indexLimit: *mut i32,
    overflow: *mut bool,
    properties: *mut vector_PropertyMirror,
) -> bool {
    let mut blocklist = vector_String16::new();
    let _blocklist = rt::guard(&raw mut blocklist);
    let mut length: usize = 0;
    if isArrayLike(context, object, &raw mut length)
        || Value::IsStringObject(Local::<Object>::op_arrow(&raw const object) as *const Value)
    {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"length".as_ptr());
            vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_1.live());
        }
    } else if WasmValueObject::IsWasmValueObject(Local::<Value>::new_T_373::<Object>(object)) {
        {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"type".as_ptr());
            vector_String16::__Cr_push_back_String16_ref_72965(&raw mut blocklist, t_2.live());
        }
    } else {
        let this_3 = clientFor(context);
        let mut clientSubtype: unique_ptr_StringBuffer = ((**(this_3 as *const *const V8InspectorClient_vtable))
            .valueSubtype)(
            this_3,
            rt::same_bytes(Local::<Value>::new_T_373::<Object>(object)),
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
    if Value::IsArrayBuffer(Local::<Object>::op_arrow(&raw const object) as *const Value)
        || Value::IsSharedArrayBuffer(Local::<Object>::op_arrow(&raw const object) as *const Value)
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
    let skipIndex: i32 = if Value::IsStringObject(Local::<Object>::op_arrow(&raw const object) as *const Value) {
        String_::Length(Local::<String_>::op_arrow(&StringObject::ValueOf(Local::<StringObject>::op_arrow(
            &object.v8_As_const_432_fa655::<StringObject>(),
        ))))
        .wrapping_add(1)
    } else {
        -1
    };
    rt::local!(accumulator, PreviewPropertyAccumulator);
    PreviewPropertyAccumulator::ctor(
        accumulator,
        Isolate::GetCurrent(),
        &raw const blocklist,
        skipIndex,
        nameLimit,
        indexLimit,
        overflow,
        properties,
    );
    let _accumulator = rt::guard(accumulator);
    ValueMirror::getProperties(
        context,
        object,
        false,
        false,
        false,
        accumulator as *mut ValueMirror_PropertyAccumulator,
    )
}

pub unsafe fn getInternalPropertiesForPreview(
    context: Local<Context>,
    object: Local<Object>,
    nameLimit: *mut i32,
    overflow: *mut bool,
    properties: *mut vector_InternalPropertyMirror,
) {
    let mut mirrors = vector_InternalPropertyMirror::new();
    let _mirrors = rt::guard(&raw mut mirrors);
    ValueMirror::getInternalProperties(context, object, &raw mut mirrors);
    let mut allowlist = vector_String16::new();
    let _allowlist = rt::guard(&raw mut allowlist);
    if Value::IsBooleanObject(Local::<Object>::op_arrow(&raw const object) as *const Value)
        || Value::IsNumberObject(Local::<Object>::op_arrow(&raw const object) as *const Value)
        || Value::IsStringObject(Local::<Object>::op_arrow(&raw const object) as *const Value)
        || Value::IsSymbolObject(Local::<Object>::op_arrow(&raw const object) as *const Value)
        || Value::IsBigIntObject(Local::<Object>::op_arrow(&raw const object) as *const Value)
    {
        vector_String16::__Cr_emplace_back_i8_array_ref_1091_405fd::<19>(
            &raw mut allowlist,
            c"[[PrimitiveValue]]".as_ptr() as *const [i8; 19],
        );
    } else if Value::IsPromise(Local::<Object>::op_arrow(&raw const object) as *const Value) {
        vector_String16::__Cr_emplace_back_i8_array_ref_1091_405fd::<17>(
            &raw mut allowlist,
            c"[[PromiseState]]".as_ptr() as *const [i8; 17],
        );
        vector_String16::__Cr_emplace_back_i8_array_ref_1091_405fd::<18>(
            &raw mut allowlist,
            c"[[PromiseResult]]".as_ptr() as *const [i8; 18],
        );
    } else if Value::IsGeneratorObject(Local::<Object>::op_arrow(&raw const object) as *const Value) {
        vector_String16::__Cr_emplace_back_i8_array_ref_1091_405fd::<19>(
            &raw mut allowlist,
            c"[[GeneratorState]]".as_ptr() as *const [i8; 19],
        );
    } else if Value::IsWeakRef(Local::<Object>::op_arrow(&raw const object) as *const Value) {
        vector_String16::__Cr_emplace_back_i8_array_ref_1091_405fd::<18>(
            &raw mut allowlist,
            c"[[WeakRefTarget]]".as_ptr() as *const [i8; 18],
        );
    } else if Value::IsModuleNamespaceObject(Local::<Object>::op_arrow(&raw const object) as *const Value) {
        // Having it in the preview lets the front-end tell an unevaluated namespace
        // from an evaluated one without a second round trip.
        vector_String16::__Cr_emplace_back_i8_array_ref_1091_405fd::<17>(
            &raw mut allowlist,
            c"[[ModuleStatus]]".as_ptr() as *const [i8; 17],
        );
    }
    for mirror in rt::each(
        vector_InternalPropertyMirror::begin(&raw mut mirrors).__i_,
        vector_InternalPropertyMirror::end(&raw mut mirrors).__i_,
    ) {
        if __Cr_op_eq_T_T_bc68b::<String16>(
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
        vector_InternalPropertyMirror::push_back_InternalPropertyMirror_ref(properties, mirror);
    }
}

pub unsafe fn getPrivatePropertiesForPreview(
    context: Local<Context>,
    object: Local<Object>,
    nameLimit: *mut i32,
    overflow: *mut bool,
    privateProperties: *mut vector_unique_ptr_PropertyPreview,
) {
    rt::local!(mirrors, vector_PrivatePropertyMirror);
    ValueMirror::getPrivateProperties(mirrors, context, object, /* accessPropertiesOnly */ false);
    let _mirrors = rt::guard(mirrors);
    for mirror in
        rt::each(vector_PrivatePropertyMirror::begin(mirrors).__i_, vector_PrivatePropertyMirror::end(mirrors).__i_)
    {
        let mut propertyPreview = unique_ptr_PropertyPreview::new_157();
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
                rt::temp!(t_3, PropertyPreview_PropertyPreviewBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_4, unique_ptr_PropertyPreview);
                *t_3.p() = PropertyPreview::create();
                *t_4.p() = PropertyPreview_PropertyPreviewBuilder::<6>::build(
                    PropertyPreview_PropertyPreviewBuilder::<2>::setType(
                        PropertyPreview_PropertyPreviewBuilder::<0>::setName(t_3.live(), &raw const (*mirror).name),
                        {
                            String16::ctor_i8_ptr(t_2.p(), *PropertyPreview_TypeEnum_Accessor.p());
                            t_2.live()
                        },
                    ),
                );
                unique_ptr_PropertyPreview::op_assign_unique_ptr_PropertyPreview_ref(
                    &raw mut propertyPreview,
                    t_4.live(),
                );
            }
        }
        if !propertyPreview.to_bool() {
            continue;
        }
        if *nameLimit == 0 {
            *overflow = true;
            return;
        }
        *nameLimit = (*nameLimit).wrapping_sub(1);
        vector_unique_ptr_PropertyPreview::__Cr_emplace_back_T_1091_e9251(privateProperties, &raw mut propertyPreview);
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
    pub v8Value: unsafe fn(*const ObjectMirror, *mut Isolate) -> Local<Value>,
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
    pub unsafe fn ctor(this: *mut Self, value: Local<Object>, description: *const String16) {
        *(this as *mut ValueMirrorBase) =
            ValueMirrorBase::new(Isolate::GetCurrent(), Local::<Value>::new_T_373::<Object>(value));
        (*this).base.base.vptr = &raw const ObjectMirror_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_description, description);
        (*this).m_hasSubtype = false;
        String16::ctor(&raw mut (*this).m_subtype);
    }

    #[inline]
    pub unsafe fn ctor_String16_ref(
        this: *mut Self,
        value: Local<Object>,
        subtype: *const String16,
        description: *const String16,
    ) {
        *(this as *mut ValueMirrorBase) =
            ValueMirrorBase::new(Isolate::GetCurrent(), Local::<Value>::new_T_373::<Object>(value));
        (*this).base.base.vptr = &raw const ObjectMirror_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_description, description);
        (*this).m_hasSubtype = true;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_subtype, subtype);
    }

    #[inline]
    pub unsafe fn buildRemoteObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, isolate).v8_As_const_432_fa655::<Object>();
        if (*wrapOptions).mode == wrap_mode::kJson {
            let mut protocolValue = unique_ptr_Value::new_157();
            let _protocolValue = rt::guard(&raw mut protocolValue);
            toProtocolValue_Local_Context_Local_Value_unique_ptr_Value_ptr(
                ret,
                context,
                Local::<Value>::new_T_373::<Object>(value),
                &raw mut protocolValue,
            );
            let _response = rt::guard(ret);
            if !DispatchResponse::IsSuccess(ret) {
                core::mem::forget(_response);
                return;
            }
            {
                rt::temp!(t_3, RemoteObject_RemoteObjectBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_4, __Cr_unique_ptr_RemoteObject_46b3c);
                *t_3.p() = RemoteObject::create();
                *t_4.p() =
                    RemoteObject_RemoteObjectBuilder::<2>::build(RemoteObject_RemoteObjectBuilder::<2>::setValue(
                        RemoteObject_RemoteObjectBuilder::<0>::setType(t_3.live(), {
                            String16::ctor_i8_ptr(t_2.p(), *RemoteObject_TypeEnum_Object.p());
                            t_2.live()
                        }),
                        unique_ptr_Value::new(&raw mut protocolValue),
                    ));
                __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(result, t_4.live());
            }
        } else {
            {
                rt::temp!(t_7, RemoteObject_RemoteObjectBuilder<0>);
                rt::temp!(t_5, String16);
                rt::temp!(t_6, String16);
                rt::temp!(t_8, __Cr_unique_ptr_RemoteObject_46b3c);
                *t_7.p() = RemoteObject::create();
                *t_8.p() = RemoteObject_RemoteObjectBuilder::<2>::build(
                    RemoteObject_RemoteObjectBuilder::<2>::setDescription(
                        RemoteObject_RemoteObjectBuilder::<2>::setClassName(
                            RemoteObject_RemoteObjectBuilder::<0>::setType(t_7.live(), {
                                String16::ctor_i8_ptr(t_5.p(), *RemoteObject_TypeEnum_Object.p());
                                t_5.live()
                            }),
                            {
                                constructorNameForObject(t_6.p(), isolate, value);
                                t_6.live()
                            },
                        ),
                        &raw const (*this).m_description,
                    ),
                );
                __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(result, t_8.live());
            }
            if (*this).m_hasSubtype {
                RemoteObject::setSubtype((*result).op_arrow(), &raw const (*this).m_subtype);
            }
            if (*wrapOptions).mode == wrap_mode::kPreview {
                let mut previewValue = unique_ptr_ObjectPreview::new_157();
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
                        rt::temp!(t_9, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_9.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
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
        context: Local<Context>,
        generatePreviewForTable: bool,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        result: *mut unique_ptr_ObjectPreview,
    ) {
        // forEntry
        Self::buildObjectPreviewInternal(this, context, false, generatePreviewForTable, nameLimit, indexLimit, result);
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local<Context>,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        result: *mut unique_ptr_ObjectPreview,
    ) {
        // forEntry
        // generatePreviewForTable
        Self::buildObjectPreviewInternal(this, context, true, false, nameLimit, indexLimit, result);
    }

    #[inline]
    pub unsafe fn buildPropertyPreview(
        this: *const Self,
        context: Local<Context>,
        name: *const String16,
        result: *mut unique_ptr_PropertyPreview,
    ) {
        {
            rt::temp!(t_4, PropertyPreview_PropertyPreviewBuilder<0>);
            rt::temp!(t_1, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_5, unique_ptr_PropertyPreview);
            *t_4.p() = PropertyPreview::create();
            *t_5.p() = PropertyPreview_PropertyPreviewBuilder::<6>::build(
                PropertyPreview_PropertyPreviewBuilder::<6>::setValue(
                    PropertyPreview_PropertyPreviewBuilder::<2>::setType(
                        PropertyPreview_PropertyPreviewBuilder::<0>::setName(t_4.live(), name),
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
                ),
            );
            unique_ptr_PropertyPreview::op_assign_unique_ptr_PropertyPreview_ref(result, t_5.live());
        }
        if (*this).m_hasSubtype {
            PropertyPreview::setSubtype((*result).op_arrow(), &raw const (*this).m_subtype);
        }
    }

    #[inline]
    pub unsafe fn buildDeepSerializedValue(
        ret: *mut DispatchResponse,
        this: *const Self,
        context: Local<Context>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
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
        context: Local<Context>,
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
        let mut properties =
            make_unique_T_712::<vector_unique_ptr_PropertyPreview>(vector_unique_ptr_PropertyPreview::new());
        let _properties = rt::guard(&raw mut properties);
        let mut entriesPreview = unique_ptr_vector_unique_ptr_EntryPreview::new_157();
        let _entriesPreview = rt::guard(&raw mut entriesPreview);
        let mut overflow = false;
        let mut value = ValueMirrorBase::v8Value(this as *const ValueMirrorBase, isolate);
        while Value::IsProxy(Local::<Value>::op_arrow(&raw const value)) {
            value = Proxy::GetTarget(Local::<Proxy>::op_arrow(&value.v8_As_const_432_fa655::<Proxy>()));
        }
        if Value::IsObject(Local::<Value>::op_arrow(&raw const value))
            && !Value::IsProxy(Local::<Value>::op_arrow(&raw const value))
        {
            let objectForPreview = value.v8_As_const_432_fa655::<Object>();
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
                    let mut propertyPreview = unique_ptr_PropertyPreview::new_157();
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
                        vector_unique_ptr_PropertyPreview::__Cr_emplace_back_T_1091_e9251(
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
                        let mut preview = unique_ptr_PropertyPreview::new_157();
                        let _preview = rt::guard(&raw mut preview);
                        let mut valuePreview = unique_ptr_ObjectPreview::new_157();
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
                                rt::temp!(t_5, PropertyPreview_PropertyPreviewBuilder<0>);
                                rt::temp!(t_4, String16);
                                rt::temp!(t_6, unique_ptr_PropertyPreview);
                                *t_5.p() = PropertyPreview::create();
                                *t_6.p() = PropertyPreview_PropertyPreviewBuilder::<6>::build(
                                    PropertyPreview_PropertyPreviewBuilder::<2>::setType(
                                        PropertyPreview_PropertyPreviewBuilder::<0>::setName(
                                            t_5.live(),
                                            &raw const (*vector_PropertyMirror::op_index(&raw mut mirrors, i)).name,
                                        ),
                                        {
                                            String16::ctor_i8_ptr(t_4.p(), *PropertyPreview_TypeEnum_Accessor.p());
                                            t_4.live()
                                        },
                                    ),
                                );
                                unique_ptr_PropertyPreview::op_assign_unique_ptr_PropertyPreview_ref(
                                    &raw mut preview,
                                    t_6.live(),
                                );
                            }
                        }
                        if valuePreview.to_bool() {
                            PropertyPreview::setValuePreview(
                                preview.op_arrow(),
                                unique_ptr_ObjectPreview::new(&raw mut valuePreview),
                            );
                        }
                        vector_unique_ptr_PropertyPreview::__Cr_emplace_back_T_1091_e9251(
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
                    unique_ptr_vector_unique_ptr_EntryPreview::op_assign_unique_ptr_vector_unique_ptr_EntryPreview_ref(
                        &raw mut entriesPreview,
                        &mut rt::scoped(make_unique_T_712::<vector_unique_ptr_EntryPreview>(
                            vector_unique_ptr_EntryPreview::new(),
                        ))
                        .0,
                    );
                    for entry in rt::each(
                        vector_EntryMirror::begin(&raw mut entries).__i_,
                        vector_EntryMirror::end(&raw mut entries).__i_,
                    ) {
                        let mut valuePreview = unique_ptr_ObjectPreview::new_157();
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
                        let mut keyPreview = unique_ptr_ObjectPreview::new_157();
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
                        let mut entryPreview = EntryPreview_EntryPreviewBuilder::<2>::build(
                            EntryPreview_EntryPreviewBuilder::<0>::setValue(
                                &mut rt::scoped(EntryPreview::create()).0,
                                unique_ptr_ObjectPreview::new(&raw mut valuePreview),
                            ),
                        );
                        let _entryPreview = rt::guard(&raw mut entryPreview);
                        if keyPreview.to_bool() {
                            EntryPreview::setKey(
                                entryPreview.op_arrow(),
                                unique_ptr_ObjectPreview::new(&raw mut keyPreview),
                            );
                        }
                        vector_unique_ptr_EntryPreview::__Cr_emplace_back_T_1091_e9251(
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
            rt::temp!(t_10, ObjectPreview_ObjectPreviewBuilder<0>);
            rt::temp!(t_9, String16);
            rt::temp!(t_11, unique_ptr_ObjectPreview);
            *t_10.p() = ObjectPreview::create();
            *t_11.p() = ObjectPreview_ObjectPreviewBuilder::<14>::build(
                ObjectPreview_ObjectPreviewBuilder::<6>::setProperties(
                    ObjectPreview_ObjectPreviewBuilder::<2>::setOverflow(
                        ObjectPreview_ObjectPreviewBuilder::<2>::setDescription(
                            ObjectPreview_ObjectPreviewBuilder::<0>::setType(t_10.live(), {
                                String16::ctor_i8_ptr(t_9.p(), *RemoteObject_TypeEnum_Object.p());
                                t_9.live()
                            }),
                            &raw const (*this).m_description,
                        ),
                        overflow,
                    ),
                    unique_ptr_1129::new(&raw mut properties),
                ),
            );
            unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(result, t_11.live());
        }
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

pub unsafe fn nativeGetterCallback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let mut name = Local::<Value>::new();
    let mut object = Local::<Value>::new();
    {
        rt::local!(throwJs, Isolate_DisallowJavascriptExecutionScope);
        Isolate_DisallowJavascriptExecutionScope::ctor(
            throwJs,
            isolate,
            Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
        );
        let _throwJs = rt::guard(throwJs);
        let data = FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
        .v8_As_const_432_fa655::<Value>()
        .v8_As_const_432_fa655::<Array>();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 0),
            &raw mut name,
        ) {
            return;
        }
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 1),
            &raw mut object,
        ) || !Value::IsObject(Local::<Value>::op_arrow(&raw const object))
        {
            return;
        }
    }
    let mut value = Local::<Value>::new();
    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&object.v8_As_const_432_fa655::<Object>()),
            context,
            name,
        ),
        &raw mut value,
    ) {
        return;
    }
    ReturnValue::<Value>::Set_T::<Value>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        value,
    );
}

pub unsafe fn createNativeGetter(
    context: Local<Context>,
    object: Local<Value>,
    name: Local<Name>,
) -> unique_ptr_ValueMirror {
    let isolate = Isolate::GetCurrent();
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    let data = Array::New(isolate, 2);
    if createDataProperty(context, data, 0, Local::<Value>::new_T_373::<Name>(name)).v8_IsNothing_const_179c1() {
        return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if createDataProperty(context, data, 1, object).v8_IsNothing_const_179c1() {
        return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    let mut function = Local::<Function>::new();
    if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
        &Function::New(
            context,
            Some(nativeGetterCallback),
            Local::<Data>::new_T_373::<Array>(data),
            0,
            constructor_behavior::kThrow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut function,
    ) {
        return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    ValueMirror::create(context, Local::<Value>::new_T_373::<Function>(function))
}

pub unsafe fn nativeSetterCallback(info: *const FunctionCallbackInfo<Value>) {
    if FunctionCallbackInfo::<Value>::Length(info) < 1 {
        return;
    }
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let context = Isolate::GetCurrentContext(isolate);
    let mut name = Local::<Value>::new();
    let mut object = Local::<Value>::new();
    {
        rt::local!(throwJs, Isolate_DisallowJavascriptExecutionScope);
        Isolate_DisallowJavascriptExecutionScope::ctor(
            throwJs,
            isolate,
            Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
        );
        let _throwJs = rt::guard(throwJs);
        let data = FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
        .v8_As_const_432_fa655::<Value>()
        .v8_As_const_432_fa655::<Array>();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 0),
            &raw mut name,
        ) {
            return;
        }
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 1),
            &raw mut object,
        ) || !Value::IsObject(Local::<Value>::op_arrow(&raw const object))
        {
            return;
        }
    }
    if !Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&object.v8_As_const_432_fa655::<Object>()),
        context,
        name,
        FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0),
    )
    .v8_IsNothing_const_179c1()
    {}
}

pub unsafe fn createNativeSetter(
    context: Local<Context>,
    object: Local<Value>,
    name: Local<Name>,
) -> unique_ptr_ValueMirror {
    let isolate = Isolate::GetCurrent();
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    let data = Array::New(isolate, 2);
    if createDataProperty(context, data, 0, Local::<Value>::new_T_373::<Name>(name)).v8_IsNothing_const_179c1() {
        return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    if createDataProperty(context, data, 1, object).v8_IsNothing_const_179c1() {
        return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    let mut function = Local::<Function>::new();
    if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
        &Function::New(
            context,
            Some(nativeSetterCallback),
            Local::<Data>::new_T_373::<Array>(data),
            1,
            constructor_behavior::kThrow,
            side_effect_type::kHasSideEffect,
        ),
        &raw mut function,
    ) {
        return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    ValueMirror::create(context, Local::<Value>::new_T_373::<Function>(function))
}

pub unsafe fn doesAttributeHaveObservableSideEffectOnGet(
    context: Local<Context>,
    object: Local<Object>,
    name: Local<Name>,
) -> bool {
    // TODO(dgozman): we should remove this, annotate more embedder properties as
    // side-effect free, and call all getters which do not produce side effects.
    if !Value::IsString(Local::<Name>::op_arrow(&raw const name) as *const Value) {
        return false;
    }
    let isolate = Isolate::GetCurrent();
    if {
        rt::temp!(t_1, String16);
        !String_::StringEquals(
            Local::<String_>::op_arrow(&name.v8_As_const_432_fa655::<String_>()),
            toV8String(isolate, {
                String16::ctor_i8_ptr(t_1.p(), c"body".as_ptr());
                t_1.live()
            }),
        )
    } {
        return false;
    }
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    let mut request = Local::<Value>::new();
    if {
        rt::temp!(t_2, String16);
        MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetRealNamedProperty(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                context,
                Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_2.p(), c"Request".as_ptr());
                    t_2.live()
                })),
            ),
            &raw mut request,
        )
    } {
        if Value::IsObject(Local::<Value>::op_arrow(&raw const request))
            && Value::InstanceOf(
                Local::<Object>::op_arrow(&raw const object) as *mut Value,
                context,
                request.v8_As_const_432_fa655::<Object>(),
            )
            .FromMaybe(&false)
        {
            return true;
        }
    }
    if TryCatch::HasCaught(tryCatch) {
        if TryCatch::HasTerminated(tryCatch) {
            return true;
        }
        TryCatch::Reset(tryCatch);
    }
    let mut response = Local::<Value>::new();
    if {
        rt::temp!(t_3, String16);
        MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetRealNamedProperty(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                context,
                Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_3.p(), c"Response".as_ptr());
                    t_3.live()
                })),
            ),
            &raw mut response,
        )
    } {
        if Value::IsObject(Local::<Value>::op_arrow(&raw const response))
            && Value::InstanceOf(
                Local::<Object>::op_arrow(&raw const object) as *mut Value,
                context,
                response.v8_As_const_432_fa655::<Object>(),
            )
            .FromMaybe(&false)
        {
            return true;
        }
    }
    TryCatch::HasTerminated(tryCatch)
}

impl ValueMirror {
    pub unsafe fn dtor(this: *mut Self) { (*this).vptr = &raw const ValueMirror_VTABLE.0.0.slots as *const rt::Table; }

    pub unsafe fn getProperties(
        context: Local<Context>,
        mut object: Local<Object>,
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
        rt::local!(tryCatch, TryCatch);
        TryCatch::ctor(tryCatch, isolate);
        let _tryCatch = rt::guard(tryCatch);
        let mut set = Set::New(isolate);
        rt::local!(microtasksScope, MicrotasksScope);
        MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(microtasksScope);
        let internalType = v8InternalValueTypeFrom(context, Local::<Value>::new_T_373::<Object>(object));
        if internalType == v8_internal_value_type::kScope {
            let mut value = Local::<Value>::new();
            if {
                rt::temp!(t_1, String16);
                !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get_Local_Context_Local_Value(
                        Local::<Object>::op_arrow(&raw const object),
                        context,
                        Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_1.p(), c"object".as_ptr());
                            t_1.live()
                        })),
                    ),
                    &raw mut value,
                ) || !Value::IsObject(Local::<Value>::op_arrow(&raw const value))
            } {
                return false;
            } else {
                object = value.v8_As_const_432_fa655::<Object>();
            }
        }
        if internalType == v8_internal_value_type::kScopeList
            || internalType == v8_internal_value_type::kPrivateMethodList
        {
            if {
                rt::temp!(t_2, String16);
                !MaybeLocal::<Set>::v8_ToLocal_T_const_756_2b9e9(
                    &Set::Add(
                        Local::<Set>::op_arrow(&raw const set),
                        context,
                        Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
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
            rt::check!(TryCatch::HasCaught(tryCatch), V8_Fatal, c"tryCatch.HasCaught()");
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
            let v8Name: Local<Name> = DebugPropertyIterator::name(this_5 as *const DebugPropertyIterator);
            let result =
                Set::Has(Local::<Set>::op_arrow(&raw const set), context, Local::<Value>::new_T_373::<Name>(v8Name));
            if result.v8_IsNothing_const_179c1() {
                return false;
            }
            if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result) {
                let this_6 = iterator.op_arrow();
                if !DebugPropertyIterator::Advance(this_6 as *mut DebugPropertyIterator).FromMaybe(&false) {
                    rt::check!(TryCatch::HasCaught(tryCatch), V8_Fatal, c"tryCatch.HasCaught()");
                    return false;
                }
                continue;
            }
            if !MaybeLocal::<Set>::v8_ToLocal_T_const_756_2b9e9(
                &Set::Add(Local::<Set>::op_arrow(&raw const set), context, Local::<Value>::new_T_373::<Name>(v8Name)),
                &raw mut set,
            ) {
                return false;
            }
            rt::local!(name, String16);
            String16::ctor(name);
            let _name = rt::guard(name);
            let mut symbolMirror = unique_ptr_ValueMirror::new_157();
            let _symbolMirror = rt::guard(&raw mut symbolMirror);
            if Value::IsString(Local::<Name>::op_arrow(&raw const v8Name) as *const Value) {
                {
                    rt::temp!(t_7, String16);
                    toProtocolString(t_7.p(), isolate, v8Name.v8_As_const_432_fa655::<String_>());
                    String16::v8_inspector_op_assign_String16_ref_3cee2(name, t_7.live());
                }
            } else {
                let symbol = v8Name.v8_As_const_432_fa655::<Symbol>();
                {
                    rt::temp!(t_8, String16);
                    descriptionForSymbol(t_8.p(), context, symbol);
                    String16::v8_inspector_op_assign_String16_ref_3cee2(name, t_8.live());
                }
                unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                    &raw mut symbolMirror,
                    &mut rt::scoped(Self::create(context, Local::<Value>::new_T_373::<Symbol>(symbol))).0,
                );
            }
            let mut attributes: PropertyAttribute = 0;
            let mut valueMirror = unique_ptr_ValueMirror::new_157();
            let _valueMirror = rt::guard(&raw mut valueMirror);
            let mut getterMirror = unique_ptr_ValueMirror::new_157();
            let _getterMirror = rt::guard(&raw mut getterMirror);
            let mut setterMirror = unique_ptr_ValueMirror::new_157();
            let _setterMirror = rt::guard(&raw mut setterMirror);
            let mut exceptionMirror = unique_ptr_ValueMirror::new_157();
            let _exceptionMirror = rt::guard(&raw mut exceptionMirror);
            let mut writable = false;
            let mut enumerable = false;
            let mut configurable = false;
            let mut isAccessorProperty = false;
            rt::local!(tryCatchAttributes, TryCatch);
            TryCatch::ctor(tryCatchAttributes, isolate);
            let _tryCatchAttributes = rt::guard(tryCatchAttributes);
            let this_9 = iterator.op_arrow();
            if !Maybe::<u32>::v8_To_T_const_78c1d(
                &DebugPropertyIterator::attributes(this_9 as *mut DebugPropertyIterator),
                &raw mut attributes,
            ) {
                unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                    &raw mut exceptionMirror,
                    &mut rt::scoped(Self::create(context, TryCatch::Exception(tryCatchAttributes))).0,
                );
            } else {
                let this_10 = iterator.op_arrow();
                if DebugPropertyIterator::is_native_accessor(this_10 as *mut DebugPropertyIterator) {
                    let this_11 = iterator.op_arrow();
                    if DebugPropertyIterator::has_native_getter(this_11 as *mut DebugPropertyIterator) {
                        unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                            &raw mut getterMirror,
                            &mut rt::scoped(createNativeGetter(
                                context,
                                Local::<Value>::new_T_373::<Object>(object),
                                v8Name,
                            ))
                            .0,
                        );
                    }
                    let this_12 = iterator.op_arrow();
                    if DebugPropertyIterator::has_native_setter(this_12 as *mut DebugPropertyIterator) {
                        unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                            &raw mut setterMirror,
                            &mut rt::scoped(createNativeSetter(
                                context,
                                Local::<Value>::new_T_373::<Object>(object),
                                v8Name,
                            ))
                            .0,
                        );
                    }
                    writable = (attributes & ReadOnly) as i32 == 0;
                    enumerable = (attributes & DontEnum) as i32 == 0;
                    configurable = (attributes & DontDelete) as i32 == 0;
                    isAccessorProperty = getterMirror.to_bool() || setterMirror.to_bool();
                } else {
                    rt::local!(tryCatchDescriptor, TryCatch);
                    TryCatch::ctor(tryCatchDescriptor, isolate);
                    let _tryCatchDescriptor = rt::guard(tryCatchDescriptor);
                    let mut descriptor = PropertyDescriptor::new();
                    let this_13 = iterator.op_arrow();
                    if !Maybe::<PropertyDescriptor>::v8_To_T_const_14235(
                        &DebugPropertyIterator::descriptor(this_13 as *mut DebugPropertyIterator),
                        &raw mut descriptor,
                    ) {
                        unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                            &raw mut exceptionMirror,
                            &mut rt::scoped(Self::create(context, TryCatch::Exception(tryCatchDescriptor))).0,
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
                        let mut getterFunction = Local::<Function>::new();
                        if !descriptor.get.base.base.IsEmpty() {
                            let get = descriptor.get;
                            unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                                &raw mut getterMirror,
                                &mut rt::scoped(Self::create(context, get)).0,
                            );
                            if Value::IsFunction(Local::<Value>::op_arrow(&raw const get)) {
                                getterFunction = get.v8_As_const_432_fa655::<Function>();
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
                            String16::op_ne(name, t_14.live())
                                && !getterFunction.base.base.IsEmpty()
                                && isBuiltinGetter(getterFunction)
                                && !doesAttributeHaveObservableSideEffectOnGet(context, object, v8Name)
                        } {
                            rt::local!(tryCatchFunction, TryCatch);
                            TryCatch::ctor(tryCatchFunction, isolate);
                            let _tryCatchFunction = rt::guard(tryCatchFunction);
                            let mut value = Local::<Value>::new();
                            if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                                &Object::Get_Local_Context_Local_Value(
                                    Local::<Object>::op_arrow(&raw const object),
                                    context,
                                    Local::<Value>::new_T_373::<Name>(v8Name),
                                ),
                                &raw mut value,
                            ) {
                                if Value::IsPromise(Local::<Value>::op_arrow(&raw const value))
                                    && Promise::State(Local::<Promise>::op_arrow(
                                        &value.v8_As_const_432_fa655::<Promise>(),
                                    )) == Promise::kRejected
                                {
                                    Promise::MarkAsHandled(Local::<Promise>::op_arrow(
                                        &value.v8_As_const_432_fa655::<Promise>(),
                                    ));
                                } else {
                                    unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                                        &raw mut valueMirror,
                                        &mut rt::scoped(Self::create(context, value)).0,
                                    );
                                    unique_ptr_ValueMirror::__Cr_op_assign_mutrtcvoid_17b9c(
                                        &raw mut setterMirror,
                                        std::ptr::null_mut::<rt::c_void>(),
                                    );
                                    unique_ptr_ValueMirror::__Cr_op_assign_mutrtcvoid_17b9c(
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
            String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut mirror.name, name);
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
                rt::check!(TryCatch::HasCaught(tryCatchAttributes), V8_Fatal, c"tryCatchAttributes.HasCaught()");
                return false;
            }
        }
        true
    }

    pub unsafe fn getInternalProperties(
        context: Local<Context>,
        object: Local<Object>,
        mirrors: *mut vector_InternalPropertyMirror,
    ) {
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            return;
        }
        rt::local!(microtasksScope, MicrotasksScope);
        MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(microtasksScope);
        rt::local!(tryCatch, TryCatch);
        TryCatch::ctor(tryCatch, isolate);
        let _tryCatch = rt::guard(tryCatch);
        if Value::IsFunction(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let function = object.v8_As_const_432_fa655::<Function>();
            let mut location = LocationMirror::create(function);
            let _location = rt::guard(&raw mut location);
            if location.to_bool() {
                {
                    rt::temp!(t_1, InternalPropertyMirror);
                    let v_2 = t_1.p();
                    String16::ctor_i8_ptr(&raw mut (*v_2).name, c"[[FunctionLocation]]".as_ptr());
                    (*v_2).value = unique_ptr_ValueMirror::new_LocationMirror_3fff(&raw mut location);
                    vector_InternalPropertyMirror::emplace_back_InternalPropertyMirror(mirrors, t_1.live());
                }
            }
            if Value::IsGeneratorFunction(Local::<Function>::op_arrow(&raw const function) as *const Value) {
                {
                    rt::temp!(t_3, InternalPropertyMirror);
                    let v_4 = t_3.p();
                    String16::ctor_i8_ptr(&raw mut (*v_4).name, c"[[IsGenerator]]".as_ptr());
                    (*v_4).value =
                        Self::create(context, Local::<Value>::new_T_373::<Boolean>(True(Isolate::GetCurrent())));
                    vector_InternalPropertyMirror::emplace_back_InternalPropertyMirror(mirrors, t_3.live());
                }
            }
        }
        if Value::IsGeneratorObject(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let mut location = LocationMirror::createForGenerator(object);
            let _location_2 = rt::guard(&raw mut location);
            if location.to_bool() {
                {
                    rt::temp!(t_5, InternalPropertyMirror);
                    let v_6 = t_5.p();
                    String16::ctor_i8_ptr(&raw mut (*v_6).name, c"[[GeneratorLocation]]".as_ptr());
                    (*v_6).value = unique_ptr_ValueMirror::new_LocationMirror_3fff(&raw mut location);
                    vector_InternalPropertyMirror::emplace_back_InternalPropertyMirror(mirrors, t_5.live());
                }
            }
        }
        if Isolate::IsExecutionTerminating(isolate) {
            return;
        }
        let debugger = V8InspectorImpl::debugger(GetInspector(isolate) as *mut V8InspectorImpl);
        let mut properties = Local::<Array>::new();
        if MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
            &V8Debugger::internalProperties(debugger, context, Local::<Value>::new_T_373::<Object>(object)),
            &raw mut properties,
        ) {
            if Isolate::IsExecutionTerminating(isolate) {
                return;
            }
            let mut i: u32 = 0;
            while i < Array::Length(Local::<Array>::op_arrow(&raw const properties)) {
                'next: {
                    if Isolate::IsExecutionTerminating(isolate) {
                        return;
                    }
                    let mut name = Local::<Value>::new();
                    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                        &Object::Get(Local::<Array>::op_arrow(&raw const properties) as *mut Object, context, i),
                        &raw mut name,
                    ) || !Value::IsString(Local::<Value>::op_arrow(&raw const name))
                    {
                        TryCatch::Reset(tryCatch);
                        if Isolate::IsExecutionTerminating(isolate) {
                            return;
                        }
                        break 'next;
                    }
                    if Isolate::IsExecutionTerminating(isolate) {
                        return;
                    }
                    let mut value = Local::<Value>::new();
                    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                        &Object::Get(
                            Local::<Array>::op_arrow(&raw const properties) as *mut Object,
                            context,
                            i.wrapping_add(1),
                        ),
                        &raw mut value,
                    ) {
                        TryCatch::Reset(tryCatch);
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
                            vector_InternalPropertyMirror::emplace_back_InternalPropertyMirror(mirrors, t_7.live());
                        }
                    }
                }
                i = i.wrapping_add(2);
            }
        }
    }

    pub unsafe fn getPrivateProperties(
        ret: *mut vector_PrivatePropertyMirror,
        context: Local<Context>,
        object: Local<Object>,
        accessorPropertiesOnly: bool,
    ) {
        let mut mirrors = vector_PrivatePropertyMirror::new();
        let _mirrors = rt::guard(&raw mut mirrors);
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            *ret = vector_PrivatePropertyMirror::__Cr_new_T_8c437(&raw mut mirrors);
            return;
        }
        rt::local!(microtasksScope, MicrotasksScope);
        MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(microtasksScope);
        rt::local!(tryCatch, TryCatch);
        TryCatch::ctor(tryCatch, isolate);
        let _tryCatch = rt::guard(tryCatch);
        let mut names = LocalVector::<Value>::new(isolate);
        let _names = rt::guard(&raw mut names);
        let mut values = LocalVector::<Value>::new(isolate);
        let _values = rt::guard(&raw mut values);
        let filter = private_member_filter::kPrivateAccessors | private_member_filter::kPrivateFields;
        if !GetPrivateMembers(context, object, filter, &raw mut names, &raw mut values) {
            *ret = vector_PrivatePropertyMirror::__Cr_new_T_8c437(&raw mut mirrors);
            return;
        }
        let len = LocalVector::<Value>::size(&raw const values);
        for i in 0..len {
            let name = *LocalVector::<Value>::op_index(&raw mut names, i);
            let value = *LocalVector::<Value>::op_index(&raw mut values, i);
            let mut valueMirror = unique_ptr_ValueMirror::new_157();
            let _valueMirror = rt::guard(&raw mut valueMirror);
            let mut getterMirror = unique_ptr_ValueMirror::new_157();
            let _getterMirror = rt::guard(&raw mut getterMirror);
            let mut setterMirror = unique_ptr_ValueMirror::new_157();
            let _setterMirror = rt::guard(&raw mut setterMirror);
            if AccessorPair::IsAccessorPair(value) {
                let accessors = value.v8_As_const_432_fa655::<AccessorPair>();
                let getter = AccessorPair::getter(Local::<AccessorPair>::op_arrow(&raw const accessors));
                let setter = AccessorPair::setter(Local::<AccessorPair>::op_arrow(&raw const accessors));
                if !Value::IsNull(Local::<Value>::op_arrow(&raw const getter)) {
                    unique_ptr_ValueMirror::op_assign_unique_ptr_ValueMirror_ref(
                        &raw mut getterMirror,
                        &mut rt::scoped(Self::create(context, getter)).0,
                    );
                    if Isolate::IsExecutionTerminating(isolate) {
                        *ret = vector_PrivatePropertyMirror::new();
                        return;
                    }
                }
                if !Value::IsNull(Local::<Value>::op_arrow(&raw const setter)) {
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
                vector_PrivatePropertyMirror::emplace_back_PrivatePropertyMirror(&raw mut mirrors, t_1.live());
            }
        }
        *ret = vector_PrivatePropertyMirror::__Cr_new_T_8c437(&raw mut mirrors);
    }
}

pub unsafe fn clientMirror(
    context: Local<Context>,
    value: Local<Object>,
    subtype: *const String16,
) -> unique_ptr_ValueMirror {
    let this_1 = clientFor(context);
    let mut descriptionForValueSubtype: unique_ptr_StringBuffer =
        ((**(this_1 as *const *const V8InspectorClient_vtable)).descriptionForValueSubtype)(
            this_1,
            rt::same_bytes(context),
            rt::same_bytes(Local::<Value>::new_T_373::<Object>(value)),
        );
    let _descriptionForValueSubtype = rt::guard(&raw mut descriptionForValueSubtype);
    if descriptionForValueSubtype.to_bool() {
        return {
            let mut t_5 = rt::room!(StringView);
            rt::temp!(t_2, String16);
            rt::temp!(t_6, unique_ptr_ObjectMirror);
            toString16(t_2.p(), {
                let this_3 = descriptionForValueSubtype.op_arrow() as *const StringBuffer;
                t_5 = ((**(this_3 as *const *const StringBuffer_vtable)).string)(this_3);
                &raw const t_5
            });
            let p_4 = t_2.live();
            *t_6.p() = make_unique_ObjectMirror_0_String16_ref(value, subtype, p_4);
            unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_6.live())
        };
    }
    if {
        rt::temp!(t_7, String16);
        String16::ctor_i8_ptr(t_7.p(), c"error".as_ptr());
        String16::op_eq(subtype, t_7.live())
    } {
        rt::local!(description, String16);
        descriptionForError(description, context, value);
        let _description = rt::guard(description);
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        return unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(
            &mut rt::scoped(make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712(
                value,
                *RemoteObject_SubtypeEnum_Error.p(),
                description,
            ))
            .0,
        );
    }
    if {
        rt::temp!(t_8, String16);
        String16::ctor_i8_ptr(t_8.p(), c"array".as_ptr());
        String16::op_eq(subtype, t_8.live())
            && Value::IsObject(Local::<Object>::op_arrow(&raw const value) as *const Value)
    } {
        let isolate = Isolate::GetCurrent();
        rt::local!(tryCatch, TryCatch);
        TryCatch::ctor(tryCatch, isolate);
        let _tryCatch = rt::guard(tryCatch);
        let mut lengthValue = Local::<Value>::new();
        if {
            rt::temp!(t_9, String16);
            MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const value),
                    context,
                    Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                        String16::ctor_i8_ptr(t_9.p(), c"length".as_ptr());
                        t_9.live()
                    })),
                ),
                &raw mut lengthValue,
            )
        } {
            if Value::IsInt32(Local::<Value>::op_arrow(&raw const lengthValue)) {
                return {
                    let mut t_14 = rt::room!(Local<Int32>);
                    rt::temp!(t_12, String16);
                    rt::temp!(t_15, unique_ptr_ObjectMirror);
                    descriptionForCollection(
                        t_12.p(),
                        isolate,
                        value,
                        Int32::Value(Local::<Int32>::op_arrow({
                            t_14 = lengthValue.v8_As_const_432_fa655::<Int32>();
                            &raw const t_14
                        })) as usize,
                    );
                    let a_13 = t_12.live();
                    *t_15.p() = make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712(
                        value,
                        *RemoteObject_SubtypeEnum_Array.p(),
                        a_13,
                    );
                    unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_15.live())
                };
            }
        }
        if TryCatch::HasTerminated(tryCatch) || Isolate::IsExecutionTerminating(isolate) {
            return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
    }
    {
        rt::temp!(t_16, String16);
        rt::temp!(t_18, unique_ptr_ObjectMirror);
        descriptionForObject(t_16.p(), Isolate::GetCurrent(), value);
        let p_17 = t_16.live();
        *t_18.p() = make_unique_ObjectMirror_0(value, p_17);
        unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_18.live())
    }
}

impl ValueMirror {
    pub unsafe fn create(context: Local<Context>, value: Local<Value>) -> unique_ptr_ValueMirror {
        let isolate = Isolate::GetCurrent();
        if Value::IsNull(Local::<Value>::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<PrimitiveValueMirror>(
                &mut rt::scoped(make_unique_fe31(
                    isolate,
                    value.v8_As_const_432_fa655::<Primitive>(),
                    *RemoteObject_TypeEnum_Object.p(),
                ))
                .0,
            );
        }
        if Value::IsBoolean(Local::<Value>::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<PrimitiveValueMirror>(
                &mut rt::scoped(make_unique_fe31(
                    isolate,
                    value.v8_As_const_432_fa655::<Primitive>(),
                    *RemoteObject_TypeEnum_Boolean.p(),
                ))
                .0,
            );
        }
        if Value::IsNumber(Local::<Value>::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_NumberMirror_abc6(
                &mut rt::scoped(make_unique_T_712::<NumberMirror>(NumberMirror::new(
                    isolate,
                    value.v8_As_const_432_fa655::<Number>(),
                )))
                .0,
            );
        }
        if Value::IsString(Local::<Value>::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<PrimitiveValueMirror>(
                &mut rt::scoped(make_unique_fe31(
                    isolate,
                    value.v8_As_const_432_fa655::<Primitive>(),
                    *RemoteObject_TypeEnum_String_.p(),
                ))
                .0,
            );
        }
        if Value::IsBigInt(Local::<Value>::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_BigIntMirror_92cf(
                &mut rt::scoped(make_unique_T_712::<BigIntMirror>(BigIntMirror::new(
                    isolate,
                    value.v8_As_const_432_fa655::<BigInt>(),
                )))
                .0,
            );
        }
        if Value::IsSymbol(Local::<Value>::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_SymbolMirror_6228(
                &mut rt::scoped(make_unique_T_712::<SymbolMirror>(SymbolMirror::new(
                    isolate,
                    value.v8_As_const_432_fa655::<Symbol>(),
                )))
                .0,
            );
        }
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<PrimitiveValueMirror>(
                &mut rt::scoped(make_unique_fe31(
                    isolate,
                    value.v8_As_const_432_fa655::<Primitive>(),
                    *RemoteObject_TypeEnum_Undefined.p(),
                ))
                .0,
            );
        }
        if !Value::IsObject(Local::<Value>::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let object = value.v8_As_const_432_fa655::<Object>();
        let this_1 = clientFor(context);
        let mut clientSubtype: unique_ptr_StringBuffer = ((**(this_1 as *const *const V8InspectorClient_vtable))
            .valueSubtype)(
            this_1,
            rt::same_bytes(Local::<Value>::new_T_373::<Object>(object)),
        );
        let _clientSubtype = rt::guard(&raw mut clientSubtype);
        if clientSubtype.to_bool() {
            rt::local!(subtype, String16);
            let this_2 = clientSubtype.op_arrow() as *const StringBuffer;
            toString16(subtype, &((**(this_2 as *const *const StringBuffer_vtable)).string)(this_2));
            let _subtype = rt::guard(subtype);
            return clientMirror(context, object, subtype);
        }
        if Value::IsDeferredModuleNamespaceObject(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t_5, String16);
                rt::temp!(t_7, unique_ptr_ObjectMirror);
                descriptionForObject(t_5.p(), isolate, object);
                let a_6 = t_5.live();
                *t_7.p() = make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712(
                    object,
                    *RemoteObject_SubtypeEnum_Deferredmodule.p(),
                    a_6,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_7.live())
            };
        }
        if Value::IsRegExp(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let regexp = object.v8_As_const_432_fa655::<RegExp>();
            return {
                rt::temp!(t_10, String16);
                rt::temp!(t_12, unique_ptr_ObjectMirror);
                descriptionForRegExp(t_10.p(), isolate, regexp);
                let a_11 = t_10.live();
                *t_12.p() = make_unique_T_i8_ptr_ref_String16_ref_712::<RegExp>(
                    regexp,
                    *RemoteObject_SubtypeEnum_Regexp.p(),
                    a_11,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_12.live())
            };
        }
        if Value::IsProxy(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let proxy = object.v8_As_const_432_fa655::<Proxy>();
            return {
                rt::temp!(t_15, String16);
                rt::temp!(t_17, unique_ptr_ObjectMirror);
                descriptionForProxy(t_15.p(), isolate, proxy);
                let a_16 = t_15.live();
                *t_17.p() = make_unique_T_i8_ptr_ref_String16_ref_712::<Proxy>(
                    proxy,
                    *RemoteObject_SubtypeEnum_Proxy.p(),
                    a_16,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_17.live())
            };
        }
        if Value::IsFunction(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let function = object.v8_As_const_432_fa655::<Function>();
            return unique_ptr_ValueMirror::new_FunctionMirror_9ee3(
                &mut rt::scoped(make_unique_T_712::<FunctionMirror>(FunctionMirror::new(function))).0,
            );
        }
        if Value::IsDate(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let date = object.v8_As_const_432_fa655::<Date>();
            return {
                rt::temp!(t_20, String16);
                rt::temp!(t_22, unique_ptr_ObjectMirror);
                descriptionForDate(t_20.p(), context, date);
                let a_21 = t_20.live();
                *t_22.p() =
                    make_unique_T_i8_ptr_ref_String16_ref_712::<Date>(date, *RemoteObject_SubtypeEnum_Date.p(), a_21);
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_22.live())
            };
        }
        if Value::IsPromise(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let promise = object.v8_As_const_432_fa655::<Promise>();
            return {
                rt::temp!(t_25, String16);
                rt::temp!(t_27, unique_ptr_ObjectMirror);
                descriptionForObject(t_25.p(), isolate, Local::<Object>::new_T_373::<Promise>(promise));
                let a_26 = t_25.live();
                *t_27.p() = make_unique_T_i8_ptr_ref_String16_ref_712::<Promise>(
                    promise,
                    *RemoteObject_SubtypeEnum_Promise.p(),
                    a_26,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_27.live())
            };
        }
        if Value::IsNativeError(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            rt::local!(description, String16);
            descriptionForError(description, context, object);
            let _description = rt::guard(description);
            if Isolate::IsExecutionTerminating(isolate) {
                return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(
                &mut rt::scoped(make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712(
                    object,
                    *RemoteObject_SubtypeEnum_Error.p(),
                    description,
                ))
                .0,
            );
        }
        if Value::IsMap(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let map = object.v8_As_const_432_fa655::<Map>();
            return {
                rt::temp!(t_30, String16);
                rt::temp!(t_32, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_30.p(),
                    isolate,
                    Local::<Object>::new_T_373::<Map>(map),
                    Map::Size(Local::<Map>::op_arrow(&raw const map)),
                );
                let a_31 = t_30.live();
                *t_32.p() =
                    make_unique_T_i8_ptr_ref_String16_ref_712::<Map>(map, *RemoteObject_SubtypeEnum_Map.p(), a_31);
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_32.live())
            };
        }
        if Value::IsSet(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let set = object.v8_As_const_432_fa655::<Set>();
            return {
                rt::temp!(t_35, String16);
                rt::temp!(t_37, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_35.p(),
                    isolate,
                    Local::<Object>::new_T_373::<Set>(set),
                    Set::Size(Local::<Set>::op_arrow(&raw const set)),
                );
                let a_36 = t_35.live();
                *t_37.p() =
                    make_unique_T_i8_ptr_ref_String16_ref_712::<Set>(set, *RemoteObject_SubtypeEnum_Set.p(), a_36);
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_37.live())
            };
        }
        if Value::IsWeakMap(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t_40, String16);
                rt::temp!(t_42, unique_ptr_ObjectMirror);
                descriptionForObject(t_40.p(), isolate, object);
                let a_41 = t_40.live();
                *t_42.p() = make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712(
                    object,
                    *RemoteObject_SubtypeEnum_Weakmap.p(),
                    a_41,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_42.live())
            };
        }
        if Value::IsWeakSet(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t_45, String16);
                rt::temp!(t_47, unique_ptr_ObjectMirror);
                descriptionForObject(t_45.p(), isolate, object);
                let a_46 = t_45.live();
                *t_47.p() = make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712(
                    object,
                    *RemoteObject_SubtypeEnum_Weakset.p(),
                    a_46,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_47.live())
            };
        }
        if Value::IsMapIterator(Local::<Object>::op_arrow(&raw const object) as *const Value)
            || Value::IsSetIterator(Local::<Object>::op_arrow(&raw const object) as *const Value)
        {
            return {
                rt::temp!(t_50, String16);
                rt::temp!(t_52, unique_ptr_ObjectMirror);
                descriptionForObject(t_50.p(), isolate, object);
                let a_51 = t_50.live();
                *t_52.p() = make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712(
                    object,
                    *RemoteObject_SubtypeEnum_Iterator_.p(),
                    a_51,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_52.live())
            };
        }
        if Value::IsGeneratorObject(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            return {
                rt::temp!(t_55, String16);
                rt::temp!(t_57, unique_ptr_ObjectMirror);
                descriptionForObject(t_55.p(), isolate, object);
                let a_56 = t_55.live();
                *t_57.p() = make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712(
                    object,
                    *RemoteObject_SubtypeEnum_Generator.p(),
                    a_56,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_57.live())
            };
        }
        if Value::IsTypedArray(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let array = object.v8_As_const_432_fa655::<TypedArray>();
            return {
                rt::temp!(t_60, String16);
                rt::temp!(t_62, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_60.p(),
                    isolate,
                    Local::<Object>::new_T_373::<TypedArray>(array),
                    TypedArray::Length(Local::<TypedArray>::op_arrow(&raw const array)),
                );
                let a_61 = t_60.live();
                *t_62.p() = make_unique_T_i8_ptr_ref_String16_ref_712::<TypedArray>(
                    array,
                    *RemoteObject_SubtypeEnum_Typedarray.p(),
                    a_61,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_62.live())
            };
        }
        if Value::IsArrayBuffer(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let buffer = object.v8_As_const_432_fa655::<ArrayBuffer>();
            return {
                rt::temp!(t_65, String16);
                rt::temp!(t_67, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_65.p(),
                    isolate,
                    Local::<Object>::new_T_373::<ArrayBuffer>(buffer),
                    ArrayBufferBase::ByteLength(
                        Local::<ArrayBuffer>::op_arrow(&raw const buffer) as *const ArrayBufferBase
                    ),
                );
                let a_66 = t_65.live();
                *t_67.p() = make_unique_T_i8_ptr_ref_String16_ref_712::<ArrayBuffer>(
                    buffer,
                    *RemoteObject_SubtypeEnum_Arraybuffer.p(),
                    a_66,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_67.live())
            };
        }
        if Value::IsSharedArrayBuffer(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let buffer = object.v8_As_const_432_fa655::<SharedArrayBuffer>();
            return {
                rt::temp!(t_70, String16);
                rt::temp!(t_72, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_70.p(),
                    isolate,
                    Local::<Object>::new_T_373::<SharedArrayBuffer>(buffer),
                    ArrayBufferBase::ByteLength(
                        Local::<SharedArrayBuffer>::op_arrow(&raw const buffer) as *const ArrayBufferBase
                    ),
                );
                let a_71 = t_70.live();
                *t_72.p() = make_unique_T_i8_ptr_ref_String16_ref_712::<SharedArrayBuffer>(
                    buffer,
                    *RemoteObject_SubtypeEnum_Arraybuffer.p(),
                    a_71,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_72.live())
            };
        }
        if Value::IsDataView(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let view = object.v8_As_const_432_fa655::<DataView>();
            return {
                rt::temp!(t_75, String16);
                rt::temp!(t_77, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_75.p(),
                    isolate,
                    Local::<Object>::new_T_373::<DataView>(view),
                    ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const view) as *mut ArrayBufferView),
                );
                let a_76 = t_75.live();
                *t_77.p() = make_unique_T_i8_ptr_ref_String16_ref_712::<DataView>(
                    view,
                    *RemoteObject_SubtypeEnum_Dataview.p(),
                    a_76,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_77.live())
            };
        }
        if Value::IsWasmMemoryObject(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            let memory = object.v8_As_const_432_fa655::<WasmMemoryObject>();
            return {
                let mut t_82 = rt::room!(Local<ArrayBufferBase>);
                rt::temp!(t_80, String16);
                rt::temp!(t_83, unique_ptr_ObjectMirror);
                descriptionForCollection(
                    t_80.p(),
                    isolate,
                    Local::<Object>::new_T_373::<WasmMemoryObject>(memory),
                    ArrayBufferBase::ByteLength(Local::<ArrayBufferBase>::op_arrow({
                        t_82 = WasmMemoryObject::GetBuffer(Local::<WasmMemoryObject>::op_arrow(&raw const memory));
                        &raw const t_82
                    })) / kWasmPageSize,
                );
                let a_81 = t_80.live();
                *t_83.p() = make_unique_T_i8_ptr_ref_String16_ref_712::<WasmMemoryObject>(
                    memory,
                    *RemoteObject_SubtypeEnum_Webassemblymemory.p(),
                    a_81,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_83.live())
            };
        }
        if WasmValueObject::IsWasmValueObject(Local::<Value>::new_T_373::<Object>(object)) {
            let value_object = object.v8_As_const_432_fa655::<WasmValueObject>();
            return {
                rt::temp!(t_86, String16);
                rt::temp!(t_88, unique_ptr_ObjectMirror);
                descriptionForWasmValueObject(t_86.p(), context, value_object);
                let a_87 = t_86.live();
                *t_88.p() = make_unique_T_i8_ptr_ref_String16_ref_712::<WasmValueObject>(
                    value_object,
                    *RemoteObject_SubtypeEnum_Wasmvalue.p(),
                    a_87,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_88.live())
            };
        }
        if !Value::IsObject(Local::<Value>::op_arrow(&raw const value)) {
            return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let internalType = v8InternalValueTypeFrom(context, Local::<Value>::new_T_373::<Object>(object));
        if internalType == v8_internal_value_type::kScopeList {
            let array = value.v8_As_const_432_fa655::<Array>();
            return {
                rt::temp!(t_91, String16);
                rt::temp!(t_93, unique_ptr_ObjectMirror);
                let a_90 = c"internal#scopeList".as_ptr() as *const [i8; 19];
                descriptionForScopeList(t_91.p(), array);
                let a_92 = t_91.live();
                *t_93.p() = make_unique_Local_Array_ref::<19>(array, a_90, a_92);
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_93.live())
            };
        }
        if internalType == v8_internal_value_type::kPrivateMethodList {
            let array = object.v8_As_const_432_fa655::<Array>();
            return {
                rt::temp!(t_96, String16);
                rt::temp!(t_98, unique_ptr_ObjectMirror);
                let a_95 = c"internal#privateMethodList".as_ptr() as *const [i8; 27];
                descriptionForPrivateMethodList(t_96.p(), array);
                let a_97 = t_96.live();
                *t_98.p() = make_unique_Local_Array_ref::<27>(array, a_95, a_97);
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_98.live())
            };
        }
        if internalType == v8_internal_value_type::kEntry {
            rt::local!(description, String16);
            descriptionForEntry(description, context, object);
            let _description_2 = rt::guard(description);
            if Isolate::IsExecutionTerminating(isolate) {
                return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(
                &mut rt::scoped(make_unique_Local_Object_ref_i8_array_ref_String16_ref_712::<15>(
                    object,
                    c"internal#entry".as_ptr() as *const [i8; 15],
                    description,
                ))
                .0,
            );
        }
        if internalType == v8_internal_value_type::kScope {
            rt::local!(description, String16);
            descriptionForScope(description, context, object);
            let _description_3 = rt::guard(description);
            if Isolate::IsExecutionTerminating(isolate) {
                return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(
                &mut rt::scoped(make_unique_Local_Object_ref_i8_array_ref_String16_ref_712::<15>(
                    object,
                    c"internal#scope".as_ptr() as *const [i8; 15],
                    description,
                ))
                .0,
            );
        }
        if internalType == v8_internal_value_type::kPrivateMethod {
            rt::local!(description, String16);
            descriptionForPrivateMethod(description, context, object);
            let _description_4 = rt::guard(description);
            if Isolate::IsExecutionTerminating(isolate) {
                return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            return unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(
                &mut rt::scoped(make_unique_Local_Object_ref_i8_array_ref_String16_ref_712::<23>(
                    object,
                    c"internal#privateMethod".as_ptr() as *const [i8; 23],
                    description,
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
                *t_103.p() = make_unique_Local_Object_ref_i8_ptr_ref_String16_ref_712(
                    object,
                    *RemoteObject_SubtypeEnum_Array.p(),
                    a_102,
                );
                unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_103.live())
            };
        }
        if Isolate::IsExecutionTerminating(isolate) {
            return unique_ptr_ValueMirror::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        {
            rt::temp!(t_104, String16);
            rt::temp!(t_106, unique_ptr_ObjectMirror);
            descriptionForObject(t_104.p(), isolate, object);
            let p_105 = t_104.live();
            *t_106.p() = make_unique_ObjectMirror_0(object, p_105);
            unique_ptr_ValueMirror::__Cr_new_T_192_5224d::<ObjectMirror>(t_106.live())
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
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).setter);
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).getter);
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).value);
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
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).value);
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
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).exception);
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).symbol);
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).setter);
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).getter);
        unique_ptr_ValueMirror::__Cr_dtor_1ca31(&raw mut (*this).value);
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
    pub v8Value: unsafe fn(*const ValueMirror, *mut Isolate) -> Local<Value>,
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
        context: Local<Context>,
        name: *const String16,
        p3: *mut unique_ptr_PropertyPreview,
    ) {
    }

    #[inline]
    pub unsafe fn buildObjectPreview(
        this: *const Self,
        context: Local<Context>,
        generatePreviewForTable: bool,
        nameLimit: *mut i32,
        indexLimit: *mut i32,
        p5: *mut unique_ptr_ObjectPreview,
    ) {
    }

    #[inline]
    pub unsafe fn buildEntryPreview(
        this: *const Self,
        context: Local<Context>,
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
