// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/custom-preview.cc, src/inspector/custom-preview.h

use crate::gen_::src::inspector::protocol::Protocol;
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{CustomPreview, CustomPreviewBuilder, RemoteObject};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_inspector::StringView;
use crate::include::v8_isolate::{Isolate, SuppressMicrotaskExecutionScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::Message;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, Number, String, undefined};
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_value::Value;
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalScriptOrigin};
use crate::lib::span::span;
use crate::lib::vector::vector;
use crate::src::common::globals::MAX_INT;
use crate::src::debug::debug_interface::get_inspector;
use crate::src::inspector::injected_script::InjectedScript;
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{to_protocol_string, to_string16, to_v8_string, to_v8_string_string_view};
use crate::src::inspector::v8_console_message::{ConsoleAPIType, V8ConsoleMessage, V8ConsoleMessageStorage};
use crate::src::inspector::v8_debugger::{WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::inspector::value_mirror::MAX_ARRAY_LENGTH;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::json::convert_cbor_to_json;
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::span_from_vector;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_inspector::V8InspectorClient;

pub const MAX_CUSTOM_PREVIEW_DEPTH: i32 = 20;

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
    pub unsafe fn new() -> Self { Self { values: 100_000, characters: MAX_ARRAY_LENGTH, exhausted: false } }

    /// Charges array elements or object properties against the remaining
    /// custom-preview budget. When |count| exceeds the remaining budget, clamps
    /// |values| to 0, sets |exhausted = true|, and returns false.
    #[inline]
    pub unsafe fn take_values(this: *mut Self, count: u32) -> bool {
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
    pub unsafe fn take_characters(this: *mut Self, count: usize) -> bool {
        if count > (*this).characters as usize {
            (*this).characters = 0;
            (*this).exhausted = true;
            return false;
        }
        (*this).characters = (*this).characters.wrapping_sub(count as u32);
        true
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn report_error(context: Local<Context>, try_catch: *const TryCatch) {
    let isolate = Isolate::get_current();
    // Reporting the error calls into V8, which would clear a pending termination
    // exception, so don't report anything when execution is terminating.
    if Isolate::is_execution_terminating(isolate) {
        return;
    }
    let inspector = get_inspector(isolate) as *mut V8InspectorImpl;
    let context_id = InspectedContext::context_id_with_context(context);
    let group_id = V8InspectorImpl::context_group_id_i32(inspector, context_id);
    if group_id == 0 {
        return;
    }
    let mut message: Local<String> = {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"<no message available>".as_ptr());
        to_v8_string(isolate, t.live())
    };
    if !TryCatch::message(try_catch).base.base.is_empty() {
        message = Message::get(Local::<Message>::arrow(&TryCatch::message(try_catch)));
    }
    let prefix: Local<String> = {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"Custom Formatter Failed: ".as_ptr());
        to_v8_string(isolate, t.live())
    };
    message = String::concat(isolate, prefix, message);
    if message.base.base.is_empty() {
        // String::concat() returns an empty handle if the resulting string would
        // exceed v8::String::MAX_LENGTH, so leave out the actual message then.
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"<message too long>".as_ptr());
            message = String::concat(isolate, prefix, to_v8_string(isolate, t.live()));
        }
    }
    rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(isolate));
    LocalVector::<Value>::push_back(&raw mut arguments, Local::<Value>::from_local(message));
    rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = V8ConsoleMessage::create_for_console_api(context, context_id, group_id, inspector, V8InspectorClient::dyn_current_time_ms(V8InspectorImpl::client(inspector)), ConsoleAPIType::Error, span::<Local<Value>, *const Local<Value>>::from_r_value(&raw mut arguments), &mut rt::scoped(String16::new()).0, unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())));
    if V8InspectorImpl::context_group_id_i32(inspector, context_id) == 0 {
        return;
    }
    V8ConsoleMessageStorage::add_message(
        V8InspectorImpl::ensure_console_message_storage(inspector, group_id),
        unique_ptr::<V8ConsoleMessage, default_delete<V8ConsoleMessage>>::new_move(&raw mut console_message),
    );
}

pub unsafe fn report_error_with_message(context: Local<Context>, try_catch: *const TryCatch, message: *const String16) {
    let isolate = Isolate::get_current();
    if Isolate::is_execution_terminating(isolate) {
        return;
    }
    Isolate::throw_exception(isolate, Local::<Value>::from_local(to_v8_string(isolate, message)));
    report_error(context, try_catch);
}

