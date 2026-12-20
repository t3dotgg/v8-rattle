// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/custom-preview.cc, src/inspector/custom-preview.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    CustomPreview, CustomPreview_CustomPreviewBuilder_0, CustomPreview_CustomPreviewBuilder_2,
};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_inspector::{StringView, V8InspectorClient_vtable};
use crate::include::v8_isolate::{Isolate, Isolate_SuppressMicrotaskExecutionScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{
    HandleScope, LocalVector_Value, Local_Array, Local_Boolean, Local_Context, Local_Data, Local_Function, Local_Int32,
    Local_Message, Local_Name, Local_Number, Local_Object, Local_String_, Local_Value, MaybeLocal_Array,
    MaybeLocal_Context, MaybeLocal_Function, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_message::Message;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope};
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_persistent_handle::Global_Object;
use crate::include::v8_primitive::{Boolean, Int32, Integer, Number, String_, Undefined};
use crate::include::v8_template::constructor_behavior;
use crate::include::v8_value::Value;
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::common::globals::kMaxInt;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_RemoteObject_46b3c, unique_ptr_CustomPreview, unique_ptr_ListValue, unique_ptr_StringValue,
    unique_ptr_V8ConsoleMessage, unique_ptr_V8StackTraceImpl, unique_ptr_Value,
};
use crate::src::copies::lib::__optional::optional::optional_ScriptOrigin;
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::copies::lib::span::span_const_Local_Value;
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
use crate::third_party::inspector_protocol::crdtp::span::SpanFrom_vector_u8_void;

