// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/custom-preview.cc, src/inspector/custom-preview.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{CustomPreview, CustomPreview_CustomPreviewBuilder};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_inspector::{StringView, V8InspectorClient_vtable};
use crate::include::v8_isolate::{Isolate, Isolate_SuppressMicrotaskExecutionScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope};
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, Number, Primitive, String_, Undefined};
use crate::include::v8_template::constructor_behavior;
use crate::include::v8_value::Value;
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_RemoteObject_46b3c, unique_ptr_CustomPreview, unique_ptr_ListValue, unique_ptr_StringValue,
    unique_ptr_V8ConsoleMessage, unique_ptr_V8StackTraceImpl, unique_ptr_Value,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ScriptOrigin_1};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::span::span_const_Local_Value;
use crate::src::common::globals::kMaxInt;
use crate::src::debug::debug_interface::GetInspector;
use crate::src::inspector::injected_script::InjectedScript;
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{toProtocolString, toString16, toV8String, toV8String_StringView_ref};
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage, console_api_type};
use crate::src::inspector::v8_debugger::{WrapOptions, WrapSerializationOptions, wrap_mode};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::value_mirror::kMaxArrayLength;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::json::ConvertCBORToJSON_vector_u8_ptr;
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::SpanFrom_T;

pub unsafe fn reportError(context: Local<Context>, tryCatch: *const TryCatch) {
    let isolate = Isolate::GetCurrent();
    // Reporting the error calls into V8, which would clear a pending termination
    // exception, so don't report anything when execution is terminating.
    if Isolate::IsExecutionTerminating(isolate) {
        return;
    }
    let inspector = GetInspector(isolate) as *mut V8InspectorImpl;
    let contextId = InspectedContext::contextId_Local_Context(context);
    let groupId = V8InspectorImpl::contextGroupId(inspector, contextId);
    if groupId == 0 {
        return;
    }
    let mut message: Local<String_> = {
        rt::temp!(t_1, String16);
        String16::ctor_i8_ptr(t_1.p(), c"<no message available>".as_ptr());
        toV8String(isolate, t_1.live())
    };
    if !TryCatch::Message(tryCatch).base.base.IsEmpty() {
        message = Message::Get(Local::<Message>::op_arrow(&TryCatch::Message(tryCatch)));
    }
    let prefix: Local<String_> = {
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_2.p(), c"Custom Formatter Failed: ".as_ptr());
        toV8String(isolate, t_2.live())
    };
    message = String_::Concat(isolate, prefix, message);
    if message.base.base.IsEmpty() {
        // String::Concat() returns an empty handle if the resulting string would
        // exceed v8::String::kMaxLength, so leave out the actual message then.
        {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), c"<message too long>".as_ptr());
            message = String_::Concat(isolate, prefix, toV8String(isolate, t_3.live()));
        }
    }
    let mut arguments = LocalVector::<Value>::new(isolate);
    let _arguments = rt::guard(&raw mut arguments);
    LocalVector::<Value>::push_back(&raw mut arguments, Local::<Value>::new_T_373::<String_>(message));
    let mut consoleMessage: unique_ptr_V8ConsoleMessage = {
        rt::temp!(t_5, String16);
        let this_4 = V8InspectorImpl::client(inspector);
        V8ConsoleMessage::createForConsoleAPI(
            context,
            contextId,
            groupId,
            inspector,
            ((**(this_4 as *const *const V8InspectorClient_vtable)).currentTimeMS)(this_4),
            console_api_type::kError,
            span_const_Local_Value::__Cr_new_T_465_33ddd(&raw mut arguments),
            {
                String16::ctor(t_5.p());
                t_5.live()
            },
            unique_ptr_V8StackTraceImpl::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _consoleMessage = rt::guard(&raw mut consoleMessage);
    if V8InspectorImpl::contextGroupId(inspector, contextId) == 0 {
        return;
    }
    V8ConsoleMessageStorage::addMessage(
        V8InspectorImpl::ensureConsoleMessageStorage(inspector, groupId),
        unique_ptr_V8ConsoleMessage::new(&raw mut consoleMessage),
    );
}

pub unsafe fn reportError_String16_ref(context: Local<Context>, tryCatch: *const TryCatch, message: *const String16) {
    let isolate = Isolate::GetCurrent();
    if Isolate::IsExecutionTerminating(isolate) {
        return;
    }
    Isolate::ThrowException(isolate, Local::<Value>::new_T_373::<String_>(toV8String(isolate, message)));
    reportError(context, tryCatch);
}

pub unsafe fn jsonMLValueToProtocolValue(
    sessionId: i32,
    groupName: *const String16,
    context: Local<Context>,
    value: Local<Value>,
    maxDepth: i32,
    budget: *mut CustomPreviewBudget,
    result: *mut unique_ptr_Value,
) -> bool {
    let isolate = Isolate::GetCurrent();
    let _handleScope = rt::scoped(HandleScope::new(isolate));
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    if Value::IsProxy(Local::<Value>::op_arrow(&raw const value)) {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"Proxy values are not allowed in JSONML".as_ptr());
            reportError_String16_ref(context, tryCatch, t_1.live());
        }
        return false;
    }
    if Value::IsNull(Local::<Value>::op_arrow(&raw const value))
        || Value::IsUndefined(Local::<Value>::op_arrow(&raw const value))
        || Value::IsFunction(Local::<Value>::op_arrow(&raw const value))
        || Value::IsSymbol(Local::<Value>::op_arrow(&raw const value))
    {
        unique_ptr_Value::op_assign_unique_ptr_Value_ref(
            result,
            &mut rt::scoped(crate::gen_::src::inspector::protocol::Protocol::Value::null()).0,
        );
        return true;
    }
    if Value::IsBoolean(Local::<Value>::op_arrow(&raw const value)) {
        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<FundamentalValue>(
            result,
            &mut rt::scoped(FundamentalValue::create_bool(Boolean::Value(Local::<Boolean>::op_arrow(
                &value.v8_As_const_432_fa655::<Boolean>(),
            ))))
            .0,
        );
        return true;
    }
    if Value::IsNumber(Local::<Value>::op_arrow(&raw const value)) {
        let doubleValue = Number::Value(Local::<Number>::op_arrow(&value.v8_As_const_432_fa655::<Number>()));
        if doubleValue == 0.0 {
            unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<FundamentalValue>(
                result,
                &mut rt::scoped(FundamentalValue::create_i32(0)).0,
            );
            return true;
        }
        if !isfinite_f64(doubleValue) {
            unique_ptr_Value::op_assign_unique_ptr_Value_ref(
                result,
                &mut rt::scoped(crate::gen_::src::inspector::protocol::Protocol::Value::null()).0,
            );
            return true;
        }
        if doubleValue >= i32::MIN as f64 && doubleValue <= i32::MAX as f64 {
            let intValue: i32 = rt::f64_to_i32(doubleValue);
            if intValue as f64 == doubleValue {
                unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<FundamentalValue>(
                    result,
                    &mut rt::scoped(FundamentalValue::create_i32(intValue)).0,
                );
                return true;
            }
        }
        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<FundamentalValue>(
            result,
            &mut rt::scoped(FundamentalValue::create(doubleValue)).0,
        );
        return true;
    }
    if Value::IsString(Local::<Value>::op_arrow(&raw const value)) {
        let string = value.v8_As_const_432_fa655::<String_>();
        if !CustomPreviewBudget::takeCharacters(
            budget,
            String_::Length(Local::<String_>::op_arrow(&raw const string)) as usize,
        ) {
            {
                rt::temp!(t_2, String16);
                String16::ctor_i8_ptr(t_2.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, tryCatch, t_2.live());
            }
            return false;
        }
        {
            rt::temp!(t_3, String16);
            rt::temp!(t_4, unique_ptr_StringValue);
            toProtocolString(t_3.p(), isolate, string);
            *t_4.p() = StringValue::create_String16_ref(t_3.live());
            unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<StringValue>(result, t_4.live());
        }
        return true;
    }
    if Value::IsArray(Local::<Value>::op_arrow(&raw const value)) {
        let mut listResult = unique_ptr_ListValue::new_157();
        let _listResult = rt::guard(&raw mut listResult);
        if !substituteObjectTags(
            sessionId,
            groupName,
            context,
            value.v8_As_const_432_fa655::<Array>(),
            maxDepth,
            budget,
            &raw mut listResult,
        ) {
            return false;
        }
        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<ListValue>(result, &raw mut listResult);
        return true;
    }
    if Value::IsObject(Local::<Value>::op_arrow(&raw const value)) {
        if maxDepth <= 0 {
            {
                rt::temp!(t_5, String16);
                String16::ctor_i8_ptr(t_5.p(), c"Too deep hierarchy of inlined custom previews".as_ptr());
                reportError_String16_ref(context, tryCatch, t_5.live());
            }
            return false;
        }
        let object = value.v8_As_const_432_fa655::<Object>();
        let mut dict = DictionaryValue::create();
        let _dict = rt::guard(&raw mut dict);
        let mut propertyNames = Local::<Array>::new();
        if !MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetOwnPropertyNames(Local::<Object>::op_arrow(&raw const object), context),
            &raw mut propertyNames,
        ) {
            reportError(context, tryCatch);
            return false;
        }
        let length = Array::Length(Local::<Array>::op_arrow(&raw const propertyNames));
        if !CustomPreviewBudget::takeValues(budget, length) {
            {
                rt::temp!(t_6, String16);
                String16::ctor_i8_ptr(t_6.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, tryCatch, t_6.live());
            }
            return false;
        }
        for i in 0..length {
            let _loopScope = rt::scoped(HandleScope::new(isolate));
            let mut name = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get(Local::<Array>::op_arrow(&raw const propertyNames) as *mut Object, context, i),
                &raw mut name,
            ) {
                reportError(context, tryCatch);
                return false;
            }
            if Value::IsString(Local::<Value>::op_arrow(&raw const name)) {
                let hasRealNamedProperty = Object::HasRealNamedProperty(
                    Local::<Object>::op_arrow(&raw const object),
                    context,
                    Local::<Name>::new_T_373::<String_>(name.v8_As_const_432_fa655::<String_>()),
                );
                if hasRealNamedProperty.v8_IsNothing_const_179c1() {
                    reportError(context, tryCatch);
                    return false;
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
                reportError(context, tryCatch);
                return false;
            }
            let mut property = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(Local::<Object>::op_arrow(&raw const object), context, name),
                &raw mut property,
            ) {
                reportError(context, tryCatch);
                return false;
            }
            if Value::IsUndefined(Local::<Value>::op_arrow(&raw const property))
                || Value::IsFunction(Local::<Value>::op_arrow(&raw const property))
                || Value::IsSymbol(Local::<Value>::op_arrow(&raw const property))
            {
                continue;
            }
            if !CustomPreviewBudget::takeCharacters(
                budget,
                String_::Length(Local::<String_>::op_arrow(&raw const propertyName)) as usize,
            ) {
                {
                    rt::temp!(t_7, String16);
                    String16::ctor_i8_ptr(t_7.p(), c"JSONML is too large".as_ptr());
                    reportError_String16_ref(context, tryCatch, t_7.live());
                }
                return false;
            }
            let mut protocolProperty = unique_ptr_Value::new_157();
            let _protocolProperty = rt::guard(&raw mut protocolProperty);
            if !jsonMLValueToProtocolValue(
                sessionId,
                groupName,
                context,
                property,
                maxDepth.wrapping_sub(1),
                budget,
                &raw mut protocolProperty,
            ) {
                return false;
            }
            {
                rt::temp!(t_8, String16);
                DictionaryValue::setValue(
                    dict.op_arrow(),
                    {
                        toProtocolString(t_8.p(), isolate, propertyName);
                        t_8.live()
                    },
                    unique_ptr_Value::new(&raw mut protocolProperty),
                );
            }
        }
        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<DictionaryValue>(result, &raw mut dict);
        return true;
    }
    {
        rt::temp!(t_9, String16);
        String16::ctor_i8_ptr(t_9.p(), c"Cannot serialize value in JSONML".as_ptr());
        reportError_String16_ref(context, tryCatch, t_9.live());
    }
    false
}