pub unsafe fn json_ml_value_to_protocol_value(
    session_id: i32,
    group_name: *const String16,
    context: Local<Context>,
    value: Local<Value>,
    max_depth: i32,
    budget: *mut CustomPreviewBudget,
    result: *mut unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
) -> bool {
    let isolate = Isolate::get_current();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate));
    if Value::is_proxy(Local::<Value>::arrow(&raw const value)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"Proxy values are not allowed in JSONML".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return false;
    }
    if Value::is_null(Local::<Value>::arrow(&raw const value))
        || Value::is_undefined(Local::<Value>::arrow(&raw const value))
        || Value::is_function(Local::<Value>::arrow(&raw const value))
        || Value::is_symbol(Local::<Value>::arrow(&raw const value))
    {
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign_move::<(), (), ()>(
            result,
            &mut rt::scoped(Protocol::Value::null()).0,
        );
        return true;
    }
    if Value::is_boolean(Local::<Value>::arrow(&raw const value)) {
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
            FundamentalValue,
            default_delete<FundamentalValue>,
        >(
            result,
            &mut rt::scoped(FundamentalValue::create(Boolean::value(Local::<Boolean>::arrow(&value.as_boolean())))).0,
        );
        return true;
    }
    if Value::is_number(Local::<Value>::arrow(&raw const value)) {
        let double_value = Number::value(Local::<Number>::arrow(&value.as_number()));
        if double_value == 0.0 {
            unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
                FundamentalValue,
                default_delete<FundamentalValue>,
            >(result, &mut rt::scoped(FundamentalValue::create_i32(0)).0);
            return true;
        }
        if !isfinite_f64(double_value) {
            unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign_move::<(), (), ()>(
                result,
                &mut rt::scoped(Protocol::Value::null()).0,
            );
            return true;
        }
        if double_value >= i32::MIN as f64 && double_value <= i32::MAX as f64 {
            let int_value: i32 = rt::f64_to_i32(double_value);
            if int_value as f64 == double_value {
                unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
                    FundamentalValue,
                    default_delete<FundamentalValue>,
                >(result, &mut rt::scoped(FundamentalValue::create_i32(int_value)).0);
                return true;
            }
        }
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
            FundamentalValue,
            default_delete<FundamentalValue>,
        >(result, &mut rt::scoped(FundamentalValue::create_f64(double_value)).0);
        return true;
    }
    if Value::is_string(Local::<Value>::arrow(&raw const value)) {
        let string = value.as_string();
        if !CustomPreviewBudget::take_characters(
            budget,
            String::length(Local::<String>::arrow(&raw const string)) as usize,
        ) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"JSONML is too large".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
            to_protocol_string(t.p(), isolate, string);
            *t_2.p() = StringValue::create(t.live());
            unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
                StringValue,
                default_delete<StringValue>,
            >(result, t_2.live());
        }
        return true;
    }
    if Value::is_array(Local::<Value>::arrow(&raw const value)) {
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, list_result = unique_ptr::<ListValue, default_delete<ListValue>>::new());
        if !substitute_object_tags(
            session_id,
            group_name,
            context,
            value.as_array(),
            max_depth,
            budget,
            &raw mut list_result,
        ) {
            return false;
        }
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<ListValue, default_delete<ListValue>>(
            result,
            &raw mut list_result,
        );
        return true;
    }
    if Value::is_object(Local::<Value>::arrow(&raw const value)) {
        if max_depth <= 0 {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"Too deep hierarchy of inlined custom previews".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        let object = value.as_();
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, dict = DictionaryValue::create());
        let mut property_names = Local::<Array>::new();
        if !MaybeLocal::<Array>::to_local(
            &Object::get_own_property_names(Local::<Object>::arrow(&raw const object), context),
            &raw mut property_names,
        ) {
            report_error(context, try_catch);
            return false;
        }
        let length = Array::length(Local::<Array>::arrow(&raw const property_names));
        if !CustomPreviewBudget::take_values(budget, length) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"JSONML is too large".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        for i in 0..length {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            let mut name = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get_u32(Local::<Array>::arrow(&raw const property_names) as *mut Object, context, i),
                &raw mut name,
            ) {
                report_error(context, try_catch);
                return false;
            }
            if Value::is_string(Local::<Value>::arrow(&raw const name)) {
                let has_real_named_property = Object::has_real_named_property(
                    Local::<Object>::arrow(&raw const object),
                    context,
                    Local::<Name>::from_local(name.as_string()),
                );
                if has_real_named_property.is_nothing() {
                    report_error(context, try_catch);
                    return false;
                }
                if !Maybe::<bool>::from_just(&raw const has_real_named_property) {
                    continue;
                }
            }
            let mut property_name = Local::<String>::new();
            if !MaybeLocal::<String>::to_local(
                &Value::to_string(Local::<Value>::arrow(&raw const name), context),
                &raw mut property_name,
            ) {
                report_error(context, try_catch);
                return false;
            }
            let mut property = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get(Local::<Object>::arrow(&raw const object), context, name),
                &raw mut property,
            ) {
                report_error(context, try_catch);
                return false;
            }
            if Value::is_undefined(Local::<Value>::arrow(&raw const property))
                || Value::is_function(Local::<Value>::arrow(&raw const property))
                || Value::is_symbol(Local::<Value>::arrow(&raw const property))
            {
                continue;
            }
            if !CustomPreviewBudget::take_characters(
                budget,
                String::length(Local::<String>::arrow(&raw const property_name)) as usize,
            ) {
                {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"JSONML is too large".as_ptr());
                    report_error_with_message(context, try_catch, t.live());
                }
                return false;
            }
            rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_property = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
            if !json_ml_value_to_protocol_value(
                session_id,
                group_name,
                context,
                property,
                max_depth - 1,
                budget,
                &raw mut protocol_property,
            ) {
                return false;
            }
            {
                rt::temp!(t, String16);
                DictionaryValue::set_value(
                    dict.arrow(),
                    {
                        to_protocol_string(t.p(), isolate, property_name);
                        t.live()
                    },
                    unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new_move(
                        &raw mut protocol_property,
                    ),
                );
            }
        }
        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::assign::<
            DictionaryValue,
            default_delete<DictionaryValue>,
        >(result, &raw mut dict);
        return true;
    }
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"Cannot serialize value in JSONML".as_ptr());
        report_error_with_message(context, try_catch, t.live());
    }
    false
}