pub unsafe fn reportError(context: Local_Context, tryCatch: *const TryCatch) {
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
    let mut message: Local_String_ = {
        rt::temp!(t_1, String16);
        String16::ctor_i8_ptr(t_1.p(), c"<no message available>".as_ptr());
        toV8String(isolate, t_1.live())
    };
    if !TryCatch::Message(tryCatch).base.base.IsEmpty() {
        message = Message::Get(Local_Message::op_arrow(&TryCatch::Message(tryCatch)));
    }
    let prefix: Local_String_ = {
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
    let mut arguments = LocalVector_Value::new(isolate);
    let _arguments = rt::guard(&raw mut arguments);
    LocalVector_Value::push_back(&raw mut arguments, Local_Value::new_String_(message));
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
            span_const_Local_Value::new_LocalVector_Value_ref(&raw mut arguments),
            {
                String16::ctor(t_5.p());
                t_5.live()
            },
            unique_ptr_V8StackTraceImpl::new_f9c8(std::ptr::null_mut::<rt::c_void>()),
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

pub unsafe fn reportError_String16_ref(context: Local_Context, tryCatch: *const TryCatch, message: *const String16) {
    let isolate = Isolate::GetCurrent();
    if Isolate::IsExecutionTerminating(isolate) {
        return;
    }
    Isolate::ThrowException(isolate, Local_Value::new_String_(toV8String(isolate, message)));
    reportError(context, tryCatch);
}

pub unsafe fn jsonMLValueToProtocolValue(
    sessionId: i32,
    groupName: *const String16,
    context: Local_Context,
    value: Local_Value,
    maxDepth: i32,
    budget: *mut CustomPreviewBudget,
    result: *mut unique_ptr_Value,
) -> bool {
    let isolate = Isolate::GetCurrent();
    let _handleScope = rt::scoped(HandleScope::new(isolate));
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    if Value::IsProxy(Local_Value::op_arrow(&raw const value)) {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"Proxy values are not allowed in JSONML".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_1.live());
        }
        return false;
    }
    if Value::IsNull(Local_Value::op_arrow(&raw const value))
        || Value::IsUndefined(Local_Value::op_arrow(&raw const value))
        || Value::IsFunction(Local_Value::op_arrow(&raw const value))
        || Value::IsSymbol(Local_Value::op_arrow(&raw const value))
    {
        unique_ptr_Value::op_assign(
            result,
            &mut rt::scoped(crate::gen_::src::inspector::protocol::Protocol::Value::null()).0,
        );
        return true;
    }
    if Value::IsBoolean(Local_Value::op_arrow(&raw const value)) {
        unique_ptr_Value::op_assign_FundamentalValue_fb3f(
            result,
            &mut rt::scoped(FundamentalValue::create_bool(Boolean::Value(Local_Boolean::op_arrow(
                &value.As_Boolean(),
            ))))
            .0,
        );
        return true;
    }
    if Value::IsNumber(Local_Value::op_arrow(&raw const value)) {
        let doubleValue = Number::Value(Local_Number::op_arrow(&value.As_Number()));
        if doubleValue == 0.0 {
            unique_ptr_Value::op_assign_FundamentalValue_fb3f(
                result,
                &mut rt::scoped(FundamentalValue::create_i32(0)).0,
            );
            return true;
        }
        if !isfinite_f64(doubleValue) {
            unique_ptr_Value::op_assign(
                result,
                &mut rt::scoped(crate::gen_::src::inspector::protocol::Protocol::Value::null()).0,
            );
            return true;
        }
        if doubleValue >= i32::MIN as f64 && doubleValue <= i32::MAX as f64 {
            let intValue: i32 = rt::f64_to_i32(doubleValue);
            if intValue as f64 == doubleValue {
                unique_ptr_Value::op_assign_FundamentalValue_fb3f(
                    result,
                    &mut rt::scoped(FundamentalValue::create_i32(intValue)).0,
                );
                return true;
            }
        }
        unique_ptr_Value::op_assign_FundamentalValue_fb3f(
            result,
            &mut rt::scoped(FundamentalValue::create(doubleValue)).0,
        );
        return true;
    }
    if Value::IsString(Local_Value::op_arrow(&raw const value)) {
        let string: Local_String_ = value.As_String_();
        if !CustomPreviewBudget::takeCharacters(
            budget,
            String_::Length(Local_String_::op_arrow(&raw const string)) as usize,
        ) {
            {
                rt::temp!(t_2, String16);
                String16::ctor_i8_ptr(t_2.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_2.live());
            }
            return false;
        }
        {
            rt::temp!(t_3, String16);
            rt::temp!(t_4, unique_ptr_StringValue);
            toProtocolString(t_3.p(), isolate, string);
            *t_4.p() = StringValue::create_String16_ref(t_3.live());
            unique_ptr_Value::op_assign_StringValue_719a(result, t_4.live())
        };
        return true;
    }
    if Value::IsArray(Local_Value::op_arrow(&raw const value)) {
        let mut listResult = unique_ptr_ListValue::new_default_delete_ListValue_0();
        let _listResult = rt::guard(&raw mut listResult);
        if !substituteObjectTags(sessionId, groupName, context, value.As_Array(), maxDepth, budget, &raw mut listResult)
        {
            return false;
        }
        unique_ptr_Value::op_assign_ListValue_a8e0(result, &raw mut listResult);
        return true;
    }
    if Value::IsObject(Local_Value::op_arrow(&raw const value)) {
        if maxDepth <= 0 {
            {
                rt::temp!(t_5, String16);
                String16::ctor_i8_ptr(t_5.p(), c"Too deep hierarchy of inlined custom previews".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_5.live());
            }
            return false;
        }
        let object: Local_Object = value.As_Object();
        let mut dict = DictionaryValue::create();
        let _dict = rt::guard(&raw mut dict);
        let mut propertyNames = Local_Array::new();
        if !MaybeLocal_Array::ToLocal_Array(
            &Object::GetOwnPropertyNames(Local_Object::op_arrow(&raw const object), context),
            &raw mut propertyNames,
        ) {
            reportError(context, &raw const tryCatch);
            return false;
        }
        let length = Array::Length(Local_Array::op_arrow(&raw const propertyNames));
        if !CustomPreviewBudget::takeValues(budget, length) {
            {
                rt::temp!(t_6, String16);
                String16::ctor_i8_ptr(t_6.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_6.live());
            }
            return false;
        }
        for i in 0..length {
            let _loopScope = rt::scoped(HandleScope::new(isolate));
            let mut name = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &Object::Get(Local_Array::op_arrow(&raw const propertyNames) as *mut Object, context, i),
                &raw mut name,
            ) {
                reportError(context, &raw const tryCatch);
                return false;
            }
            if Value::IsString(Local_Value::op_arrow(&raw const name)) {
                let hasRealNamedProperty = Object::HasRealNamedProperty(
                    Local_Object::op_arrow(&raw const object),
                    context,
                    Local_Name::new_String_(name.As_String_()),
                );
                if hasRealNamedProperty.IsNothing() {
                    reportError(context, &raw const tryCatch);
                    return false;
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
                reportError(context, &raw const tryCatch);
                return false;
            }
            let mut property = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &Object::Get_Local_Context_Local_Value(Local_Object::op_arrow(&raw const object), context, name),
                &raw mut property,
            ) {
                reportError(context, &raw const tryCatch);
                return false;
            }
            if Value::IsUndefined(Local_Value::op_arrow(&raw const property))
                || Value::IsFunction(Local_Value::op_arrow(&raw const property))
                || Value::IsSymbol(Local_Value::op_arrow(&raw const property))
            {
                continue;
            }
            if !CustomPreviewBudget::takeCharacters(
                budget,
                String_::Length(Local_String_::op_arrow(&raw const propertyName)) as usize,
            ) {
                {
                    rt::temp!(t_7, String16);
                    String16::ctor_i8_ptr(t_7.p(), c"JSONML is too large".as_ptr());
                    reportError_String16_ref(context, &raw const tryCatch, t_7.live());
                }
                return false;
            }
            let mut protocolProperty = unique_ptr_Value::new_default_delete_Value_0();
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
        unique_ptr_Value::op_assign_DictionaryValue_4b2e(result, &raw mut dict);
        return true;
    }
    {
        rt::temp!(t_9, String16);
        String16::ctor_i8_ptr(t_9.p(), c"Cannot serialize value in JSONML".as_ptr());
        reportError_String16_ref(context, &raw const tryCatch, t_9.live());
    }
    false
}

