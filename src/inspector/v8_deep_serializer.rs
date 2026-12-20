// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-deep-serializer.cc, src/inspector/v8-deep-serializer.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    DeepSerializedValue_TypeEnum_Array, DeepSerializedValue_TypeEnum_Arraybuffer, DeepSerializedValue_TypeEnum_Bigint,
    DeepSerializedValue_TypeEnum_Boolean, DeepSerializedValue_TypeEnum_Date, DeepSerializedValue_TypeEnum_Error,
    DeepSerializedValue_TypeEnum_Function, DeepSerializedValue_TypeEnum_Generator, DeepSerializedValue_TypeEnum_Map,
    DeepSerializedValue_TypeEnum_Null, DeepSerializedValue_TypeEnum_Number, DeepSerializedValue_TypeEnum_Object,
    DeepSerializedValue_TypeEnum_Promise, DeepSerializedValue_TypeEnum_Proxy, DeepSerializedValue_TypeEnum_Regexp,
    DeepSerializedValue_TypeEnum_Set, DeepSerializedValue_TypeEnum_String_, DeepSerializedValue_TypeEnum_Symbol,
    DeepSerializedValue_TypeEnum_Typedarray, DeepSerializedValue_TypeEnum_Undefined,
    DeepSerializedValue_TypeEnum_Weakmap, DeepSerializedValue_TypeEnum_Weakset,
};
use crate::include::v8_container::{Array, Map, Set};
use crate::include::v8_context::Context;
use crate::include::v8_date::Date;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{
    StringBuffer, StringBuffer_vtable, StringView, V8InspectorClient, V8InspectorClient_vtable,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{ONLY_ENUMERABLE, Object, SKIP_SYMBOLS, key_conversion_mode};
use crate::include::v8_primitive::{BigInt, Boolean, Name, Number, String_};
use crate::include::v8_regexp::RegExp;
use crate::include::v8_value::Value;
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_DeepSerializationResult, unique_ptr_DictionaryValue, unique_ptr_FundamentalValue, unique_ptr_ListValue,
    unique_ptr_StringValue, unique_ptr_Value,
};
use crate::lib::string::basic_string;
use crate::src::copies::lib::__math::traits::signbit_void_f64;
use crate::src::debug::debug_interface::{GetBigIntStringValue, GetInspector};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::string_util::{toProtocolString, toString16};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_serialization_duplicate_tracker::V8SerializationDuplicateTracker;
use crate::src::inspector::value_mirror::{
    kMaxArrayLength, kMaxProtocolDepth, toProtocolValue_Local_Context_Local_Value_i32_ProtocolValueBudg,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;

pub unsafe fn clientFor(context: Local<Context>) -> *mut V8InspectorClient {
    V8InspectorImpl::client(GetInspector(Isolate::GetCurrent()) as *mut V8InspectorImpl)
}

pub unsafe fn DescriptionForDate(context: Local<Context>, date: Local<Date>) -> unique_ptr_Value {
    let isolate = Isolate::GetCurrent();
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    let dateISOString = Date::ToISOString(Local::<Date>::op_arrow(&raw const date));
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, unique_ptr_StringValue);
        toProtocolString(t_1.p(), isolate, dateISOString);
        *t_2.p() = StringValue::create_String16_ref(t_1.live());
        unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>(t_2.live())
    }
}

pub unsafe fn DescriptionForRegExpFlags(ret: *mut String16, value: Local<RegExp>) {
    rt::local!(resultStringBuilder, String16Builder);
    String16Builder::ctor(resultStringBuilder);
    let _resultStringBuilder = rt::guard(resultStringBuilder);
    let flags = RegExp::GetFlags(Local::<RegExp>::op_arrow(&raw const value));
    if (flags & RegExp::kHasIndices) as i32 != 0 {
        String16Builder::append(resultStringBuilder, b'd' as i8);
    }
    if (flags & RegExp::kGlobal) as i32 != 0 {
        String16Builder::append(resultStringBuilder, b'g' as i8);
    }
    if (flags & RegExp::kIgnoreCase) as i32 != 0 {
        String16Builder::append(resultStringBuilder, b'i' as i8);
    }
    if (flags & RegExp::kLinear) as i32 != 0 {
        String16Builder::append(resultStringBuilder, b'l' as i8);
    }
    if (flags & RegExp::kMultiline) as i32 != 0 {
        String16Builder::append(resultStringBuilder, b'm' as i8);
    }
    if (flags & RegExp::kDotAll) as i32 != 0 {
        String16Builder::append(resultStringBuilder, b's' as i8);
    }
    if (flags & RegExp::kUnicode) as i32 != 0 {
        String16Builder::append(resultStringBuilder, b'u' as i8);
    }
    if (flags & RegExp::kUnicodeSets) as i32 != 0 {
        String16Builder::append(resultStringBuilder, b'v' as i8);
    }
    if (flags & RegExp::kSticky) as i32 != 0 {
        String16Builder::append(resultStringBuilder, b'y' as i8);
    }
    String16Builder::toString(ret, resultStringBuilder);
}