pub unsafe fn substituteObjectTags(
    sessionId: i32,
    groupName: *const String16,
    context: Local<Context>,
    jsonML: Local<Array>,
    maxDepth: i32,
    budget: *mut CustomPreviewBudget,
    result: *mut unique_ptr_ListValue,
) -> bool {
    unique_ptr_ListValue::op_assign_unique_ptr_ListValue_ref(result, &mut rt::scoped(ListValue::create()).0);
    if Array::Length(Local::<Array>::op_arrow(&raw const jsonML)) == 0 {
        return true;
    }
    let isolate = Isolate::GetCurrent();
    let _handleScope = rt::scoped(HandleScope::new(isolate));
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    if maxDepth <= 0 {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"Too deep hierarchy of inlined custom previews".as_ptr());
            reportError_String16_ref(context, tryCatch, t_1.live());
        }
        return false;
    }
    let mut firstValue = Local::<Value>::new();
    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Object::Get(Local::<Array>::op_arrow(&raw const jsonML) as *mut Object, context, 0),
        &raw mut firstValue,
    ) {
        reportError(context, tryCatch);
        return false;
    }
    if Value::IsProxy(Local::<Value>::op_arrow(&raw const firstValue)) {
        {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"Proxy values are not allowed in JSONML".as_ptr());
            reportError_String16_ref(context, tryCatch, t_2.live());
        }
        return false;
    }
    if !Value::IsString(Local::<Value>::op_arrow(&raw const firstValue)) {
        {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), c"tag name must be a string".as_ptr());
            reportError_String16_ref(context, tryCatch, t_3.live());
        }
        return false;
    }
    let objectLiteral: Local<String_> = {
        rt::temp!(t_4, String16);
        String16::ctor_i8_ptr(t_4.p(), c"object".as_ptr());
        toV8String(isolate, t_4.live())
    };
    if String_::StringEquals(Local::<String_>::op_arrow(&firstValue.v8_As_const_432_fa655::<String_>()), objectLiteral)
    {
        if Array::Length(Local::<Array>::op_arrow(&raw const jsonML)) != 2 {
            {
                rt::temp!(t_5, String16);
                String16::ctor_i8_ptr(t_5.p(), c"object tag should have 2 elements".as_ptr());
                reportError_String16_ref(context, tryCatch, t_5.live());
            }
            return false;
        }
        if !CustomPreviewBudget::takeValues(budget, 1) {
            {
                rt::temp!(t_6, String16);
                String16::ctor_i8_ptr(t_6.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, tryCatch, t_6.live());
            }
            return false;
        }
        let mut attributesValue = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const jsonML) as *mut Object, context, 1),
            &raw mut attributesValue,
        ) {
            reportError(context, tryCatch);
            return false;
        }
        if !Value::IsObject(Local::<Value>::op_arrow(&raw const attributesValue)) {
            {
                rt::temp!(t_7, String16);
                String16::ctor_i8_ptr(t_7.p(), c"attributes should be an Object".as_ptr());
                reportError_String16_ref(context, tryCatch, t_7.live());
            }
            return false;
        }
        if Value::IsProxy(Local::<Value>::op_arrow(&raw const attributesValue)) {
            {
                rt::temp!(t_8, String16);
                String16::ctor_i8_ptr(t_8.p(), c"Proxy values are not allowed in JSONML".as_ptr());
                reportError_String16_ref(context, tryCatch, t_8.live());
            }
            return false;
        }
        let attributes = attributesValue.v8_As_const_432_fa655::<Object>();
        let mut originValue = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const attributes),
                context,
                Local::<Value>::new_T_373::<String_>(objectLiteral),
            ),
            &raw mut originValue,
        ) {
            reportError(context, tryCatch);
            return false;
        }
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const originValue)) {
            {
                rt::temp!(t_9, String16);
                String16::ctor_i8_ptr(t_9.p(), c"obligatory attribute \"object\" isn't specified".as_ptr());
                reportError_String16_ref(context, tryCatch, t_9.live());
            }
            return false;
        }
        if Value::IsString(Local::<Value>::op_arrow(&raw const originValue))
            && !CustomPreviewBudget::takeCharacters(
                budget,
                String_::Length(Local::<String_>::op_arrow(&originValue.v8_As_const_432_fa655::<String_>())) as usize,
            )
        {
            {
                rt::temp!(t_10, String16);
                String16::ctor_i8_ptr(t_10.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, tryCatch, t_10.live());
            }
            return false;
        }
        let mut configValue = Local::<Value>::new();
        if {
            rt::temp!(t_11, String16);
            !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const attributes),
                    context,
                    Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                        String16::ctor_i8_ptr(t_11.p(), c"config".as_ptr());
                        t_11.live()
                    })),
                ),
                &raw mut configValue,
            )
        } {
            reportError(context, tryCatch);
            return false;
        }
        let inspector = GetInspector(isolate) as *mut V8InspectorImpl;
        let mut inspectedContext =
            V8InspectorImpl::getContext(inspector, InspectedContext::contextId_Local_Context(context));
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        if !inspectedContext.__Cr_to_bool_const_8afed() {
            {
                rt::temp!(t_12, String16);
                String16::ctor_i8_ptr(t_12.p(), c"cannot find context with specified id".as_ptr());
                reportError_String16_ref(context, tryCatch, t_12.live());
            }
            return false;
        }
        let mut injectedScript = InspectedContext::getInjectedScript(inspectedContext.op_arrow(), sessionId);
        let _injectedScript = rt::guard(&raw mut injectedScript);
        if !injectedScript.__Cr_to_bool_const_8afed() {
            {
                rt::temp!(t_13, String16);
                String16::ctor_i8_ptr(t_13.p(), c"cannot find context with specified id".as_ptr());
                reportError_String16_ref(context, tryCatch, t_13.live());
            }
            return false;
        }
        let mut wrapper = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        let _wrapper = rt::guard(&raw mut wrapper);
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t_15, WrapOptions);
            rt::temp!(t_14, WrapOptions);
            InjectedScript::wrapObject_MaybeLocal_Value(
                response,
                injectedScript.op_arrow(),
                originValue,
                groupName,
                {
                    WrapOptions::ctor(t_14.p(), {
                        *t_15.p() = WrapOptions {
                            mode: wrap_mode::kIdOnly,
                            serializationOptions: WrapSerializationOptions {
                                maxDepth: kMaxInt,
                                additionalParameters: Global::<Object>::new(),
                            },
                        };
                        t_15.live()
                    });
                    t_14.live()
                },
                MaybeLocal::<Value>::v8_new_T_741_65e77(configValue),
                maxDepth.wrapping_sub(1),
                budget,
                &raw mut wrapper,
            );
        }
        let _response = rt::guard(response);
        // Wrapping the object runs the (nested) custom formatters, which might
        // terminate execution. Don't call into V8 anymore in that case, since the
        // next V8 API call would clear the pending termination exception.
        if Isolate::IsExecutionTerminating(isolate) {
            return false;
        }
        if (*budget).exhausted {
            if !DispatchResponse::IsSuccess(response) {
                {
                    rt::temp!(t_16, String16);
                    String16::ctor_i8_ptr(t_16.p(), c"JSONML is too large".as_ptr());
                    reportError_String16_ref(context, tryCatch, t_16.live());
                }
            }
            return false;
        }
        if !DispatchResponse::IsSuccess(response) || !wrapper.to_bool() {
            {
                rt::temp!(t_17, String16);
                String16::ctor_i8_ptr(t_17.p(), c"cannot wrap value".as_ptr());
                reportError_String16_ref(context, tryCatch, t_17.live());
            }
            return false;
        }
        rt::local!(cbor, vector_JsType);
        Serializable::Serialize(cbor, wrapper.op_arrow() as *const Serializable);
        let _cbor = rt::guard(cbor);
        let mut protocolWrapper = crate::gen_::src::inspector::protocol::Protocol::Value::parseBinary(
            vector_JsType::data(cbor),
            vector_JsType::size(cbor),
        );
        let _protocolWrapper = rt::guard(&raw mut protocolWrapper);
        if !protocolWrapper.to_bool() {
            {
                rt::temp!(t_18, String16);
                String16::ctor_i8_ptr(t_18.p(), c"cannot wrap value".as_ptr());
                reportError_String16_ref(context, tryCatch, t_18.live());
            }
            return false;
        }
        ListValue::pushValue(
            (*result).op_arrow(),
            unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>(
                &mut rt::scoped(StringValue::create(c"object".as_ptr())).0,
            ),
        );
        ListValue::pushValue((*result).op_arrow(), unique_ptr_Value::new(&raw mut protocolWrapper));
    } else {
        // Take all the child elements from the budget upfront, so that we fail
        // early (before converting any of them) if they don't fit.
        let length = Array::Length(Local::<Array>::op_arrow(&raw const jsonML));
        let childCount: u32 = if length > 0 { length.wrapping_sub(1) } else { 0 };
        if !CustomPreviewBudget::takeValues(budget, childCount)
            || !CustomPreviewBudget::takeCharacters(
                budget,
                String_::Length(Local::<String_>::op_arrow(&firstValue.v8_As_const_432_fa655::<String_>())) as usize,
            )
        {
            {
                rt::temp!(t_19, String16);
                String16::ctor_i8_ptr(t_19.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, tryCatch, t_19.live());
            }
            return false;
        }
        {
            rt::temp!(t_20, String16);
            rt::temp!(t_21, unique_ptr_StringValue);
            ListValue::pushValue(
                (*result).op_arrow(),
                unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>({
                    toProtocolString(t_20.p(), isolate, firstValue.v8_As_const_432_fa655::<String_>());
                    *t_21.p() = StringValue::create_String16_ref(t_20.live());
                    t_21.live()
                }),
            );
        }
        for i in 1..length {
            let _loopScope = rt::scoped(HandleScope::new(isolate));
            let mut value = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get(Local::<Array>::op_arrow(&raw const jsonML) as *mut Object, context, i),
                &raw mut value,
            ) {
                reportError(context, tryCatch);
                return false;
            }
            if Value::IsProxy(Local::<Value>::op_arrow(&raw const value)) {
                {
                    rt::temp!(t_22, String16);
                    String16::ctor_i8_ptr(t_22.p(), c"Proxy values are not allowed in JSONML".as_ptr());
                    reportError_String16_ref(context, tryCatch, t_22.live());
                }
                return false;
            }
            if Value::IsArray(Local::<Value>::op_arrow(&raw const value)) {
                let mut childList = unique_ptr_ListValue::new_157();
                let _childList = rt::guard(&raw mut childList);
                if Array::Length(Local::<Array>::op_arrow(&value.v8_As_const_432_fa655::<Array>())) > 0 {
                    if !substituteObjectTags(
                        sessionId,
                        groupName,
                        context,
                        value.v8_As_const_432_fa655::<Array>(),
                        maxDepth.wrapping_sub(1),
                        budget,
                        &raw mut childList,
                    ) {
                        return false;
                    }
                } else {
                    unique_ptr_ListValue::op_assign_unique_ptr_ListValue_ref(
                        &raw mut childList,
                        &mut rt::scoped(ListValue::create()).0,
                    );
                }
                ListValue::pushValue(
                    (*result).op_arrow(),
                    unique_ptr_Value::__Cr_new_T_192_5224d::<ListValue>(&raw mut childList),
                );
            } else {
                let mut protocolElement = unique_ptr_Value::new_157();
                let _protocolElement = rt::guard(&raw mut protocolElement);
                if !jsonMLValueToProtocolValue(
                    sessionId,
                    groupName,
                    context,
                    value,
                    maxDepth.wrapping_sub(1),
                    budget,
                    &raw mut protocolElement,
                ) {
                    return false;
                }
                ListValue::pushValue((*result).op_arrow(), unique_ptr_Value::new(&raw mut protocolElement));
            }
        }
    }
    true
}