pub unsafe fn substituteObjectTags(
    sessionId: i32,
    groupName: *const String16,
    context: Local_Context,
    jsonML: Local_Array,
    maxDepth: i32,
    budget: *mut CustomPreviewBudget,
    result: *mut unique_ptr_ListValue,
) -> bool {
    unique_ptr_ListValue::op_assign(result, &mut rt::scoped(ListValue::create()).0);
    if Array::Length(Local_Array::op_arrow(&raw const jsonML)) == 0 {
        return true;
    }
    let isolate = Isolate::GetCurrent();
    let _handleScope = rt::scoped(HandleScope::new(isolate));
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    if maxDepth <= 0 {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"Too deep hierarchy of inlined custom previews".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_1.live());
        }
        return false;
    }
    let mut firstValue = Local_Value::new();
    if !MaybeLocal_Value::ToLocal_Value(
        &Object::Get(Local_Array::op_arrow(&raw const jsonML) as *mut Object, context, 0),
        &raw mut firstValue,
    ) {
        reportError(context, &raw const tryCatch);
        return false;
    }
    if Value::IsProxy(Local_Value::op_arrow(&raw const firstValue)) {
        {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"Proxy values are not allowed in JSONML".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_2.live());
        }
        return false;
    }
    if !Value::IsString(Local_Value::op_arrow(&raw const firstValue)) {
        {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), c"tag name must be a string".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_3.live());
        }
        return false;
    }
    let objectLiteral: Local_String_ = {
        rt::temp!(t_4, String16);
        String16::ctor_i8_ptr(t_4.p(), c"object".as_ptr());
        toV8String(isolate, t_4.live())
    };
    if String_::StringEquals(Local_String_::op_arrow(&firstValue.As_String_()), objectLiteral) {
        if Array::Length(Local_Array::op_arrow(&raw const jsonML)) != 2 {
            {
                rt::temp!(t_5, String16);
                String16::ctor_i8_ptr(t_5.p(), c"object tag should have 2 elements".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_5.live());
            }
            return false;
        }
        if !CustomPreviewBudget::takeValues(budget, 1) {
            {
                rt::temp!(t_6, String16);
                String16::ctor_i8_ptr(t_6.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_6.live());
            }
            return false;
        }
        let mut attributesValue = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get(Local_Array::op_arrow(&raw const jsonML) as *mut Object, context, 1),
            &raw mut attributesValue,
        ) {
            reportError(context, &raw const tryCatch);
            return false;
        }
        if !Value::IsObject(Local_Value::op_arrow(&raw const attributesValue)) {
            {
                rt::temp!(t_7, String16);
                String16::ctor_i8_ptr(t_7.p(), c"attributes should be an Object".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_7.live());
            }
            return false;
        }
        if Value::IsProxy(Local_Value::op_arrow(&raw const attributesValue)) {
            {
                rt::temp!(t_8, String16);
                String16::ctor_i8_ptr(t_8.p(), c"Proxy values are not allowed in JSONML".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_8.live());
            }
            return false;
        }
        let attributes: Local_Object = attributesValue.As_Object();
        let mut originValue = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const attributes),
                context,
                Local_Value::new_String_(objectLiteral),
            ),
            &raw mut originValue,
        ) {
            reportError(context, &raw const tryCatch);
            return false;
        }
        if Value::IsUndefined(Local_Value::op_arrow(&raw const originValue)) {
            {
                rt::temp!(t_9, String16);
                String16::ctor_i8_ptr(t_9.p(), c"obligatory attribute \"object\" isn't specified".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_9.live());
            }
            return false;
        }
        if Value::IsString(Local_Value::op_arrow(&raw const originValue))
            && !CustomPreviewBudget::takeCharacters(
                budget,
                String_::Length(Local_String_::op_arrow(&originValue.As_String_())) as usize,
            )
        {
            {
                rt::temp!(t_10, String16);
                String16::ctor_i8_ptr(t_10.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_10.live());
            }
            return false;
        }
        let mut configValue = Local_Value::new();
        if {
            rt::temp!(t_11, String16);
            !MaybeLocal_Value::ToLocal_Value(
                &Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const attributes),
                    context,
                    Local_Value::new_String_(toV8String(isolate, {
                        String16::ctor_i8_ptr(t_11.p(), c"config".as_ptr());
                        t_11.live()
                    })),
                ),
                &raw mut configValue,
            )
        } {
            reportError(context, &raw const tryCatch);
            return false;
        }
        let inspector = GetInspector(isolate) as *mut V8InspectorImpl;
        let mut inspectedContext =
            V8InspectorImpl::getContext(inspector, InspectedContext::contextId_Local_Context(context));
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        if !inspectedContext.to_bool() {
            {
                rt::temp!(t_12, String16);
                String16::ctor_i8_ptr(t_12.p(), c"cannot find context with specified id".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_12.live());
            }
            return false;
        }
        let mut injectedScript = InspectedContext::getInjectedScript(inspectedContext.op_arrow(), sessionId);
        let _injectedScript = rt::guard(&raw mut injectedScript);
        if !injectedScript.to_bool() {
            {
                rt::temp!(t_13, String16);
                String16::ctor_i8_ptr(t_13.p(), c"cannot find context with specified id".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_13.live());
            }
            return false;
        }
        let mut wrapper = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
        let _wrapper = rt::guard(&raw mut wrapper);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_15, WrapOptions);
            rt::temp!(t_14, WrapOptions);
            InjectedScript::wrapObject_MaybeLocal_Value(
                &raw mut response,
                injectedScript.op_arrow(),
                originValue,
                groupName,
                {
                    WrapOptions::ctor(t_14.p(), {
                        *t_15.p() = WrapOptions {
                            mode: wrap_mode::kIdOnly,
                            serializationOptions: WrapSerializationOptions {
                                maxDepth: kMaxInt,
                                additionalParameters: Global_Object::new(),
                            },
                        };
                        t_15.live()
                    });
                    t_14.live()
                },
                MaybeLocal_Value::new_Value(configValue),
                maxDepth.wrapping_sub(1),
                budget,
                &raw mut wrapper,
            );
        }
        let _response = rt::guard(&raw mut response);
        // Wrapping the object runs the (nested) custom formatters, which might
        // terminate execution. Don't call into V8 anymore in that case, since the
        // next V8 API call would clear the pending termination exception.
        if Isolate::IsExecutionTerminating(isolate) {
            return false;
        }
        if (*budget).exhausted {
            if !DispatchResponse::IsSuccess(&raw const response) {
                {
                    rt::temp!(t_16, String16);
                    String16::ctor_i8_ptr(t_16.p(), c"JSONML is too large".as_ptr());
                    reportError_String16_ref(context, &raw const tryCatch, t_16.live());
                }
            }
            return false;
        }
        if !DispatchResponse::IsSuccess(&raw const response) || !wrapper.to_bool() {
            {
                rt::temp!(t_17, String16);
                String16::ctor_i8_ptr(t_17.p(), c"cannot wrap value".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_17.live());
            }
            return false;
        }
        let mut cbor = rt::room!(vector_u8);
        Serializable::Serialize(&raw mut cbor, wrapper.op_arrow() as *const Serializable);
        let _cbor = rt::guard(&raw mut cbor);
        let mut protocolWrapper = crate::gen_::src::inspector::protocol::Protocol::Value::parseBinary(
            vector_u8::data(&raw mut cbor),
            vector_u8::size(&raw const cbor),
        );
        let _protocolWrapper = rt::guard(&raw mut protocolWrapper);
        if !protocolWrapper.to_bool() {
            {
                rt::temp!(t_18, String16);
                String16::ctor_i8_ptr(t_18.p(), c"cannot wrap value".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_18.live());
            }
            return false;
        }
        ListValue::pushValue(
            (*result).op_arrow(),
            unique_ptr_Value::new_StringValue_809c(&mut rt::scoped(StringValue::create(c"object".as_ptr())).0),
        );
        ListValue::pushValue((*result).op_arrow(), unique_ptr_Value::new(&raw mut protocolWrapper));
    } else {
        // Take all the child elements from the budget upfront, so that we fail
        // early (before converting any of them) if they don't fit.
        let length = Array::Length(Local_Array::op_arrow(&raw const jsonML));
        let childCount: u32 = if length > 0 { length.wrapping_sub(1) } else { 0 };
        if !CustomPreviewBudget::takeValues(budget, childCount)
            || !CustomPreviewBudget::takeCharacters(
                budget,
                String_::Length(Local_String_::op_arrow(&firstValue.As_String_())) as usize,
            )
        {
            {
                rt::temp!(t_19, String16);
                String16::ctor_i8_ptr(t_19.p(), c"JSONML is too large".as_ptr());
                reportError_String16_ref(context, &raw const tryCatch, t_19.live());
            }
            return false;
        }
        {
            rt::temp!(t_20, String16);
            rt::temp!(t_21, unique_ptr_StringValue);
            ListValue::pushValue(
                (*result).op_arrow(),
                unique_ptr_Value::new_StringValue_809c({
                    toProtocolString(t_20.p(), isolate, firstValue.As_String_());
                    *t_21.p() = StringValue::create_String16_ref(t_20.live());
                    t_21.live()
                }),
            );
        }
        for i in 1..length {
            let _loopScope = rt::scoped(HandleScope::new(isolate));
            let mut value = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &Object::Get(Local_Array::op_arrow(&raw const jsonML) as *mut Object, context, i),
                &raw mut value,
            ) {
                reportError(context, &raw const tryCatch);
                return false;
            }
            if Value::IsProxy(Local_Value::op_arrow(&raw const value)) {
                {
                    rt::temp!(t_22, String16);
                    String16::ctor_i8_ptr(t_22.p(), c"Proxy values are not allowed in JSONML".as_ptr());
                    reportError_String16_ref(context, &raw const tryCatch, t_22.live());
                }
                return false;
            }
            if Value::IsArray(Local_Value::op_arrow(&raw const value)) {
                let mut childList = unique_ptr_ListValue::new_default_delete_ListValue_0();
                let _childList = rt::guard(&raw mut childList);
                if Array::Length(Local_Array::op_arrow(&value.As_Array())) > 0 {
                    if !substituteObjectTags(
                        sessionId,
                        groupName,
                        context,
                        value.As_Array(),
                        maxDepth.wrapping_sub(1),
                        budget,
                        &raw mut childList,
                    ) {
                        return false;
                    }
                } else {
                    unique_ptr_ListValue::op_assign(&raw mut childList, &mut rt::scoped(ListValue::create()).0);
                }
                ListValue::pushValue((*result).op_arrow(), unique_ptr_Value::new_ListValue_06af(&raw mut childList));
            } else {
                let mut protocolElement = unique_ptr_Value::new_default_delete_Value_0();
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

pub unsafe fn bodyCallback(info: *const FunctionCallbackInfo_Value) {
    let isolate = Isolate::GetCurrent();
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    let context = Isolate::GetCurrentContext(isolate);
    let mut microtasksScope = rt::room!(MicrotasksScope);
    MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
    let _microtasksScope = rt::guard(&raw mut microtasksScope);
    let bodyConfig: Local_Object = FunctionCallbackInfo_Value::DataV2(info).As_Value().As_Object();
    let mut objectValue = Local_Value::new();
    if {
        rt::temp!(t_1, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const bodyConfig),
                context,
                Local_Value::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_1.p(), c"object".as_ptr());
                    t_1.live()
                })),
            ),
            &raw mut objectValue,
        )
    } {
        reportError(context, &raw const tryCatch);
        return;
    }
    if !Value::IsObject(Local_Value::op_arrow(&raw const objectValue)) {
        {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"object should be an Object".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_2.live());
        }
        return;
    }
    let object: Local_Object = objectValue.As_Object();
    let mut formatterValue = Local_Value::new();
    if {
        rt::temp!(t_3, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const bodyConfig),
                context,
                Local_Value::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_3.p(), c"formatter".as_ptr());
                    t_3.live()
                })),
            ),
            &raw mut formatterValue,
        )
    } {
        reportError(context, &raw const tryCatch);
        return;
    }
    if !Value::IsObject(Local_Value::op_arrow(&raw const formatterValue)) {
        {
            rt::temp!(t_4, String16);
            String16::ctor_i8_ptr(t_4.p(), c"formatter should be an Object".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_4.live());
        }
        return;
    }
    let formatter: Local_Object = formatterValue.As_Object();
    let mut bodyValue = Local_Value::new();
    if {
        rt::temp!(t_5, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const formatter),
                context,
                Local_Value::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_5.p(), c"body".as_ptr());
                    t_5.live()
                })),
            ),
            &raw mut bodyValue,
        )
    } {
        reportError(context, &raw const tryCatch);
        return;
    }
    if !Value::IsFunction(Local_Value::op_arrow(&raw const bodyValue)) {
        {
            rt::temp!(t_6, String16);
            String16::ctor_i8_ptr(t_6.p(), c"body should be a Function".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_6.live());
        }
        return;
    }
    let bodyFunction: Local_Function = bodyValue.As_Function();
    let mut configValue = Local_Value::new();
    if {
        rt::temp!(t_7, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const bodyConfig),
                context,
                Local_Value::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_7.p(), c"config".as_ptr());
                    t_7.live()
                })),
            ),
            &raw mut configValue,
        )
    } {
        reportError(context, &raw const tryCatch);
        return;
    }
    let mut sessionIdValue = Local_Value::new();
    if {
        rt::temp!(t_8, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const bodyConfig),
                context,
                Local_Value::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_8.p(), c"sessionId".as_ptr());
                    t_8.live()
                })),
            ),
            &raw mut sessionIdValue,
        )
    } {
        reportError(context, &raw const tryCatch);
        return;
    }
    if !Value::IsInt32(Local_Value::op_arrow(&raw const sessionIdValue)) {
        {
            rt::temp!(t_9, String16);
            String16::ctor_i8_ptr(t_9.p(), c"sessionId should be an Int32".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_9.live());
        }
        return;
    }
    let mut groupNameValue = Local_Value::new();
    if {
        rt::temp!(t_10, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const bodyConfig),
                context,
                Local_Value::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_10.p(), c"groupName".as_ptr());
                    t_10.live()
                })),
            ),
            &raw mut groupNameValue,
        )
    } {
        reportError(context, &raw const tryCatch);
        return;
    }
    if !Value::IsString(Local_Value::op_arrow(&raw const groupNameValue)) {
        {
            rt::temp!(t_11, String16);
            String16::ctor_i8_ptr(t_11.p(), c"groupName should be a string".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_11.live());
        }
        return;
    }
    let mut formattedValue = Local_Value::new();
    let mut args: [Local_Value; 2] = [Local_Value::new_Object(object), configValue];
    if !MaybeLocal_Value::ToLocal_Value(
        &Function::Call(
            Local_Function::op_arrow(&raw const bodyFunction),
            context,
            Local_Value::new_Object(formatter),
            2,
            &raw mut args as *mut Local_Value,
        ),
        &raw mut formattedValue,
    ) {
        reportError(context, &raw const tryCatch);
        return;
    }
    if Value::IsNull(Local_Value::op_arrow(&raw const formattedValue)) {
        ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), formattedValue);
        return;
    }
    if !Value::IsArray(Local_Value::op_arrow(&raw const formattedValue)) {
        {
            rt::temp!(t_12, String16);
            String16::ctor_i8_ptr(t_12.p(), c"body should return an Array".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_12.live());
        }
        return;
    }
    let jsonML: Local_Array = formattedValue.As_Array();
    let mut protocolJsonML = unique_ptr_ListValue::new_default_delete_ListValue_0();
    let _protocolJsonML = rt::guard(&raw mut protocolJsonML);
    let mut budget = CustomPreviewBudget::new();
    let budgetBefore = budget.characters;
    if {
        rt::temp!(t_13, String16);
        !substituteObjectTags(
            Int32::Value(Local_Int32::op_arrow(&sessionIdValue.As_Int32())),
            {
                toProtocolString(t_13.p(), isolate, groupNameValue.As_String_());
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
    let mut json = vector_u8::new();
    let _json = rt::guard(&raw mut json);
    {
        rt::temp!(t_14, vector_u8);
        Serializable::Serialize(t_14.p(), &raw const (*protocolJsonML.op_arrow()).base.base);
        ConvertCBORToJSON_vector_u8_ptr(SpanFrom_vector_u8_void(t_14.live()), &raw mut json)
    };
    let charged: u32 = budgetBefore.wrapping_sub(budget.characters);
    if vector_u8::size(&raw const json) > charged as usize
        && !CustomPreviewBudget::takeCharacters(
            &raw mut budget,
            vector_u8::size(&raw const json).wrapping_sub(charged as usize),
        )
    {
        {
            rt::temp!(t_15, String16);
            String16::ctor_i8_ptr(t_15.p(), c"JSONML is too large".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_15.live());
        }
        return;
    }
    let mut detachedJsonML = Local_Value::new();
    let serialized = StringView::new_u8_ptr(vector_u8::data(&raw mut json), vector_u8::size(&raw const json));
    if StringView::length(&raw const serialized) >= String_::kMaxLength as usize
        || !MaybeLocal_Value::ToLocal_Value(
            &JSON::Parse(
                context,
                toV8String_StringView_ref(isolate, &raw const serialized),
                optional_ScriptOrigin::new(nullopt),
            ),
            &raw mut detachedJsonML,
        )
    {
        {
            rt::temp!(t_16, String16);
            String16::ctor_i8_ptr(t_16.p(), c"cannot serialize body".as_ptr());
            reportError_String16_ref(context, &raw const tryCatch, t_16.live());
        }
        return;
    }
    ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), detachedJsonML);
}