pub unsafe fn SerializeRegexp(
    ret: *mut DispatchResponse,
    value: Local<RegExp>,
    context: Local<Context>,
    duplicateTracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_1.p(), c"type".as_ptr());
        DictionaryValue::setString(result, t_1.live(), {
            String16::ctor_i8_ptr(t_2.p(), *DeepSerializedValue_TypeEnum_Regexp.p());
            t_2.live()
        });
    }
    let mut resultValue = DictionaryValue::create();
    let _resultValue = rt::guard(&raw mut resultValue);
    let source = RegExp::GetSource(Local::<RegExp>::op_arrow(&raw const value));
    if !V8SerializationDuplicateTracker::takeCharacters(duplicateTracker, source) {
        {
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_3.p(),
                c"Object is too large to be returned by value".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::ServerError(ret, t_3.live());
        }
        return;
    }
    {
        rt::temp!(t_4, String16);
        rt::temp!(t_5, String16);
        rt::temp!(t_6, unique_ptr_StringValue);
        DictionaryValue::setValue(
            resultValue.op_arrow(),
            {
                String16::ctor_i8_ptr(t_4.p(), c"pattern".as_ptr());
                t_4.live()
            },
            unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>({
                toProtocolString(t_5.p(), Isolate::GetCurrent(), source);
                *t_6.p() = StringValue::create_String16_ref(t_5.live());
                t_6.live()
            }),
        );
    }
    rt::local!(flags, String16);
    DescriptionForRegExpFlags(flags, value);
    let _flags = rt::guard(flags);
    if !String16::isEmpty(flags) {
        {
            rt::temp!(t_7, String16);
            rt::temp!(t_8, unique_ptr_StringValue);
            DictionaryValue::setValue(
                resultValue.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_7.p(), c"flags".as_ptr());
                    t_7.live()
                },
                unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>({
                    *t_8.p() = StringValue::create_String16_ref(flags);
                    t_8.live()
                }),
            );
        }
    }
    {
        rt::temp!(t_9, String16);
        String16::ctor_i8_ptr(t_9.p(), c"value".as_ptr());
        DictionaryValue::setValue(
            result,
            t_9.live(),
            unique_ptr_Value::__Cr_new_T_192_5224d::<DictionaryValue>(&raw mut resultValue),
        );
    }
    DispatchResponse::Success(ret);
}

pub unsafe fn SerializeDate(
    ret: *mut DispatchResponse,
    value: Local<Date>,
    context: Local<Context>,
    duplicateTracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_1.p(), c"type".as_ptr());
        DictionaryValue::setString(result, t_1.live(), {
            String16::ctor_i8_ptr(t_2.p(), *DeepSerializedValue_TypeEnum_Date.p());
            t_2.live()
        });
    }
    let mut dateDescription = DescriptionForDate(context, value.v8_As_const_432_aaad3());
    let _dateDescription = rt::guard(&raw mut dateDescription);
    {
        rt::temp!(t_3, String16);
        String16::ctor_i8_ptr(t_3.p(), c"value".as_ptr());
        DictionaryValue::setValue(result, t_3.live(), unique_ptr_Value::new(&raw mut dateDescription));
    }
    DispatchResponse::Success(ret);
}

pub unsafe fn SerializeArrayValue(
    ret: *mut DispatchResponse,
    value: Local<Array>,
    context: Local<Context>,
    maxDepth: i32,
    additionalParameters: Local<Object>,
    duplicateTracker: *mut V8SerializationDuplicateTracker,
    result: *mut unique_ptr_ListValue,
) {
    let mut serializedValue = ListValue::create();
    let _serializedValue = rt::guard(&raw mut serializedValue);
    let length = Array::Length(Local::<Array>::op_arrow(&raw const value));
    if length > kMaxArrayLength {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"Array length exceeds maximum limit for deep serialization".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::ServerError(ret, t_1.live());
        }
        return;
    }
    if !V8SerializationDuplicateTracker::takeValues(duplicateTracker, length) {
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_2.p(),
                c"Object is too large to be returned by value".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::ServerError(ret, t_2.live());
        }
        return;
    }
    ListValue::reserve(serializedValue.op_arrow(), length.min(1024) as usize);
    let isolate = Isolate::GetCurrent();
    for i in 0..length {
        let _loopHandles = rt::scoped(HandleScope::new(isolate));
        let mut elementValue = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const value) as *mut Object, context, i),
            &raw mut elementValue,
        ) {
            {
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_3.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_3.live());
            }
            return;
        }
        let mut elementProtocolValue = unique_ptr_DictionaryValue::new_157();
        let _elementProtocolValue = rt::guard(&raw mut elementProtocolValue);
        V8DeepSerializer::serializeV8Value_Local_Value(
            ret,
            elementValue,
            context,
            maxDepth.wrapping_sub(1),
            additionalParameters,
            duplicateTracker,
            &raw mut elementProtocolValue,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            core::mem::forget(_response);
            return;
        }
        ListValue::pushValue(
            serializedValue.op_arrow(),
            unique_ptr_Value::__Cr_new_T_192_5224d::<DictionaryValue>(&raw mut elementProtocolValue),
        );
    }
    unique_ptr_ListValue::op_assign_unique_ptr_ListValue_ref(result, &raw mut serializedValue);
    DispatchResponse::Success(ret);
}