pub unsafe fn substitute_object_tags(
    session_id: i32,
    group_name: *const String16,
    context: Local<Context>,
    json_ml: Local<Array>,
    max_depth: i32,
    budget: *mut CustomPreviewBudget,
    result: *mut unique_ptr<ListValue, default_delete<ListValue>>,
) -> bool {
    unique_ptr::<ListValue, default_delete<ListValue>>::assign_move::<(), (), ()>(
        result,
        &mut rt::scoped(ListValue::create()).0,
    );
    if Array::length(Local::<Array>::arrow(&raw const json_ml)) == 0 {
        return true;
    }
    let isolate = Isolate::get_current();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate));
    if max_depth <= 0 {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"Too deep hierarchy of inlined custom previews".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return false;
    }
    let mut first_value = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(
        &Object::get_u32(Local::<Array>::arrow(&raw const json_ml) as *mut Object, context, 0),
        &raw mut first_value,
    ) {
        report_error(context, try_catch);
        return false;
    }
    if Value::is_proxy(Local::<Value>::arrow(&raw const first_value)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"Proxy values are not allowed in JSONML".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return false;
    }
    if !Value::is_string(Local::<Value>::arrow(&raw const first_value)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"tag name must be a string".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return false;
    }
    let object_literal: Local<String> = {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"object".as_ptr());
        to_v8_string(isolate, t.live())
    };
    if String::string_equals(Local::<String>::arrow(&first_value.as_string()), object_literal) {
        if Array::length(Local::<Array>::arrow(&raw const json_ml)) != 2 {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"object tag should have 2 elements".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        if !CustomPreviewBudget::take_values(budget, 1) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"JSONML is too large".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        let mut attributes_value = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const json_ml) as *mut Object, context, 1),
            &raw mut attributes_value,
        ) {
            report_error(context, try_catch);
            return false;
        }
        if !Value::is_object(Local::<Value>::arrow(&raw const attributes_value)) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"attributes should be an Object".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        if Value::is_proxy(Local::<Value>::arrow(&raw const attributes_value)) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"Proxy values are not allowed in JSONML".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        let attributes = attributes_value.as_();
        let mut origin_value = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const attributes),
                context,
                Local::<Value>::from_local(object_literal),
            ),
            &raw mut origin_value,
        ) {
            report_error(context, try_catch);
            return false;
        }
        if Value::is_undefined(Local::<Value>::arrow(&raw const origin_value)) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"obligatory attribute \"object\" isn't specified".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        if Value::is_string(Local::<Value>::arrow(&raw const origin_value))
            && !CustomPreviewBudget::take_characters(
                budget,
                String::length(Local::<String>::arrow(&origin_value.as_string())) as usize,
            )
        {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"JSONML is too large".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        let mut config_value = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            !MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const attributes),
                    context,
                    Local::<Value>::from_local(to_v8_string(isolate, {
                        String16::construct_from_str(t.p(), c"config".as_ptr());
                        t.live()
                    })),
                ),
                &raw mut config_value,
            )
        } {
            report_error(context, try_catch);
            return false;
        }
        let inspector = get_inspector(isolate) as *mut V8InspectorImpl;
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context =
                V8InspectorImpl::get_context(inspector, InspectedContext::context_id_with_context(context))
        );
        if !inspected_context.to_bool() {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"cannot find context with specified id".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        rt::scoped!(
            shared_ptr<InjectedScript>,
            injected_script = InspectedContext::get_injected_script(inspected_context.arrow(), session_id)
        );
        if !injected_script.to_bool() {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"cannot find context with specified id".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapper = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            InjectedScript::wrap_object_value(
                response,
                injected_script.arrow(),
                origin_value,
                group_name,
                {
                    WrapOptions::construct_move(t_2.p(), {
                        *t.p() = WrapOptions {
                            mode: WrapMode::IdOnly,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::<Object>::new(),
                            },
                        };
                        t.live()
                    });
                    t_2.live()
                },
                MaybeLocal::<Value>::from_local(config_value),
                max_depth - 1,
                budget,
                &raw mut wrapper,
            );
        }
        let _response = rt::guard(response);
        // Wrapping the object runs the (nested) custom formatters, which might
        // terminate execution. Don't call into V8 anymore in that case, since the
        // next V8 API call would clear the pending termination exception.
        if Isolate::is_execution_terminating(isolate) {
            return false;
        }
        if (*budget).exhausted {
            if !DispatchResponse::is_success(response) {
                {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"JSONML is too large".as_ptr());
                    report_error_with_message(context, try_catch, t.live());
                }
            }
            return false;
        }
        if !DispatchResponse::is_success(response) || !wrapper.to_bool() {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"cannot wrap value".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        rt::object!(vector<u8, allocator<u8>>, cbor = Serializable::serialize(wrapper.arrow() as *const Serializable));
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_wrapper = Protocol::Value::parse_binary(vector::<u8, allocator<u8>>::data_mut(cbor), vector::<u8, allocator<u8>>::size(cbor)));
        if !protocol_wrapper.to_bool() {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"cannot wrap value".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        ListValue::push_value(
            (*result).arrow(),
            unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr::<
                unique_ptr<StringValue, default_delete<StringValue>>,
                StringValue,
            >(&mut rt::scoped(StringValue::create_str(c"object".as_ptr())).0),
        );
        ListValue::push_value(
            (*result).arrow(),
            unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new_move(&raw mut protocol_wrapper),
        );
    } else {
        // Take all the child elements from the budget upfront, so that we fail
        // early (before converting any of them) if they don't fit.
        let length = Array::length(Local::<Array>::arrow(&raw const json_ml));
        let child_count: u32 = if length > 0 { length - 1 } else { 0 };
        if !CustomPreviewBudget::take_values(budget, child_count)
            || !CustomPreviewBudget::take_characters(
                budget,
                String::length(Local::<String>::arrow(&first_value.as_string())) as usize,
            )
        {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"JSONML is too large".as_ptr());
                report_error_with_message(context, try_catch, t.live());
            }
            return false;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
            ListValue::push_value(
                (*result).arrow(),
                unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr::<
                    unique_ptr<StringValue, default_delete<StringValue>>,
                    StringValue,
                >({
                    to_protocol_string(t.p(), isolate, first_value.as_string());
                    *t_2.p() = StringValue::create(t.live());
                    t_2.live()
                }),
            );
        }
        for i in 1..length {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            let mut value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get_u32(Local::<Array>::arrow(&raw const json_ml) as *mut Object, context, i),
                &raw mut value,
            ) {
                report_error(context, try_catch);
                return false;
            }
            if Value::is_proxy(Local::<Value>::arrow(&raw const value)) {
                {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"Proxy values are not allowed in JSONML".as_ptr());
                    report_error_with_message(context, try_catch, t.live());
                }
                return false;
            }
            if Value::is_array(Local::<Value>::arrow(&raw const value)) {
                rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, child_list = unique_ptr::<ListValue, default_delete<ListValue>>::new());
                if Array::length(Local::<Array>::arrow(&value.as_array())) > 0 {
                    if !substitute_object_tags(
                        session_id,
                        group_name,
                        context,
                        value.as_array(),
                        max_depth - 1,
                        budget,
                        &raw mut child_list,
                    ) {
                        return false;
                    }
                } else {
                    unique_ptr::<ListValue, default_delete<ListValue>>::assign_move::<(), (), ()>(
                        &raw mut child_list,
                        &mut rt::scoped(ListValue::create()).0,
                    );
                }
                ListValue::push_value(
                    (*result).arrow(),
                    unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr::<
                        unique_ptr<ListValue, default_delete<ListValue>>,
                        ListValue,
                    >(&raw mut child_list),
                );
            } else {
                rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_element = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
                if !json_ml_value_to_protocol_value(
                    session_id,
                    group_name,
                    context,
                    value,
                    max_depth - 1,
                    budget,
                    &raw mut protocol_element,
                ) {
                    return false;
                }
                ListValue::push_value(
                    (*result).arrow(),
                    unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new_move(&raw mut protocol_element),
                );
            }
        }
    }
    true
}