pub unsafe fn bodyCallback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = Isolate::GetCurrent();
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    let context = Isolate::GetCurrentContext(isolate);
    rt::local!(microtasksScope, MicrotasksScope);
    MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
    let _microtasksScope = rt::guard(microtasksScope);
    let bodyConfig = FunctionCallbackInfo::<Value>::DataV2::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)
    .v8_As_const_432_fa655::<Value>()
    .v8_As_const_432_fa655::<Object>();
    let mut objectValue = Local::<Value>::new();
    if {
        rt::temp!(t_1, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const bodyConfig),
                context,
                Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_1.p(), c"object".as_ptr());
                    t_1.live()
                })),
            ),
            &raw mut objectValue,
        )
    } {
        reportError(context, tryCatch);
        return;
    }
    if !Value::IsObject(Local::<Value>::op_arrow(&raw const objectValue)) {
        {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"object should be an Object".as_ptr());
            reportError_String16_ref(context, tryCatch, t_2.live());
        }
        return;
    }
    let object = objectValue.v8_As_const_432_fa655::<Object>();
    let mut formatterValue = Local::<Value>::new();
    if {
        rt::temp!(t_3, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const bodyConfig),
                context,
                Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_3.p(), c"formatter".as_ptr());
                    t_3.live()
                })),
            ),
            &raw mut formatterValue,
        )
    } {
        reportError(context, tryCatch);
        return;
    }
    if !Value::IsObject(Local::<Value>::op_arrow(&raw const formatterValue)) {
        {
            rt::temp!(t_4, String16);
            String16::ctor_i8_ptr(t_4.p(), c"formatter should be an Object".as_ptr());
            reportError_String16_ref(context, tryCatch, t_4.live());
        }
        return;
    }
    let formatter = formatterValue.v8_As_const_432_fa655::<Object>();
    let mut bodyValue = Local::<Value>::new();
    if {
        rt::temp!(t_5, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const formatter),
                context,
                Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_5.p(), c"body".as_ptr());
                    t_5.live()
                })),
            ),
            &raw mut bodyValue,
        )
    } {
        reportError(context, tryCatch);
        return;
    }
    if !Value::IsFunction(Local::<Value>::op_arrow(&raw const bodyValue)) {
        {
            rt::temp!(t_6, String16);
            String16::ctor_i8_ptr(t_6.p(), c"body should be a Function".as_ptr());
            reportError_String16_ref(context, tryCatch, t_6.live());
        }
        return;
    }
    let bodyFunction = bodyValue.v8_As_const_432_fa655::<Function>();
    let mut configValue = Local::<Value>::new();
    if {
        rt::temp!(t_7, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const bodyConfig),
                context,
                Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_7.p(), c"config".as_ptr());
                    t_7.live()
                })),
            ),
            &raw mut configValue,
        )
    } {
        reportError(context, tryCatch);
        return;
    }
    let mut sessionIdValue = Local::<Value>::new();
    if {
        rt::temp!(t_8, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const bodyConfig),
                context,
                Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_8.p(), c"sessionId".as_ptr());
                    t_8.live()
                })),
            ),
            &raw mut sessionIdValue,
        )
    } {
        reportError(context, tryCatch);
        return;
    }
    if !Value::IsInt32(Local::<Value>::op_arrow(&raw const sessionIdValue)) {
        {
            rt::temp!(t_9, String16);
            String16::ctor_i8_ptr(t_9.p(), c"sessionId should be an Int32".as_ptr());
            reportError_String16_ref(context, tryCatch, t_9.live());
        }
        return;
    }
    let mut groupNameValue = Local::<Value>::new();
    if {
        rt::temp!(t_10, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const bodyConfig),
                context,
                Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_10.p(), c"groupName".as_ptr());
                    t_10.live()
                })),
            ),
            &raw mut groupNameValue,
        )
    } {
        reportError(context, tryCatch);
        return;
    }
    if !Value::IsString(Local::<Value>::op_arrow(&raw const groupNameValue)) {
        {
            rt::temp!(t_11, String16);
            String16::ctor_i8_ptr(t_11.p(), c"groupName should be a string".as_ptr());
            reportError_String16_ref(context, tryCatch, t_11.live());
        }
        return;
    }
    let mut formattedValue = Local::<Value>::new();
    let mut args: [Local<Value>; 2] = [Local::<Value>::new_T_373::<Object>(object), configValue];
    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Function::Call(
            Local::<Function>::op_arrow(&raw const bodyFunction),
            context,
            Local::<Value>::new_T_373::<Object>(formatter),
            2,
            &raw mut args as *mut Local<Value>,
        ),
        &raw mut formattedValue,
    ) {
        reportError(context, tryCatch);
        return;
    }
    if Value::IsNull(Local::<Value>::op_arrow(&raw const formattedValue)) {
        ReturnValue::<Value>::Set_T::<Value>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            formattedValue,
        );
        return;
    }
    if !Value::IsArray(Local::<Value>::op_arrow(&raw const formattedValue)) {
        {
            rt::temp!(t_12, String16);
            String16::ctor_i8_ptr(t_12.p(), c"body should return an Array".as_ptr());
            reportError_String16_ref(context, tryCatch, t_12.live());
        }
        return;
    }
    let jsonML = formattedValue.v8_As_const_432_fa655::<Array>();
    let mut protocolJsonML = unique_ptr_ListValue::new_157();
    let _protocolJsonML = rt::guard(&raw mut protocolJsonML);
    let mut budget = CustomPreviewBudget::new();
    let budgetBefore = budget.characters;
    if {
        rt::temp!(t_13, String16);
        !substituteObjectTags(
            Int32::Value(Local::<Int32>::op_arrow(&sessionIdValue.v8_As_const_432_fa655::<Int32>())),
            {
                toProtocolString(t_13.p(), isolate, groupNameValue.v8_As_const_432_fa655::<String_>());
                t_13.live()
            },
            context,
            jsonML,
            kMaxCustomPreviewDepth,
            &raw mut budget,
            &raw mut protocolJsonML,
        )
    } {
        return;
    }
    let mut json = vector_JsType::new();
    let _json = rt::guard(&raw mut json);
    {
        rt::temp!(t_14, vector_JsType);
        Serializable::Serialize(t_14.p(), &raw const (*protocolJsonML.op_arrow()).base.base);
        ConvertCBORToJSON_vector_u8_ptr(SpanFrom_T::<u8>(t_14.live()), &raw mut json);
    }
    let charged = budgetBefore.wrapping_sub(budget.characters);
    if vector_JsType::size(&raw const json) > charged as usize
        && !CustomPreviewBudget::takeCharacters(
            &raw mut budget,
            vector_JsType::size(&raw const json).wrapping_sub(charged as usize),
        )
    {
        {
            rt::temp!(t_15, String16);
            String16::ctor_i8_ptr(t_15.p(), c"JSONML is too large".as_ptr());
            reportError_String16_ref(context, tryCatch, t_15.live());
        }
        return;
    }
    let mut detachedJsonML = Local::<Value>::new();
    let serialized = StringView::new_u8_ptr(vector_JsType::data(&raw mut json), vector_JsType::size(&raw const json));
    if StringView::length(&raw const serialized) >= String_::kMaxLength as usize
        || !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &JSON::Parse(
                context,
                toV8String_StringView_ref(isolate, &raw const serialized),
                __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(
                    nullopt,
                ),
            ),
            &raw mut detachedJsonML,
        )
    {
        {
            rt::temp!(t_16, String16);
            String16::ctor_i8_ptr(t_16.p(), c"cannot serialize body".as_ptr());
            reportError_String16_ref(context, tryCatch, t_16.live());
        }
        return;
    }
    ReturnValue::<Value>::Set_T::<Value>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        detachedJsonML,
    );
}