pub unsafe fn SerializeArray(
    ret: *mut DispatchResponse,
    value: Local<Array>,
    context: Local<Context>,
    maxDepth: i32,
    additionalParameters: Local<Object>,
    duplicateTracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_1.p(), c"type".as_ptr());
        DictionaryValue::setString(result, t_1.live(), {
            String16::ctor_i8_ptr(t_2.p(), *DeepSerializedValue_TypeEnum_Array.p());
            t_2.live()
        });
    }
    if maxDepth > 0 {
        let mut serializedValue = unique_ptr_ListValue::new_157();
        let _serializedValue = rt::guard(&raw mut serializedValue);
        SerializeArrayValue(
            ret,
            value,
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            &raw mut serializedValue,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            core::mem::forget(_response);
            return;
        }
        {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), c"value".as_ptr());
            DictionaryValue::setValue(
                result,
                t_3.live(),
                unique_ptr_Value::__Cr_new_T_192_5224d::<ListValue>(&raw mut serializedValue),
            );
        }
    }
    DispatchResponse::Success(ret);
}

pub unsafe fn SerializeMap(
    ret: *mut DispatchResponse,
    value: Local<Map>,
    context: Local<Context>,
    maxDepth: i32,
    additionalParameters: Local<Object>,
    duplicateTracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_1.p(), c"type".as_ptr());
        DictionaryValue::setString(result, t_1.live(), {
            String16::ctor_i8_ptr(t_2.p(), *DeepSerializedValue_TypeEnum_Map.p());
            t_2.live()
        });
    }
    if maxDepth > 0 {
        let mut serializedValue = ListValue::create();
        let _serializedValue = rt::guard(&raw mut serializedValue);
        let propertiesAndValues = Map::AsArray(Local::<Map>::op_arrow(&raw const value));
        let length = Array::Length(Local::<Array>::op_arrow(&raw const propertiesAndValues));
        if !V8SerializationDuplicateTracker::takeValues(duplicateTracker, length) {
            {
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_3.p(),
                    c"Object is too large to be returned by value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_3.live());
            }
            return;
        }
        ListValue::reserve(serializedValue.op_arrow(), (length / 2).min(1024) as usize);
        let isolate = Isolate::GetCurrent();
        let mut i: u32 = 0;
        while i < length {
            {
                let _loopHandles = rt::scoped(HandleScope::new(isolate));
                let mut keyV8Value = Local::<Value>::new();
                let mut propertyV8Value = Local::<Value>::new();
                let mut keyProtocolValue = unique_ptr_Value::new_157();
                let _keyProtocolValue = rt::guard(&raw mut keyProtocolValue);
                let mut propertyProtocolValue = unique_ptr_DictionaryValue::new_157();
                let _propertyProtocolValue = rt::guard(&raw mut propertyProtocolValue);
                if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get(Local::<Array>::op_arrow(&raw const propertiesAndValues) as *mut Object, context, i),
                    &raw mut keyV8Value,
                ) || !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get(
                        Local::<Array>::op_arrow(&raw const propertiesAndValues) as *mut Object,
                        context,
                        i.wrapping_add(1),
                    ),
                    &raw mut propertyV8Value,
                ) {
                    {
                        rt::temp!(t_4, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_4.p(),
                            c"exception during deep serialization".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_4.live());
                    }
                    return;
                }
                if Value::IsString(Local::<Value>::op_arrow(&raw const keyV8Value)) {
                    let keyString = keyV8Value.v8_As_const_432_fa655::<String_>();
                    if !V8SerializationDuplicateTracker::takeCharacters(duplicateTracker, keyString) {
                        {
                            rt::temp!(t_5, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"Object is too large to be returned by value".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            DispatchResponse::ServerError(ret, t_5.live());
                        }
                        return;
                    }
                    {
                        rt::temp!(t_6, String16);
                        rt::temp!(t_7, unique_ptr_StringValue);
                        toProtocolString(t_6.p(), isolate, keyString);
                        *t_7.p() = StringValue::create_String16_ref(t_6.live());
                        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<StringValue>(
                            &raw mut keyProtocolValue,
                            t_7.live(),
                        );
                    }
                } else {
                    let mut keyDictionaryProtocolValue = unique_ptr_DictionaryValue::new_157();
                    let _keyDictionaryProtocolValue = rt::guard(&raw mut keyDictionaryProtocolValue);
                    V8DeepSerializer::serializeV8Value_Local_Value(
                        ret,
                        keyV8Value,
                        context,
                        maxDepth.wrapping_sub(1),
                        additionalParameters,
                        duplicateTracker,
                        &raw mut keyDictionaryProtocolValue,
                    );
                    let _response = rt::guard(ret);
                    if !DispatchResponse::IsSuccess(ret) {
                        core::mem::forget(_response);
                        return;
                    }
                    unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<DictionaryValue>(
                        &raw mut keyProtocolValue,
                        &raw mut keyDictionaryProtocolValue,
                    );
                }
                V8DeepSerializer::serializeV8Value_Local_Value(
                    ret,
                    propertyV8Value,
                    context,
                    maxDepth.wrapping_sub(1),
                    additionalParameters,
                    duplicateTracker,
                    &raw mut propertyProtocolValue,
                );
                let _response_2 = rt::guard(ret);
                if !DispatchResponse::IsSuccess(ret) {
                    core::mem::forget(_response_2);
                    return;
                }
                let mut keyValueList = ListValue::create();
                let _keyValueList = rt::guard(&raw mut keyValueList);
                ListValue::pushValue(keyValueList.op_arrow(), unique_ptr_Value::new(&raw mut keyProtocolValue));
                ListValue::pushValue(
                    keyValueList.op_arrow(),
                    unique_ptr_Value::__Cr_new_T_192_5224d::<DictionaryValue>(&raw mut propertyProtocolValue),
                );
                ListValue::pushValue(
                    serializedValue.op_arrow(),
                    unique_ptr_Value::__Cr_new_T_192_5224d::<ListValue>(&raw mut keyValueList),
                );
            }
            i = i.wrapping_add(2);
        }
        {
            rt::temp!(t_8, String16);
            String16::ctor_i8_ptr(t_8.p(), c"value".as_ptr());
            DictionaryValue::setValue(
                result,
                t_8.live(),
                unique_ptr_Value::__Cr_new_T_192_5224d::<ListValue>(&raw mut serializedValue),
            );
        }
    }
    DispatchResponse::Success(ret);
}