pub unsafe fn body_callback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let context = Isolate::get_current_context(isolate);
    rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
    let body_config = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_();
    let mut object_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const body_config),
                context,
                Local::<Value>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"object".as_ptr());
                    t.live()
                })),
            ),
            &raw mut object_value,
        )
    } {
        report_error(context, try_catch);
        return;
    }
    if !Value::is_object(Local::<Value>::arrow(&raw const object_value)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"object should be an Object".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return;
    }
    let object = object_value.as_();
    let mut formatter_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const body_config),
                context,
                Local::<Value>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"formatter".as_ptr());
                    t.live()
                })),
            ),
            &raw mut formatter_value,
        )
    } {
        report_error(context, try_catch);
        return;
    }
    if !Value::is_object(Local::<Value>::arrow(&raw const formatter_value)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"formatter should be an Object".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return;
    }
    let formatter = formatter_value.as_();
    let mut body_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const formatter),
                context,
                Local::<Value>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"body".as_ptr());
                    t.live()
                })),
            ),
            &raw mut body_value,
        )
    } {
        report_error(context, try_catch);
        return;
    }
    if !Value::is_function(Local::<Value>::arrow(&raw const body_value)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"body should be a Function".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return;
    }
    let body_function = body_value.as_function();
    let mut config_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const body_config),
                context,
                Local::<Value>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"config".as_ptr());
                    t.live()
                })),
            ),
            &raw mut config_value,
        )
    } {
        report_error(context, try_catch);
        return;
    }
    let mut session_id_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const body_config),
                context,
                Local::<Value>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"sessionId".as_ptr());
                    t.live()
                })),
            ),
            &raw mut session_id_value,
        )
    } {
        report_error(context, try_catch);
        return;
    }
    if !Value::is_int32(Local::<Value>::arrow(&raw const session_id_value)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"sessionId should be an Int32".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return;
    }
    let mut group_name_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const body_config),
                context,
                Local::<Value>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"groupName".as_ptr());
                    t.live()
                })),
            ),
            &raw mut group_name_value,
        )
    } {
        report_error(context, try_catch);
        return;
    }
    if !Value::is_string(Local::<Value>::arrow(&raw const group_name_value)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"groupName should be a string".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return;
    }
    let mut formatted_value = Local::<Value>::new();
    let mut args: [Local<Value>; 2] = [Local::<Value>::from_local_object(object), config_value];
    if !MaybeLocal::<Value>::to_local(
        &Function::call(
            Local::<Function>::arrow(&raw const body_function),
            context,
            Local::<Value>::from_local_object(formatter),
            2,
            &raw mut args as *mut Local<Value>,
        ),
        &raw mut formatted_value,
    ) {
        report_error(context, try_catch);
        return;
    }
    if Value::is_null(Local::<Value>::arrow(&raw const formatted_value)) {
        ReturnValue::<Value>::set_local::<Value>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            formatted_value,
        );
        return;
    }
    if !Value::is_array(Local::<Value>::arrow(&raw const formatted_value)) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"body should return an Array".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return;
    }
    let json_ml = formatted_value.as_array();
    rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, protocol_json_ml = unique_ptr::<ListValue, default_delete<ListValue>>::new());
    let mut budget = CustomPreviewBudget::new();
    let budget_before = budget.characters;
    if {
        rt::temp!(t, String16);
        !substitute_object_tags(
            Int32::value(Local::<Int32>::arrow(&session_id_value.as_int32())),
            {
                to_protocol_string(t.p(), isolate, group_name_value.as_string());
                t.live()
            },
            context,
            json_ml,
            MAX_CUSTOM_PREVIEW_DEPTH,
            &raw mut budget,
            &raw mut protocol_json_ml,
        )
    } {
        return;
    }
    rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::new());
    {
        rt::temp!(t, vector<u8, allocator<u8>>);
        Serializable::serialize(t.p(), &raw const (*protocol_json_ml.arrow()).base.base);
        convert_cbor_to_json(span_from_vector::<u8>(t.live()), &raw mut json);
    }
    let charged = budget_before.wrapping_sub(budget.characters);
    if vector::<u8, allocator<u8>>::size(&raw const json) > charged as usize
        && !CustomPreviewBudget::take_characters(
            &raw mut budget,
            vector::<u8, allocator<u8>>::size(&raw const json).wrapping_sub(charged as usize),
        )
    {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"JSONML is too large".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return;
    }
    let mut detached_json_ml = Local::<Value>::new();
    let serialized = StringView::with_characters(
        vector::<u8, allocator<u8>>::data_mut(&raw mut json),
        vector::<u8, allocator<u8>>::size(&raw const json),
    );
    if StringView::length(&raw const serialized) >= String::MAX_LENGTH as usize
        || !MaybeLocal::<Value>::to_local(
            &JSON::parse(
                context,
                to_v8_string_string_view(isolate, &raw const serialized),
                OptionalScriptOrigin::from_nullopt_t(NULLOPT),
            ),
            &raw mut detached_json_ml,
        )
    {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"cannot serialize body".as_ptr());
            report_error_with_message(context, try_catch, t.live());
        }
        return;
    }
    ReturnValue::<Value>::set_local::<Value>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        detached_json_ml,
    );
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn generate_custom_preview(
    injected_script: *mut InjectedScript,
    group_name: *const String16,
    object: Local<Object>,
    maybe_config: MaybeLocal<Value>,
    max_depth: i32,
    mut budget: *mut CustomPreviewBudget,
    preview: *mut unique_ptr<CustomPreview, default_delete<CustomPreview>>,
) {
    let isolate = InspectedContext::isolate(InjectedScript::context(injected_script));
    let session_id = InjectedScript::session_id(injected_script);
    let wrapping_context_id = InspectedContext::context_id(InjectedScript::context(injected_script));
    let mut context = Local::<Context>::new();
    if !MaybeLocal::<Context>::to_local(
        &Object::get_creation_context_with_isolate(Local::<Object>::arrow(&raw const object), isolate),
        &raw mut context,
    ) {
        return;
    }
    rt::object!(context_scope = ContextScope::construct(context));
    rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(suppress = SuppressMicrotaskExecutionScope::construct(isolate, std::ptr::null_mut::<MicrotaskQueue>()));
    let mut config_value = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(&raw const maybe_config, &raw mut config_value) {
        config_value = Local::<Value>::from_local_primitive(undefined(isolate));
    }
    let global = Context::global(Local::<Context>::arrow(&raw const context));
    let mut formatters_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const global),
                context,
                Local::<Value>::from_local(to_v8_string(isolate, {
                    String16::construct_from_str(t.p(), c"devtoolsFormatters".as_ptr());
                    t.live()
                })),
            ),
            &raw mut formatters_value,
        )
    } {
        report_error(context, try_catch);
        return;
    }
    if !Value::is_array(Local::<Value>::arrow(&raw const formatters_value)) {
        return;
    }
    let formatters = formatters_value.as_array();
    let header_literal: Local<String> = {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"header".as_ptr());
        to_v8_string(isolate, t.live())
    };
    let has_body_literal: Local<String> = {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"hasBody".as_ptr());
        to_v8_string(isolate, t.live())
    };
    let mut i: u32 = 0;
    while i < Array::length(Local::<Array>::arrow(&raw const formatters)) {
        'next: {
            let mut formatter_value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get_u32(Local::<Array>::arrow(&raw const formatters) as *mut Object, context, i),
                &raw mut formatter_value,
            ) {
                report_error(context, try_catch);
                return;
            }
            if !Value::is_object(Local::<Value>::arrow(&raw const formatter_value)) {
                {
                    rt::temp!(t, String16);
                    report_error_with_message(context, try_catch, {
                        String16::construct_from_str(t.p(), c"formatter should be an Object".as_ptr());
                        t.live()
                    });
                }
                return;
            }
            let formatter = formatter_value.as_();
            let mut header_value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const formatter),
                    context,
                    Local::<Value>::from_local(header_literal),
                ),
                &raw mut header_value,
            ) {
                report_error(context, try_catch);
                return;
            }
            if !Value::is_function(Local::<Value>::arrow(&raw const header_value)) {
                {
                    rt::temp!(t, String16);
                    report_error_with_message(context, try_catch, {
                        String16::construct_from_str(t.p(), c"header should be a Function".as_ptr());
                        t.live()
                    });
                }
                return;
            }
            let header_function = header_value.as_function();
            let mut formatted_value = Local::<Value>::new();
            let mut args: [Local<Value>; 2] = [Local::<Value>::from_local_object(object), config_value];
            if !MaybeLocal::<Value>::to_local(
                &Function::call(
                    Local::<Function>::arrow(&raw const header_function),
                    context,
                    Local::<Value>::from_local_object(formatter),
                    2,
                    &raw mut args as *mut Local<Value>,
                ),
                &raw mut formatted_value,
            ) {
                report_error(context, try_catch);
                return;
            }
            if !Value::is_array(Local::<Value>::arrow(&raw const formatted_value)) {
                break 'next;
            }
            let json_ml = formatted_value.as_array();
            let mut has_body_function_value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const formatter),
                    context,
                    Local::<Value>::from_local(has_body_literal),
                ),
                &raw mut has_body_function_value,
            ) {
                report_error(context, try_catch);
                return;
            }
            if !Value::is_function(Local::<Value>::arrow(&raw const has_body_function_value)) {
                break 'next;
            }
            let has_body_function = has_body_function_value.as_function();
            let mut has_body_value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Function::call(
                    Local::<Function>::arrow(&raw const has_body_function),
                    context,
                    Local::<Value>::from_local_object(formatter),
                    2,
                    &raw mut args as *mut Local<Value>,
                ),
                &raw mut has_body_value,
            ) {
                report_error(context, try_catch);
                return;
            }
            let has_body = Boolean::value(Local::<Boolean>::arrow(&Value::to_boolean(
                Local::<Value>::arrow(&raw const has_body_value),
                isolate,
            )));
            rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, protocol_json_ml = unique_ptr::<ListValue, default_delete<ListValue>>::new());
            let mut default_budget = CustomPreviewBudget::new();
            if budget.is_null() {
                budget = &raw mut default_budget;
            }
            let budget_before = (*budget).characters;
            if !substitute_object_tags(
                session_id,
                group_name,
                context,
                json_ml,
                max_depth,
                budget,
                &raw mut protocol_json_ml,
            ) {
                return;
            }
            rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::new());
            {
                rt::temp!(t, vector<u8, allocator<u8>>);
                Serializable::serialize(t.p(), &raw const (*protocol_json_ml.arrow()).base.base);
                convert_cbor_to_json(span_from_vector::<u8>(t.live()), &raw mut json);
            }
            let charged = budget_before.wrapping_sub((*budget).characters);
            if vector::<u8, allocator<u8>>::size(&raw const json) > charged as usize
                && !CustomPreviewBudget::take_characters(
                    budget,
                    vector::<u8, allocator<u8>>::size(&raw const json).wrapping_sub(charged as usize),
                )
            {
                {
                    rt::temp!(t, String16);
                    report_error_with_message(context, try_catch, {
                        String16::construct_from_str(t.p(), c"JSONML is too large".as_ptr());
                        t.live()
                    });
                }
                return;
            }
            let serialized = StringView::with_characters(
                vector::<u8, allocator<u8>>::data_mut(&raw mut json),
                vector::<u8, allocator<u8>>::size(&raw const json),
            );
            if StringView::length(&raw const serialized) >= String::MAX_LENGTH as usize {
                (*budget).exhausted = true;
                {
                    rt::temp!(t, String16);
                    report_error_with_message(context, try_catch, {
                        String16::construct_from_str(t.p(), c"cannot serialize header".as_ptr());
                        t.live()
                    });
                }
                return;
            }
            rt::object!(String16, header = to_string16(&raw const serialized));
            let mut body_function = Local::<Function>::new();
            if has_body {
                let body_config = Object::make(isolate);
                if {
                    rt::temp!(t, String16);
                    Object::create_data_property(
                        Local::<Object>::arrow(&raw const body_config),
                        context,
                        Local::<Name>::from_local(to_v8_string(isolate, {
                            String16::construct_from_str(t.p(), c"sessionId".as_ptr());
                            t.live()
                        })),
                        Local::<Value>::from_local_integer(Integer::make(isolate, session_id)),
                    )
                    .is_nothing()
                } {
                    report_error(context, try_catch);
                    return;
                }
                if {
                    rt::temp!(t, String16);
                    Object::create_data_property(
                        Local::<Object>::arrow(&raw const body_config),
                        context,
                        Local::<Name>::from_local(to_v8_string(isolate, {
                            String16::construct_from_str(t.p(), c"formatter".as_ptr());
                            t.live()
                        })),
                        Local::<Value>::from_local_object(formatter),
                    )
                    .is_nothing()
                } {
                    report_error(context, try_catch);
                    return;
                }
                if {
                    rt::temp!(t, String16);
                    Object::create_data_property(
                        Local::<Object>::arrow(&raw const body_config),
                        context,
                        Local::<Name>::from_local(to_v8_string(isolate, {
                            String16::construct_from_str(t.p(), c"groupName".as_ptr());
                            t.live()
                        })),
                        Local::<Value>::from_local(to_v8_string(isolate, group_name)),
                    )
                    .is_nothing()
                } {
                    report_error(context, try_catch);
                    return;
                }
                if {
                    rt::temp!(t, String16);
                    Object::create_data_property(
                        Local::<Object>::arrow(&raw const body_config),
                        context,
                        Local::<Name>::from_local(to_v8_string(isolate, {
                            String16::construct_from_str(t.p(), c"config".as_ptr());
                            t.live()
                        })),
                        config_value,
                    )
                    .is_nothing()
                } {
                    report_error(context, try_catch);
                    return;
                }
                if {
                    rt::temp!(t, String16);
                    Object::create_data_property(
                        Local::<Object>::arrow(&raw const body_config),
                        context,
                        Local::<Name>::from_local(to_v8_string(isolate, {
                            String16::construct_from_str(t.p(), c"object".as_ptr());
                            t.live()
                        })),
                        Local::<Value>::from_local_object(object),
                    )
                    .is_nothing()
                } {
                    report_error(context, try_catch);
                    return;
                }
                if !MaybeLocal::<Function>::to_local(
                    &Function::make(
                        context,
                        Some(body_callback),
                        Local::<Data>::from_local_object(body_config),
                        0,
                        ConstructorBehavior::Allow,
                        SideEffectType::HasSideEffect,
                    ),
                    &raw mut body_function,
                ) {
                    report_error(context, try_catch);
                    return;
                }
            }
            unique_ptr::<CustomPreview, default_delete<CustomPreview>>::assign_move::<(), (), ()>(
                preview,
                &mut rt::scoped(CustomPreviewBuilder::<2>::build(CustomPreviewBuilder::<0>::set_header(
                    &mut rt::scoped(CustomPreview::create()).0,
                    header,
                )))
                .0,
            );
            if !body_function.base.base.is_empty() {
                let inspector = get_inspector(isolate) as *mut V8InspectorImpl;
                rt::scoped!(
                    shared_ptr<InspectedContext>,
                    inspected_context = V8InspectorImpl::get_context(inspector, wrapping_context_id)
                );
                if !inspected_context.to_bool() {
                    {
                        rt::temp!(t, String16);
                        report_error_with_message(context, try_catch, {
                            String16::construct_from_str(t.p(), c"cannot find context with specified id".as_ptr());
                            t.live()
                        });
                    }
                    return;
                }
                rt::scoped!(
                    shared_ptr<InjectedScript>,
                    script = InspectedContext::get_injected_script(inspected_context.arrow(), session_id)
                );
                if !script.to_bool() {
                    {
                        rt::temp!(t, String16);
                        report_error_with_message(context, try_catch, {
                            String16::construct_from_str(t.p(), c"cannot find context with specified id".as_ptr());
                            t.live()
                        });
                    }
                    return;
                }
                {
                    rt::temp!(t, String16);
                    CustomPreview::set_body_getter_id((*preview).arrow(), {
                        InjectedScript::bind_object(
                            t.p(),
                            script.arrow(),
                            Local::<Value>::from_local_function(body_function),
                            group_name,
                        );
                        t.live()
                    });
                }
            }
            return;
        }
        i += 1;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/custom_preview.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