pub unsafe fn generateCustomPreview(
    injectedScript: *mut InjectedScript,
    groupName: *const String16,
    object: Local<Object>,
    maybeConfig: MaybeLocal<Value>,
    maxDepth: i32,
    mut budget: *mut CustomPreviewBudget,
    preview: *mut unique_ptr_CustomPreview,
) {
    let isolate = InspectedContext::isolate(InjectedScript::context(injectedScript));
    let sessionId = InjectedScript::sessionId(injectedScript);
    let wrappingContextId = InspectedContext::contextId(InjectedScript::context(injectedScript));
    let mut context = Local::<Context>::new();
    if !MaybeLocal::<Context>::v8_ToLocal_T_const_756_2b9e9(
        &Object::GetCreationContext_Isolate_ptr(Local::<Object>::op_arrow(&raw const object), isolate),
        &raw mut context,
    ) {
        return;
    }
    rt::local!(contextScope, Context_Scope);
    Context_Scope::ctor(contextScope, context);
    let _contextScope = rt::guard(contextScope);
    rt::local!(microtasksScope, MicrotasksScope);
    MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
    let _microtasksScope = rt::guard(microtasksScope);
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    rt::local!(suppress, Isolate_SuppressMicrotaskExecutionScope);
    Isolate_SuppressMicrotaskExecutionScope::ctor(suppress, isolate, std::ptr::null_mut::<MicrotaskQueue>());
    let _suppress = rt::guard(suppress);
    let mut configValue = Local::<Value>::new();
    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(&raw const maybeConfig, &raw mut configValue) {
        configValue = Local::<Value>::new_T_373::<Primitive>(Undefined(isolate));
    }
    let global = Context::Global(Local::<Context>::op_arrow(&raw const context));
    let mut formattersValue = Local::<Value>::new();
    if {
        rt::temp!(t_1, String16);
        !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const global),
                context,
                Local::<Value>::new_T_373::<String_>(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_1.p(), c"devtoolsFormatters".as_ptr());
                    t_1.live()
                })),
            ),
            &raw mut formattersValue,
        )
    } {
        reportError(context, tryCatch);
        return;
    }
    if !Value::IsArray(Local::<Value>::op_arrow(&raw const formattersValue)) {
        return;
    }
    let formatters = formattersValue.v8_As_const_432_fa655::<Array>();
    let headerLiteral: Local<String_> = {
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_2.p(), c"header".as_ptr());
        toV8String(isolate, t_2.live())
    };
    let hasBodyLiteral: Local<String_> = {
        rt::temp!(t_3, String16);
        String16::ctor_i8_ptr(t_3.p(), c"hasBody".as_ptr());
        toV8String(isolate, t_3.live())
    };
    let mut i: u32 = 0;
    while i < Array::Length(Local::<Array>::op_arrow(&raw const formatters)) {
        'next: {
            let mut formatterValue = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get(Local::<Array>::op_arrow(&raw const formatters) as *mut Object, context, i),
                &raw mut formatterValue,
            ) {
                reportError(context, tryCatch);
                return;
            }
            if !Value::IsObject(Local::<Value>::op_arrow(&raw const formatterValue)) {
                {
                    rt::temp!(t_4, String16);
                    reportError_String16_ref(context, tryCatch, {
                        String16::ctor_i8_ptr(t_4.p(), c"formatter should be an Object".as_ptr());
                        t_4.live()
                    });
                }
                return;
            }
            let formatter = formatterValue.v8_As_const_432_fa655::<Object>();
            let mut headerValue = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const formatter),
                    context,
                    Local::<Value>::new_T_373::<String_>(headerLiteral),
                ),
                &raw mut headerValue,
            ) {
                reportError(context, tryCatch);
                return;
            }
            if !Value::IsFunction(Local::<Value>::op_arrow(&raw const headerValue)) {
                {
                    rt::temp!(t_5, String16);
                    reportError_String16_ref(context, tryCatch, {
                        String16::ctor_i8_ptr(t_5.p(), c"header should be a Function".as_ptr());
                        t_5.live()
                    });
                }
                return;
            }
            let headerFunction = headerValue.v8_As_const_432_fa655::<Function>();
            let mut formattedValue = Local::<Value>::new();
            let mut args: [Local<Value>; 2] = [Local::<Value>::new_T_373::<Object>(object), configValue];
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Function::Call(
                    Local::<Function>::op_arrow(&raw const headerFunction),
                    context,
                    Local::<Value>::new_T_373::<Object>(formatter),
                    2,
                    &raw mut args as *mut Local<Value>,
                ),
                &raw mut formattedValue,
            ) {
                reportError(context, tryCatch);
                return;
            }
            if !Value::IsArray(Local::<Value>::op_arrow(&raw const formattedValue)) {
                break 'next;
            }
            let jsonML = formattedValue.v8_As_const_432_fa655::<Array>();
            let mut hasBodyFunctionValue = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const formatter),
                    context,
                    Local::<Value>::new_T_373::<String_>(hasBodyLiteral),
                ),
                &raw mut hasBodyFunctionValue,
            ) {
                reportError(context, tryCatch);
                return;
            }
            if !Value::IsFunction(Local::<Value>::op_arrow(&raw const hasBodyFunctionValue)) {
                break 'next;
            }
            let hasBodyFunction = hasBodyFunctionValue.v8_As_const_432_fa655::<Function>();
            let mut hasBodyValue = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Function::Call(
                    Local::<Function>::op_arrow(&raw const hasBodyFunction),
                    context,
                    Local::<Value>::new_T_373::<Object>(formatter),
                    2,
                    &raw mut args as *mut Local<Value>,
                ),
                &raw mut hasBodyValue,
            ) {
                reportError(context, tryCatch);
                return;
            }
            let hasBody = Boolean::Value(Local::<Boolean>::op_arrow(&Value::ToBoolean(
                Local::<Value>::op_arrow(&raw const hasBodyValue),
                isolate,
            )));
            let mut protocolJsonML = unique_ptr_ListValue::new_157();
            let _protocolJsonML = rt::guard(&raw mut protocolJsonML);
            let mut defaultBudget = CustomPreviewBudget::new();
            if budget.is_null() {
                budget = &raw mut defaultBudget;
            }
            let budgetBefore = (*budget).characters;
            if !substituteObjectTags(sessionId, groupName, context, jsonML, maxDepth, budget, &raw mut protocolJsonML) {
                return;
            }
            let mut json = vector_JsType::new();
            let _json = rt::guard(&raw mut json);
            {
                rt::temp!(t_6, vector_JsType);
                Serializable::Serialize(t_6.p(), &raw const (*protocolJsonML.op_arrow()).base.base);
                ConvertCBORToJSON_vector_u8_ptr(SpanFrom_T::<u8>(t_6.live()), &raw mut json);
            }
            let charged = budgetBefore.wrapping_sub((*budget).characters);
            if vector_JsType::size(&raw const json) > charged as usize
                && !CustomPreviewBudget::takeCharacters(
                    budget,
                    vector_JsType::size(&raw const json).wrapping_sub(charged as usize),
                )
            {
                {
                    rt::temp!(t_7, String16);
                    reportError_String16_ref(context, tryCatch, {
                        String16::ctor_i8_ptr(t_7.p(), c"JSONML is too large".as_ptr());
                        t_7.live()
                    });
                }
                return;
            }
            let serialized =
                StringView::new_u8_ptr(vector_JsType::data(&raw mut json), vector_JsType::size(&raw const json));
            if StringView::length(&raw const serialized) >= String_::kMaxLength as usize {
                (*budget).exhausted = true;
                {
                    rt::temp!(t_8, String16);
                    reportError_String16_ref(context, tryCatch, {
                        String16::ctor_i8_ptr(t_8.p(), c"cannot serialize header".as_ptr());
                        t_8.live()
                    });
                }
                return;
            }
            rt::local!(header, String16);
            toString16(header, &raw const serialized);
            let _header = rt::guard(header);
            let mut bodyFunction = Local::<Function>::new();
            if hasBody {
                let bodyConfig = Object::New(isolate);
                if {
                    rt::temp!(t_9, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const bodyConfig),
                        context,
                        Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_9.p(), c"sessionId".as_ptr());
                            t_9.live()
                        })),
                        Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, sessionId)),
                    )
                    .v8_IsNothing_const_179c1()
                } {
                    reportError(context, tryCatch);
                    return;
                }
                if {
                    rt::temp!(t_10, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const bodyConfig),
                        context,
                        Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_10.p(), c"formatter".as_ptr());
                            t_10.live()
                        })),
                        Local::<Value>::new_T_373::<Object>(formatter),
                    )
                    .v8_IsNothing_const_179c1()
                } {
                    reportError(context, tryCatch);
                    return;
                }
                if {
                    rt::temp!(t_11, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const bodyConfig),
                        context,
                        Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_11.p(), c"groupName".as_ptr());
                            t_11.live()
                        })),
                        Local::<Value>::new_T_373::<String_>(toV8String(isolate, groupName)),
                    )
                    .v8_IsNothing_const_179c1()
                } {
                    reportError(context, tryCatch);
                    return;
                }
                if {
                    rt::temp!(t_12, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const bodyConfig),
                        context,
                        Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_12.p(), c"config".as_ptr());
                            t_12.live()
                        })),
                        configValue,
                    )
                    .v8_IsNothing_const_179c1()
                } {
                    reportError(context, tryCatch);
                    return;
                }
                if {
                    rt::temp!(t_13, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const bodyConfig),
                        context,
                        Local::<Name>::new_T_373::<String_>(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_13.p(), c"object".as_ptr());
                            t_13.live()
                        })),
                        Local::<Value>::new_T_373::<Object>(object),
                    )
                    .v8_IsNothing_const_179c1()
                } {
                    reportError(context, tryCatch);
                    return;
                }
                if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
                    &Function::New(
                        context,
                        Some(bodyCallback),
                        Local::<Data>::new_T_373::<Object>(bodyConfig),
                        0,
                        constructor_behavior::kAllow,
                        side_effect_type::kHasSideEffect,
                    ),
                    &raw mut bodyFunction,
                ) {
                    reportError(context, tryCatch);
                    return;
                }
            }
            unique_ptr_CustomPreview::op_assign_unique_ptr_CustomPreview_ref(
                preview,
                &mut rt::scoped(CustomPreview_CustomPreviewBuilder::<2>::build(
                    CustomPreview_CustomPreviewBuilder::<0>::setHeader(
                        &mut rt::scoped(CustomPreview::create()).0,
                        header,
                    ),
                ))
                .0,
            );
            if !bodyFunction.base.base.IsEmpty() {
                let inspector = GetInspector(isolate) as *mut V8InspectorImpl;
                let mut inspectedContext = V8InspectorImpl::getContext(inspector, wrappingContextId);
                let _inspectedContext = rt::guard(&raw mut inspectedContext);
                if !inspectedContext.__Cr_to_bool_const_8afed() {
                    {
                        rt::temp!(t_14, String16);
                        reportError_String16_ref(context, tryCatch, {
                            String16::ctor_i8_ptr(t_14.p(), c"cannot find context with specified id".as_ptr());
                            t_14.live()
                        });
                    }
                    return;
                }
                let mut script = InspectedContext::getInjectedScript(inspectedContext.op_arrow(), sessionId);
                let _script = rt::guard(&raw mut script);
                if !script.__Cr_to_bool_const_8afed() {
                    {
                        rt::temp!(t_15, String16);
                        reportError_String16_ref(context, tryCatch, {
                            String16::ctor_i8_ptr(t_15.p(), c"cannot find context with specified id".as_ptr());
                            t_15.live()
                        });
                    }
                    return;
                }
                {
                    rt::temp!(t_16, String16);
                    CustomPreview::setBodyGetterId((*preview).op_arrow(), {
                        InjectedScript::bindObject(
                            t_16.p(),
                            script.op_arrow(),
                            Local::<Value>::new_T_373::<Function>(bodyFunction),
                            groupName,
                        );
                        t_16.live()
                    });
                }
            }
            return;
        }
        i = i.wrapping_add(1);
    }
}