pub unsafe fn SerializeSet(
    ret: *mut DispatchResponse,
    value: Local<Set>,
    context: Local<Context>,
    maxDepth: i32,
    additionalParameters: Local<Object>,
    duplicateTracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_1.p(), c"type".as_ptr());
        DictionaryValue::setString(result, t_1.live(), {
            String16::ctor_i8_ptr(t_2.p(), *DeepSerializedValue_TypeEnum_Set.p());
            t_2.live()
        });
    }
    if maxDepth > 0 {
        let mut serializedValue = unique_ptr_ListValue::new_157();
        let _serializedValue = rt::guard(&raw mut serializedValue);
        SerializeArrayValue(
            ret,
            Set::AsArray(Local::<Set>::op_arrow(&raw const value)),
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            &raw mut serializedValue,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            core::mem::forget(_response);
            return;
        }
        {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), c"value".as_ptr());
            DictionaryValue::setValue(
                result,
                t_3.live(),
                unique_ptr_Value::__Cr_new_T_192_5224d::<ListValue>(&raw mut serializedValue),
            );
        }
    }
    DispatchResponse::Success(ret);
}

pub unsafe fn SerializeObjectValue(
    ret: *mut DispatchResponse,
    value: Local<Object>,
    context: Local<Context>,
    maxDepth: i32,
    additionalParameters: Local<Object>,
    duplicateTracker: *mut V8SerializationDuplicateTracker,
    result: *mut unique_ptr_ListValue,
) {
    let mut serializedValue = ListValue::create();
    let _serializedValue = rt::guard(&raw mut serializedValue);
    // Iterate through object's enumerable properties ignoring symbols.
    let mut propertyNames = Local::<Array>::new();
    if !MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
        &Object::GetOwnPropertyNames_PropertyFilter(
            Local::<Object>::op_arrow(&raw const value),
            context,
            ONLY_ENUMERABLE | SKIP_SYMBOLS,
            key_conversion_mode::kConvertToString,
        ),
        &raw mut propertyNames,
    ) {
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
    let length = Array::Length(Local::<Array>::op_arrow(&raw const propertyNames));
    if !V8SerializationDuplicateTracker::takeValues(duplicateTracker, length) {
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_2.p(),
                c"Object is too large to be returned by value".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::ServerError(ret, t_2.live());
        }
        return;
    }
    ListValue::reserve(serializedValue.op_arrow(), length.min(1024) as usize);
    let isolate = Isolate::GetCurrent();
    for i in 0..length {
        let _loopHandles = rt::scoped(HandleScope::new(isolate));
        let mut keyV8Value = Local::<Value>::new();
        let mut propertyV8Value = Local::<Value>::new();
        let mut keyProtocolValue = unique_ptr_Value::new_157();
        let _keyProtocolValue = rt::guard(&raw mut keyProtocolValue);
        let mut propertyProtocolValue = unique_ptr_DictionaryValue::new_157();
        let _propertyProtocolValue = rt::guard(&raw mut propertyProtocolValue);
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const propertyNames) as *mut Object, context, i),
            &raw mut keyV8Value,
        ) {
            {
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_3.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_3.live());
            }
            return;
        }
        if !Value::IsString(Local::<Value>::op_arrow(&raw const keyV8Value)) {
            continue;
        }
        let hasRealNamedProperty = Object::HasRealNamedProperty(
            Local::<Object>::op_arrow(&raw const value),
            context,
            Local::<Name>::new_T_373::<String_>(keyV8Value.v8_As_const_432_fa655::<String_>()),
        );
        if hasRealNamedProperty.v8_IsNothing_const_179c1() {
            {
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_4.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_4.live());
            }
            return;
        }
        // Don't access properties with interceptors.
        if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const hasRealNamedProperty) {
            continue;
        }
        let keyString = keyV8Value.v8_As_const_432_fa655::<String_>();
        if !V8SerializationDuplicateTracker::takeCharacters(duplicateTracker, keyString) {
            {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_5.p(),
                    c"Object is too large to be returned by value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_5.live());
            }
            return;
        }
        {
            rt::temp!(t_6, String16);
            rt::temp!(t_7, unique_ptr_StringValue);
            toProtocolString(t_6.p(), isolate, keyString);
            *t_7.p() = StringValue::create_String16_ref(t_6.live());
            unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<StringValue>(&raw mut keyProtocolValue, t_7.live());
        }
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(Local::<Object>::op_arrow(&raw const value), context, keyV8Value),
            &raw mut propertyV8Value,
        ) {
            {
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_8.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_8.live());
            }
            return;
        }
        V8DeepSerializer::serializeV8Value_Local_Value(
            ret,
            propertyV8Value,
            context,
            maxDepth.wrapping_sub(1),
            additionalParameters,
            duplicateTracker,
            &raw mut propertyProtocolValue,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            core::mem::forget(_response);
            return;
        }
        let mut keyValueList = ListValue::create();
        let _keyValueList = rt::guard(&raw mut keyValueList);
        ListValue::pushValue(keyValueList.op_arrow(), unique_ptr_Value::new(&raw mut keyProtocolValue));
        ListValue::pushValue(
            keyValueList.op_arrow(),
            unique_ptr_Value::__Cr_new_T_192_5224d::<DictionaryValue>(&raw mut propertyProtocolValue),
        );
        ListValue::pushValue(
            serializedValue.op_arrow(),
            unique_ptr_Value::__Cr_new_T_192_5224d::<ListValue>(&raw mut keyValueList),
        );
    }
    unique_ptr_ListValue::op_assign_unique_ptr_ListValue_ref(result, &raw mut serializedValue);
    DispatchResponse::Success(ret);
}