pub unsafe fn generateCustomPreview(
    injectedScript: *mut InjectedScript,
    groupName: *const String16,
    object: Local_Object,
    maybeConfig: MaybeLocal_Value,
    maxDepth: i32,
    mut budget: *mut CustomPreviewBudget,
    preview: *mut unique_ptr_CustomPreview,
) {
    let isolate = InspectedContext::isolate(InjectedScript::context(injectedScript));
    let sessionId = InjectedScript::sessionId(injectedScript);
    let wrappingContextId = InspectedContext::contextId(InjectedScript::context(injectedScript));
    let mut context = Local_Context::new();
    if !MaybeLocal_Context::ToLocal_Context(
        &Object::GetCreationContext_Isolate_ptr(Local_Object::op_arrow(&raw const object), isolate),
        &raw mut context,
    ) {
        return;
    }
    let mut contextScope = rt::room!(Context_Scope);
    Context_Scope::ctor(&raw mut contextScope, context);
    let _contextScope = rt::guard(&raw mut contextScope);
    let mut microtasksScope = rt::room!(MicrotasksScope);
    MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
    let _microtasksScope = rt::guard(&raw mut microtasksScope);
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    let mut suppress = rt::room!(Isolate_SuppressMicrotaskExecutionScope);
    Isolate_SuppressMicrotaskExecutionScope::ctor(&raw mut suppress, isolate, std::ptr::null_mut::<MicrotaskQueue>());
    let _suppress = rt::guard(&raw mut suppress);
    let mut configValue = Local_Value::new();
    if !MaybeLocal_Value::ToLocal_Value(&raw const maybeConfig, &raw mut configValue) {
        configValue = Local_Value::new_Primitive(Undefined(isolate));
    }
    let global = Context::Global(Local_Context::op_arrow(&raw const context));
    let mut formattersValue = Local_Value::new();
    if {
        rt::temp!(t_1, String16);
        !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const global),
                context,
                Local_Value::new_String_(toV8String(isolate, {
                    String16::ctor_i8_ptr(t_1.p(), c"devtoolsFormatters".as_ptr());
                    t_1.live()
                })),
            ),
            &raw mut formattersValue,
        )
    } {
        reportError(context, &raw const tryCatch);
        return;
    }
    if !Value::IsArray(Local_Value::op_arrow(&raw const formattersValue)) {
        return;
    }
    let formatters: Local_Array = formattersValue.As_Array();
    let headerLiteral: Local_String_ = {
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_2.p(), c"header".as_ptr());
        toV8String(isolate, t_2.live())
    };
    let hasBodyLiteral: Local_String_ = {
        rt::temp!(t_3, String16);
        String16::ctor_i8_ptr(t_3.p(), c"hasBody".as_ptr());
        toV8String(isolate, t_3.live())
    };
    let mut i: u32 = 0;
    while i < Array::Length(Local_Array::op_arrow(&raw const formatters)) {
        'next: {
            let mut formatterValue = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &Object::Get(Local_Array::op_arrow(&raw const formatters) as *mut Object, context, i),
                &raw mut formatterValue,
            ) {
                reportError(context, &raw const tryCatch);
                return;
            }
            if !Value::IsObject(Local_Value::op_arrow(&raw const formatterValue)) {
                {
                    rt::temp!(t_4, String16);
                    reportError_String16_ref(context, &raw const tryCatch, {
                        String16::ctor_i8_ptr(t_4.p(), c"formatter should be an Object".as_ptr());
                        t_4.live()
                    });
                }
                return;
            }
            let formatter: Local_Object = formatterValue.As_Object();
            let mut headerValue = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const formatter),
                    context,
                    Local_Value::new_String_(headerLiteral),
                ),
                &raw mut headerValue,
            ) {
                reportError(context, &raw const tryCatch);
                return;
            }
            if !Value::IsFunction(Local_Value::op_arrow(&raw const headerValue)) {
                {
                    rt::temp!(t_5, String16);
                    reportError_String16_ref(context, &raw const tryCatch, {
                        String16::ctor_i8_ptr(t_5.p(), c"header should be a Function".as_ptr());
                        t_5.live()
                    });
                }
                return;
            }
            let headerFunction: Local_Function = headerValue.As_Function();
            let mut formattedValue = Local_Value::new();
            let mut args: [Local_Value; 2] = [Local_Value::new_Object(object), configValue];
            if !MaybeLocal_Value::ToLocal_Value(
                &Function::Call(
                    Local_Function::op_arrow(&raw const headerFunction),
                    context,
                    Local_Value::new_Object(formatter),
                    2,
                    &raw mut args as *mut Local_Value,
                ),
                &raw mut formattedValue,
            ) {
                reportError(context, &raw const tryCatch);
                return;
            }
            if !Value::IsArray(Local_Value::op_arrow(&raw const formattedValue)) {
                break 'next;
            }
            let jsonML: Local_Array = formattedValue.As_Array();
            let mut hasBodyFunctionValue = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const formatter),
                    context,
                    Local_Value::new_String_(hasBodyLiteral),
                ),
                &raw mut hasBodyFunctionValue,
            ) {
                reportError(context, &raw const tryCatch);
                return;
            }
            if !Value::IsFunction(Local_Value::op_arrow(&raw const hasBodyFunctionValue)) {
                break 'next;
            }
            let hasBodyFunction: Local_Function = hasBodyFunctionValue.As_Function();
            let mut hasBodyValue = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &Function::Call(
                    Local_Function::op_arrow(&raw const hasBodyFunction),
                    context,
                    Local_Value::new_Object(formatter),
                    2,
                    &raw mut args as *mut Local_Value,
                ),
                &raw mut hasBodyValue,
            ) {
                reportError(context, &raw const tryCatch);
                return;
            }
            let hasBody = Boolean::Value(Local_Boolean::op_arrow(&Value::ToBoolean(
                Local_Value::op_arrow(&raw const hasBodyValue),
                isolate,
            )));
            let mut protocolJsonML = unique_ptr_ListValue::new_default_delete_ListValue_0();
            let _protocolJsonML = rt::guard(&raw mut protocolJsonML);
            let mut defaultBudget = CustomPreviewBudget::new();
            if budget.is_null() {
                budget = &raw mut defaultBudget;
            }
            let budgetBefore = (*budget).characters;
            if !substituteObjectTags(sessionId, groupName, context, jsonML, maxDepth, budget, &raw mut protocolJsonML) {
                return;
            }
            let mut json = vector_u8::new();
            let _json = rt::guard(&raw mut json);
            {
                rt::temp!(t_6, vector_u8);
                Serializable::Serialize(t_6.p(), &raw const (*protocolJsonML.op_arrow()).base.base);
                ConvertCBORToJSON_vector_u8_ptr(SpanFrom_vector_u8_void(t_6.live()), &raw mut json)
            };
            let charged: u32 = budgetBefore.wrapping_sub((*budget).characters);
            if vector_u8::size(&raw const json) > charged as usize
                && !CustomPreviewBudget::takeCharacters(
                    budget,
                    vector_u8::size(&raw const json).wrapping_sub(charged as usize),
                )
            {
                {
                    rt::temp!(t_7, String16);
                    reportError_String16_ref(context, &raw const tryCatch, {
                        String16::ctor_i8_ptr(t_7.p(), c"JSONML is too large".as_ptr());
                        t_7.live()
                    });
                }
                return;
            }
            let serialized = StringView::new_u8_ptr(vector_u8::data(&raw mut json), vector_u8::size(&raw const json));
            if StringView::length(&raw const serialized) >= String_::kMaxLength as usize {
                (*budget).exhausted = true;
                {
                    rt::temp!(t_8, String16);
                    reportError_String16_ref(context, &raw const tryCatch, {
                        String16::ctor_i8_ptr(t_8.p(), c"cannot serialize header".as_ptr());
                        t_8.live()
                    });
                }
                return;
            }
            let mut header = rt::room!(String16);
            toString16(&raw mut header, &raw const serialized);
            let _header = rt::guard(&raw mut header);
            let mut bodyFunction = Local_Function::new();
            if hasBody {
                let bodyConfig = Object::New(isolate);
                if {
                    rt::temp!(t_9, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local_Object::op_arrow(&raw const bodyConfig),
                        context,
                        Local_Name::new_String_(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_9.p(), c"sessionId".as_ptr());
                            t_9.live()
                        })),
                        Local_Value::new_Integer(Integer::New(isolate, sessionId)),
                    )
                    .IsNothing()
                } {
                    reportError(context, &raw const tryCatch);
                    return;
                }
                if {
                    rt::temp!(t_10, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local_Object::op_arrow(&raw const bodyConfig),
                        context,
                        Local_Name::new_String_(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_10.p(), c"formatter".as_ptr());
                            t_10.live()
                        })),
                        Local_Value::new_Object(formatter),
                    )
                    .IsNothing()
                } {
                    reportError(context, &raw const tryCatch);
                    return;
                }
                if {
                    rt::temp!(t_11, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local_Object::op_arrow(&raw const bodyConfig),
                        context,
                        Local_Name::new_String_(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_11.p(), c"groupName".as_ptr());
                            t_11.live()
                        })),
                        Local_Value::new_String_(toV8String(isolate, groupName)),
                    )
                    .IsNothing()
                } {
                    reportError(context, &raw const tryCatch);
                    return;
                }
                if {
                    rt::temp!(t_12, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local_Object::op_arrow(&raw const bodyConfig),
                        context,
                        Local_Name::new_String_(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_12.p(), c"config".as_ptr());
                            t_12.live()
                        })),
                        configValue,
                    )
                    .IsNothing()
                } {
                    reportError(context, &raw const tryCatch);
                    return;
                }
                if {
                    rt::temp!(t_13, String16);
                    Object::CreateDataProperty_Local_Name(
                        Local_Object::op_arrow(&raw const bodyConfig),
                        context,
                        Local_Name::new_String_(toV8String(isolate, {
                            String16::ctor_i8_ptr(t_13.p(), c"object".as_ptr());
                            t_13.live()
                        })),
                        Local_Value::new_Object(object),
                    )
                    .IsNothing()
                } {
                    reportError(context, &raw const tryCatch);
                    return;
                }
                if !MaybeLocal_Function::ToLocal_Function(
                    &Function::New(
                        context,
                        Some(bodyCallback),
                        Local_Data::new_Object(bodyConfig),
                        0,
                        constructor_behavior::kAllow,
                        side_effect_type::kHasSideEffect,
                    ),
                    &raw mut bodyFunction,
                ) {
                    reportError(context, &raw const tryCatch);
                    return;
                }
            }
            unique_ptr_CustomPreview::op_assign(
                preview,
                &mut rt::scoped(CustomPreview_CustomPreviewBuilder_2::build(
                    CustomPreview_CustomPreviewBuilder_0::setHeader(
                        &mut rt::scoped(CustomPreview::create()).0,
                        &raw const header,
                    ),
                ))
                .0,
            );
            if !bodyFunction.base.base.IsEmpty() {
                let inspector = GetInspector(isolate) as *mut V8InspectorImpl;
                let mut inspectedContext = V8InspectorImpl::getContext(inspector, wrappingContextId);
                let _inspectedContext = rt::guard(&raw mut inspectedContext);
                if !inspectedContext.to_bool() {
                    {
                        rt::temp!(t_14, String16);
                        reportError_String16_ref(context, &raw const tryCatch, {
                            String16::ctor_i8_ptr(t_14.p(), c"cannot find context with specified id".as_ptr());
                            t_14.live()
                        });
                    }
                    return;
                }
                let mut script = InspectedContext::getInjectedScript(inspectedContext.op_arrow(), sessionId);
                let _script = rt::guard(&raw mut script);
                if !script.to_bool() {
                    {
                        rt::temp!(t_15, String16);
                        reportError_String16_ref(context, &raw const tryCatch, {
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
                            Local_Value::new_Function(bodyFunction),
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

// Limits the total size of the JSONML that custom formatters can produce for a
// single preview (including nested ["object", {...}] tags).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewBudget {
    // The remaining number of array elements and object properties.
    pub values: u32,
    // The remaining number of characters in strings and property names.
    pub characters: u32,
    pub exhausted: bool,
}

impl CustomPreviewBudget {
    #[inline]
    pub unsafe fn new() -> Self { Self { values: 100_000, characters: kMaxArrayLength, exhausted: false } }

    // Charges array elements or object properties against the remaining
    // custom-preview budget. When |count| exceeds the remaining budget, clamps
    // |values| to 0, sets |exhausted = true|, and returns false.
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

    // Charges UTF-16 code units against the remaining custom-preview budget.
    // When |count| exceeds the remaining budget, clamps |characters| to 0,
    // sets |exhausted = true|, and returns false.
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