pub const kMaxCustomPreviewDepth: i32 = 20;

/// Limits the total size of the JSONML that custom formatters can produce for a
/// single preview (including nested ["object", {...}] tags).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewBudget {
    /// The remaining number of array elements and object properties.
    pub values: u32,
    /// The remaining number of characters in strings and property names.
    pub characters: u32,
    pub exhausted: bool,
}

impl CustomPreviewBudget {
    #[inline]
    pub unsafe fn new() -> Self { Self { values: 100_000, characters: kMaxArrayLength, exhausted: false } }

    /// Charges array elements or object properties against the remaining
    /// custom-preview budget. When |count| exceeds the remaining budget, clamps
    /// |values| to 0, sets |exhausted = true|, and returns false.
    #[inline]
    pub unsafe fn takeValues(this: *mut Self, count: u32) -> bool {
        if count > (*this).values {
            (*this).values = 0;
            (*this).exhausted = true;
            return false;
        }
        (*this).values = (*this).values.wrapping_sub(count);
        true
    }

    /// Charges UTF-16 code units against the remaining custom-preview budget.
    /// When |count| exceeds the remaining budget, clamps |characters| to 0,
    /// sets |exhausted = true|, and returns false.
    #[inline]
    pub unsafe fn takeCharacters(this: *mut Self, count: usize) -> bool {
        if count > (*this).characters as usize {
            (*this).characters = 0;
            (*this).exhausted = true;
            return false;
        }
        (*this).characters = (*this).characters.wrapping_sub(count as u32);
        true
    }
}