pub unsafe fn SerializeObject(
    ret: *mut DispatchResponse,
    value: Local<Object>,
    context: Local<Context>,
    maxDepth: i32,
    additionalParameters: Local<Object>,
    duplicateTracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_1.p(), c"type".as_ptr());
        DictionaryValue::setString(result, t_1.live(), {
            String16::ctor_i8_ptr(t_2.p(), *DeepSerializedValue_TypeEnum_Object.p());
            t_2.live()
        });
    }
    if maxDepth > 0 {
        let mut serializedValue = unique_ptr_ListValue::new_157();
        let _serializedValue = rt::guard(&raw mut serializedValue);
        SerializeObjectValue(
            ret,
            value.v8_As_const_432_aaad3(),
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            &raw mut serializedValue,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            core::mem::forget(_response);
            return;
        }
        {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), c"value".as_ptr());
            DictionaryValue::setValue(
                result,
                t_3.live(),
                unique_ptr_Value::__Cr_new_T_192_5224d::<ListValue>(&raw mut serializedValue),
            );
        }
    }
    DispatchResponse::Success(ret);
}

impl V8DeepSerializer {
    pub unsafe fn serializeV8Value(
        ret: *mut DispatchResponse,
        value: Local<Object>,
        context: Local<Context>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut DictionaryValue,
    ) {
        if Value::IsArray(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            SerializeArray(
                ret,
                value.v8_As_const_432_fa655::<Array>(),
                context,
                maxDepth,
                additionalParameters,
                duplicateTracker,
                result,
            );
            return;
        }
        if Value::IsRegExp(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            SerializeRegexp(ret, value.v8_As_const_432_fa655::<RegExp>(), context, duplicateTracker, result);
            return;
        }
        if Value::IsDate(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            SerializeDate(ret, value.v8_As_const_432_fa655::<Date>(), context, duplicateTracker, result);
            return;
        }
        if Value::IsMap(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            SerializeMap(
                ret,
                value.v8_As_const_432_fa655::<Map>(),
                context,
                maxDepth,
                additionalParameters,
                duplicateTracker,
                result,
            );
            return;
        }
        if Value::IsSet(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            SerializeSet(
                ret,
                value.v8_As_const_432_fa655::<Set>(),
                context,
                maxDepth,
                additionalParameters,
                duplicateTracker,
                result,
            );
            return;
        }
        if Value::IsWeakMap(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t_1, String16);
                rt::temp!(t_2, String16);
                String16::ctor_i8_ptr(t_1.p(), c"type".as_ptr());
                DictionaryValue::setString(result, t_1.live(), {
                    String16::ctor_i8_ptr(t_2.p(), *DeepSerializedValue_TypeEnum_Weakmap.p());
                    t_2.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsWeakSet(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t_3, String16);
                rt::temp!(t_4, String16);
                String16::ctor_i8_ptr(t_3.p(), c"type".as_ptr());
                DictionaryValue::setString(result, t_3.live(), {
                    String16::ctor_i8_ptr(t_4.p(), *DeepSerializedValue_TypeEnum_Weakset.p());
                    t_4.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsNativeError(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t_5, String16);
                rt::temp!(t_6, String16);
                String16::ctor_i8_ptr(t_5.p(), c"type".as_ptr());
                DictionaryValue::setString(result, t_5.live(), {
                    String16::ctor_i8_ptr(t_6.p(), *DeepSerializedValue_TypeEnum_Error.p());
                    t_6.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsProxy(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t_7, String16);
                rt::temp!(t_8, String16);
                String16::ctor_i8_ptr(t_7.p(), c"type".as_ptr());
                DictionaryValue::setString(result, t_7.live(), {
                    String16::ctor_i8_ptr(t_8.p(), *DeepSerializedValue_TypeEnum_Proxy.p());
                    t_8.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsPromise(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t_9, String16);
                rt::temp!(t_10, String16);
                String16::ctor_i8_ptr(t_9.p(), c"type".as_ptr());
                DictionaryValue::setString(result, t_9.live(), {
                    String16::ctor_i8_ptr(t_10.p(), *DeepSerializedValue_TypeEnum_Promise.p());
                    t_10.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsTypedArray(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t_11, String16);
                rt::temp!(t_12, String16);
                String16::ctor_i8_ptr(t_11.p(), c"type".as_ptr());
                DictionaryValue::setString(result, t_11.live(), {
                    String16::ctor_i8_ptr(t_12.p(), *DeepSerializedValue_TypeEnum_Typedarray.p());
                    t_12.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsArrayBuffer(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t_13, String16);
                rt::temp!(t_14, String16);
                String16::ctor_i8_ptr(t_13.p(), c"type".as_ptr());
                DictionaryValue::setString(result, t_13.live(), {
                    String16::ctor_i8_ptr(t_14.p(), *DeepSerializedValue_TypeEnum_Arraybuffer.p());
                    t_14.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsFunction(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t_15, String16);
                rt::temp!(t_16, String16);
                String16::ctor_i8_ptr(t_15.p(), c"type".as_ptr());
                DictionaryValue::setString(result, t_15.live(), {
                    String16::ctor_i8_ptr(t_16.p(), *DeepSerializedValue_TypeEnum_Function.p());
                    t_16.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsGeneratorObject(Local::<Object>::op_arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t_17, String16);
                rt::temp!(t_18, String16);
                String16::ctor_i8_ptr(t_17.p(), c"type".as_ptr());
                DictionaryValue::setString(result, t_17.live(), {
                    String16::ctor_i8_ptr(t_18.p(), *DeepSerializedValue_TypeEnum_Generator.p());
                    t_18.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        // Serialize as an Object.
        SerializeObject(
            ret,
            value.v8_As_const_432_aaad3(),
            context,
            maxDepth,
            additionalParameters,
            duplicateTracker,
            result,
        );
    }

    pub unsafe fn serializeV8Value_Local_Value(
        ret: *mut DispatchResponse,
        value: Local<Value>,
        context: Local<Context>,
        mut maxDepth: i32,
        additionalParameters: Local<Object>,
        duplicateTracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr_DictionaryValue,
    ) {
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const value)) {
            unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
            {
                rt::temp!(t_1, String16);
                rt::temp!(t_2, String16);
                DictionaryValue::setString(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_1.p(), c"type".as_ptr());
                        t_1.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_2.p(), *DeepSerializedValue_TypeEnum_Undefined.p());
                        t_2.live()
                    },
                );
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsNull(Local::<Value>::op_arrow(&raw const value)) {
            unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
            {
                rt::temp!(t_3, String16);
                rt::temp!(t_4, String16);
                DictionaryValue::setString(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_3.p(), c"type".as_ptr());
                        t_3.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_4.p(), *DeepSerializedValue_TypeEnum_Null.p());
                        t_4.live()
                    },
                );
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsBoolean(Local::<Value>::op_arrow(&raw const value)) {
            unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
            {
                rt::temp!(t_5, String16);
                rt::temp!(t_6, String16);
                DictionaryValue::setString(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_5.p(), c"type".as_ptr());
                        t_5.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_6.p(), *DeepSerializedValue_TypeEnum_Boolean.p());
                        t_6.live()
                    },
                );
            }
            {
                rt::temp!(t_7, String16);
                DictionaryValue::setBoolean(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_7.p(), c"value".as_ptr());
                        t_7.live()
                    },
                    Boolean::Value(Local::<Boolean>::op_arrow(&value.v8_As_const_432_fa655::<Boolean>())),
                );
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsNumber(Local::<Value>::op_arrow(&raw const value)) {
            unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
            {
                rt::temp!(t_8, String16);
                rt::temp!(t_9, String16);
                DictionaryValue::setString(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_8.p(), c"type".as_ptr());
                        t_8.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_9.p(), *DeepSerializedValue_TypeEnum_Number.p());
                        t_9.live()
                    },
                );
            }
            let number = value.v8_As_const_432_fa655::<Number>();
            let rawValue = Number::Value(Local::<Number>::op_arrow(&raw const number));
            if isnan_f64(rawValue) {
                {
                    rt::temp!(t_10, String16);
                    rt::temp!(t_11, unique_ptr_StringValue);
                    DictionaryValue::setValue(
                        (*result).op_arrow(),
                        {
                            String16::ctor_i8_ptr(t_10.p(), c"value".as_ptr());
                            t_10.live()
                        },
                        unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>({
                            *t_11.p() = StringValue::create(c"NaN".as_ptr());
                            t_11.live()
                        }),
                    );
                }
            } else if rawValue == 0.0 && signbit_void_f64(rawValue) {
                {
                    rt::temp!(t_12, String16);
                    rt::temp!(t_13, unique_ptr_StringValue);
                    DictionaryValue::setValue(
                        (*result).op_arrow(),
                        {
                            String16::ctor_i8_ptr(t_12.p(), c"value".as_ptr());
                            t_12.live()
                        },
                        unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>({
                            *t_13.p() = StringValue::create(c"-0".as_ptr());
                            t_13.live()
                        }),
                    );
                }
            } else if isinf_f64(rawValue) {
                {
                    rt::temp!(t_14, String16);
                    rt::temp!(t_15, unique_ptr_StringValue);
                    DictionaryValue::setValue(
                        (*result).op_arrow(),
                        {
                            String16::ctor_i8_ptr(t_14.p(), c"value".as_ptr());
                            t_14.live()
                        },
                        unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>({
                            *t_15.p() = StringValue::create(if signbit_void_f64(rawValue) {
                                c"-Infinity".as_ptr()
                            } else {
                                c"Infinity".as_ptr()
                            });
                            t_15.live()
                        }),
                    );
                }
            } else {
                {
                    rt::temp!(t_16, String16);
                    rt::temp!(t_17, unique_ptr_FundamentalValue);
                    DictionaryValue::setValue(
                        (*result).op_arrow(),
                        {
                            String16::ctor_i8_ptr(t_16.p(), c"value".as_ptr());
                            t_16.live()
                        },
                        unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>({
                            *t_17.p() = FundamentalValue::create(rawValue);
                            t_17.live()
                        }),
                    );
                }
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsBigInt(Local::<Value>::op_arrow(&raw const value)) {
            let bigInt = value.v8_As_const_432_fa655::<BigInt>();
            let stringValue = GetBigIntStringValue(Isolate::GetCurrent(), bigInt);
            if !V8SerializationDuplicateTracker::takeCharacters(duplicateTracker, stringValue) {
                {
                    rt::temp!(t_18, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_18.p(),
                        c"Object is too large to be returned by value".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_18.live());
                }
                return;
            }
            unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
            {
                rt::temp!(t_19, String16);
                rt::temp!(t_20, String16);
                DictionaryValue::setString(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_19.p(), c"type".as_ptr());
                        t_19.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_20.p(), *DeepSerializedValue_TypeEnum_Bigint.p());
                        t_20.live()
                    },
                );
            }
            {
                rt::temp!(t_21, String16);
                rt::temp!(t_22, String16);
                rt::temp!(t_23, unique_ptr_StringValue);
                DictionaryValue::setValue(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_21.p(), c"value".as_ptr());
                        t_21.live()
                    },
                    unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>({
                        toProtocolString(t_22.p(), Isolate::GetCurrent(), stringValue);
                        *t_23.p() = StringValue::create_String16_ref(t_22.live());
                        t_23.live()
                    }),
                );
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsString(Local::<Value>::op_arrow(&raw const value)) {
            let stringValue = value.v8_As_const_432_fa655::<String_>();
            if !V8SerializationDuplicateTracker::takeCharacters(duplicateTracker, stringValue) {
                {
                    rt::temp!(t_24, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_24.p(),
                        c"Object is too large to be returned by value".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_24.live());
                }
                return;
            }
            unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
            {
                rt::temp!(t_25, String16);
                rt::temp!(t_26, String16);
                DictionaryValue::setString(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_25.p(), c"type".as_ptr());
                        t_25.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_26.p(), *DeepSerializedValue_TypeEnum_String_.p());
                        t_26.live()
                    },
                );
            }
            {
                rt::temp!(t_27, String16);
                rt::temp!(t_28, String16);
                DictionaryValue::setString(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_27.p(), c"value".as_ptr());
                        t_27.live()
                    },
                    {
                        toProtocolString(t_28.p(), Isolate::GetCurrent(), stringValue);
                        t_28.live()
                    },
                );
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsSymbol(Local::<Value>::op_arrow(&raw const value)) {
            let mut isKnown = false;
            unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
                result,
                &mut rt::scoped(V8SerializationDuplicateTracker::LinkExistingOrCreate(
                    duplicateTracker,
                    value,
                    &raw mut isKnown,
                ))
                .0,
            );
            if !(*result).to_bool() {
                {
                    rt::temp!(t_29, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_29.p(),
                        c"exception during deep serialization".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_29.live());
                }
                return;
            }
            if isKnown {
                DispatchResponse::Success(ret);
                return;
            }
            {
                rt::temp!(t_30, String16);
                rt::temp!(t_31, String16);
                DictionaryValue::setString(
                    (*result).op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_30.p(), c"type".as_ptr());
                        t_30.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_31.p(), *DeepSerializedValue_TypeEnum_Symbol.p());
                        t_31.live()
                    },
                );
            }
            DispatchResponse::Success(ret);
            return;
        }
        if Value::IsObject(Local::<Value>::op_arrow(&raw const value)) {
            let object = value.v8_As_const_432_fa655::<Object>();
            maxDepth = kMaxProtocolDepth.min(maxDepth);
            let mut isKnown = false;
            unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
                result,
                &mut rt::scoped(V8SerializationDuplicateTracker::LinkExistingOrCreate(
                    duplicateTracker,
                    Local::<Value>::new_T_373::<Object>(object),
                    &raw mut isKnown,
                ))
                .0,
            );
            if !(*result).to_bool() {
                {
                    rt::temp!(t_32, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_32.p(),
                        c"exception during deep serialization".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_32.live());
                }
                return;
            }
            if isKnown {
                DispatchResponse::Success(ret);
                return;
            }
            // Check if embedder implemented custom serialization.
            let this_33 = clientFor(context);
            let mut embedderDeepSerializedResult: unique_ptr_DeepSerializationResult =
                ((**(this_33 as *const *const V8InspectorClient_vtable)).deepSerialize)(
                    this_33,
                    rt::same_bytes(Local::<Value>::new_T_373::<Object>(object)),
                    maxDepth,
                    rt::same_bytes(additionalParameters),
                );
            let _embedderDeepSerializedResult = rt::guard(&raw mut embedderDeepSerializedResult);
            if embedderDeepSerializedResult.to_bool() {
                if !(*embedderDeepSerializedResult.op_arrow()).isSuccess {
                    {
                        let mut t_37 = rt::room!(StringView);
                        rt::temp!(t_35, String16);
                        rt::temp!(t_34, basic_string<i8>);
                        String16::utf8(t_34.p(), {
                            toString16(t_35.p(), {
                                let this_36 = (*embedderDeepSerializedResult.op_arrow()).errorMessage.op_arrow()
                                    as *const StringBuffer;
                                t_37 = ((**(this_36 as *const *const StringBuffer_vtable)).string)(this_36);
                                &raw const t_37
                            });
                            t_35.live()
                        });
                        DispatchResponse::ServerError(ret, t_34.live());
                    }
                    return;
                }
                {
                    rt::temp!(t_38, String16);
                    let mut t_41 = rt::room!(StringView);
                    rt::temp!(t_39, String16);
                    DictionaryValue::setString(
                        (*result).op_arrow(),
                        {
                            String16::ctor_i8_ptr(t_38.p(), c"type".as_ptr());
                            t_38.live()
                        },
                        {
                            toString16(t_39.p(), {
                                let this_40 = (*(*embedderDeepSerializedResult.op_arrow()).serializedValue.op_arrow())
                                    .type_
                                    .op_arrow() as *const StringBuffer;
                                t_41 = ((**(this_40 as *const *const StringBuffer_vtable)).string)(this_40);
                                &raw const t_41
                            });
                            t_39.live()
                        },
                    );
                }
                let mut v8Value = Local::<Value>::new();
                if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &raw const (*(*embedderDeepSerializedResult.op_arrow()).serializedValue.op_arrow()).value,
                    &raw mut v8Value,
                ) && !Value::IsUndefined(Local::<Value>::op_arrow(&raw const v8Value))
                {
                    let mut protocolValue = unique_ptr_Value::new_157();
                    let _protocolValue = rt::guard(&raw mut protocolValue);
                    toProtocolValue_Local_Context_Local_Value_i32_ProtocolValueBudg(
                        ret,
                        context,
                        v8Value,
                        kMaxProtocolDepth,
                        V8SerializationDuplicateTracker::budget(duplicateTracker),
                        &raw mut protocolValue,
                    );
                    let _response = rt::guard(ret);
                    if !DispatchResponse::IsSuccess(ret) {
                        core::mem::forget(_response);
                        return;
                    }
                    {
                        rt::temp!(t_42, String16);
                        DictionaryValue::setValue(
                            (*result).op_arrow(),
                            {
                                String16::ctor_i8_ptr(t_42.p(), c"value".as_ptr());
                                t_42.live()
                            },
                            unique_ptr_Value::new(&raw mut protocolValue),
                        );
                    }
                }
                DispatchResponse::Success(ret);
                return;
            }
            // No embedder-implemented serialization. Serialize as V8 Object.
            Self::serializeV8Value(
                ret,
                object,
                context,
                maxDepth,
                additionalParameters,
                duplicateTracker,
                (*result).op_deref(),
            );
            return;
        }
        // Fallback in case of unexpected type.
        let mut isKnown = false;
        unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
            result,
            &mut rt::scoped(V8SerializationDuplicateTracker::LinkExistingOrCreate(
                duplicateTracker,
                value,
                &raw mut isKnown,
            ))
            .0,
        );
        if !(*result).to_bool() {
            {
                rt::temp!(t_43, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_43.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_43.live());
            }
            return;
        }
        if isKnown {
            DispatchResponse::Success(ret);
            return;
        }
        {
            rt::temp!(t_44, String16);
            rt::temp!(t_45, String16);
            DictionaryValue::setString(
                (*result).op_arrow(),
                {
                    String16::ctor_i8_ptr(t_44.p(), c"type".as_ptr());
                    t_44.live()
                },
                {
                    String16::ctor_i8_ptr(t_45.p(), *DeepSerializedValue_TypeEnum_Object.p());
                    t_45.live()
                },
            );
        }
        DispatchResponse::Success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DeepSerializer {
    pub _empty: u8,
}
