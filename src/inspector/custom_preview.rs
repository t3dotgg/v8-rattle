// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/custom-preview.cc, src/inspector/custom-preview.h

use crate::gen_::src::inspector::protocol::Protocol;
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{CustomPreview, RemoteObject};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::StringView;
use crate::include::v8_isolate::{Isolate, SuppressMicrotaskExecutionScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Integer, String, undefined};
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
use crate::src::inspector::v8_console_message::{ConsoleAPIType, V8ConsoleMessage};
use crate::src::inspector::v8_debugger::{WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::value_mirror::MAX_ARRAY_LENGTH;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::json::convert_cbor_to_json;
use crate::third_party::inspector_protocol::crdtp::span::span_from_vector;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn take_values(&self, count: u32) -> bool {
        if count > self.values {
            self.m().values = 0;
            self.m().exhausted = true;
            return false;
        }
        self.m().values = self.values.wrapping_sub(count);
        true
    }

    /// Charges UTF-16 code units against the remaining custom-preview budget.
    /// When |count| exceeds the remaining budget, clamps |characters| to 0,
    /// sets |exhausted = true|, and returns false.
    #[inline]
    pub unsafe fn take_characters(&self, count: usize) -> bool {
        if count > self.characters as usize {
            self.m().characters = 0;
            self.m().exhausted = true;
            return false;
        }
        self.m().characters = self.characters.wrapping_sub(count as u32);
        true
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn report_error(context: Local<Context>, try_catch: Ptr<TryCatch>) {
    rt::dcheck!(try_catch.has_caught());
    let isolate = Isolate::get_current();
    // Reporting the error calls into V8, which would clear a pending termination
    // exception, so don't report anything when execution is terminating.
    if isolate.is_execution_terminating() {
        return;
    }
    let inspector = get_inspector(isolate).cast::<V8InspectorImpl>();
    let context_id = InspectedContext::context_id_with_context(context);
    let group_id = inspector.context_group_id_i32(context_id);
    if group_id == 0 {
        return;
    }
    let mut message: Local<String> = {
        rt::object!(t = String16::construct_from_str(c"<no message available>".p()));
        to_v8_string(isolate, t)
    };
    if !try_catch.message().base.is_empty() {
        message = try_catch.message().get();
    }
    let prefix: Local<String> = {
        rt::object!(t = String16::construct_from_str(c"Custom Formatter Failed: ".p()));
        to_v8_string(isolate, t)
    };
    message = String::concat(isolate, prefix, message);
    if message.base.is_empty() {
        // String::concat() returns an empty handle if the resulting string would
        // exceed v8::String::MAX_LENGTH, so leave out the actual message then.
        rt::object!(t = String16::construct_from_str(c"<message too long>".p()));
        message = String::concat(isolate, prefix, to_v8_string(isolate, t));
    }
    rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(isolate));
    arguments.push_back(Local::<Value>::from_local(message));
    rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = V8ConsoleMessage::create_for_console_api(context, context_id, group_id, inspector, inspector.client().dyn_current_time_ms(), ConsoleAPIType::Error, span::<Local<Value>>::from_value_value(arguments.p()), Ptr::to(&mut rt::scoped(String16::new()).0), unique_ptr::from_ptrrtcvoid(Ptr::null())));
    if inspector.context_group_id_i32(context_id) == 0 {
        return;
    }
    inspector.ensure_console_message_storage(group_id).add_message(unique_ptr::new_move(console_message.p()));
}

pub unsafe fn report_error_with_message(context: Local<Context>, try_catch: Ptr<TryCatch>, message: Ptr<String16>) {
    let isolate = Isolate::get_current();
    if isolate.is_execution_terminating() {
        return;
    }
    isolate.throw_exception(Local::from_local(to_v8_string(isolate, message)));
    report_error(context, try_catch);
}

pub unsafe fn json_ml_value_to_protocol_value(
    session_id: i32,
    group_name: Ptr<String16>,
    context: Local<Context>,
    value: Local<Value>,
    max_depth: i32,
    budget: Ptr<CustomPreviewBudget>,
    result: Ptr<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>,
) -> bool {
    let isolate = Isolate::get_current();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate));
    if value.is_proxy() {
        {
            rt::object!(t = String16::construct_from_str(c"Proxy values are not allowed in JSONML".p()));
            report_error_with_message(context, try_catch, t);
        }
        return false;
    }
    if (*value.arrow()).is_null() || value.is_undefined() || value.is_function() || value.is_symbol() {
        result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Protocol::Value::null()).0));
        return true;
    }
    if value.is_boolean() {
        result.assign(Ptr::to(&mut rt::scoped(FundamentalValue::create(value.as_boolean().value())).0));
        return true;
    }
    if value.is_number() {
        let double_value = value.as_number().value();
        if double_value == 0.0 {
            result.assign(Ptr::to(&mut rt::scoped(FundamentalValue::create_i32(0)).0));
            return true;
        }
        if !isfinite_f64(double_value) {
            result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Protocol::Value::null()).0));
            return true;
        }
        if double_value >= i32::MIN as f64 && double_value <= i32::MAX as f64 {
            let int_value: i32 = rt::f64_to_i32(double_value);
            if int_value as f64 == double_value {
                result.assign(Ptr::to(&mut rt::scoped(FundamentalValue::create_i32(int_value)).0));
                return true;
            }
        }
        result.assign(Ptr::to(&mut rt::scoped(FundamentalValue::create_f64(double_value)).0));
        return true;
    }
    if value.is_string() {
        let string = value.as_string();
        if !budget.take_characters(string.length() as usize) {
            {
                rt::object!(t = String16::construct_from_str(c"JSONML is too large".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        {
            rt::object!(String16, t = to_protocol_string(isolate, string));
            rt::scoped!(unique_ptr<StringValue, default_delete<StringValue>>, t_2 = StringValue::create(t));
            result.assign(t_2.p());
        }
        return true;
    }
    if value.is_array() {
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, list_result = unique_ptr::<ListValue, default_delete<ListValue>>::new());
        if !substitute_object_tags(
            session_id,
            group_name,
            context,
            value.as_array_(),
            max_depth,
            budget,
            list_result.p(),
        ) {
            return false;
        }
        result.assign(list_result.p());
        return true;
    }
    if value.is_object() {
        if max_depth <= 0 {
            {
                rt::object!(t = String16::construct_from_str(c"Too deep hierarchy of inlined custom previews".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        let object = value.as_();
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, dict = DictionaryValue::create());
        let mut property_names = Local::<Array>::new();
        if !object.get_own_property_names(context).to_local(property_names.p()) {
            report_error(context, try_catch);
            return false;
        }
        let length = property_names.length();
        if !budget.take_values(length) {
            {
                rt::object!(t = String16::construct_from_str(c"JSONML is too large".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        for i in 0..length {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            let mut name = Local::<Value>::new();
            if !property_names.get_u32(context, i).to_local(name.p()) {
                report_error(context, try_catch);
                return false;
            }
            if name.is_string() {
                let has_real_named_property =
                    object.has_real_named_property(context, Local::from_local(name.as_string()));
                if has_real_named_property.is_nothing() {
                    report_error(context, try_catch);
                    return false;
                }
                if !has_real_named_property.from_just() {
                    continue;
                }
            }
            let mut property_name = Local::<String>::new();
            if !name.to_string(context).to_local(property_name.p()) {
                report_error(context, try_catch);
                return false;
            }
            let mut property = Local::<Value>::new();
            if !object.get(context, name).to_local(property.p()) {
                report_error(context, try_catch);
                return false;
            }
            if property.is_undefined() || property.is_function() || property.is_symbol() {
                continue;
            }
            if !budget.take_characters(property_name.length() as usize) {
                {
                    rt::object!(t = String16::construct_from_str(c"JSONML is too large".p()));
                    report_error_with_message(context, try_catch, t);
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
                protocol_property.p(),
            ) {
                return false;
            }
            rt::temp!(t, String16);
            dict.set_value(
                {
                    to_protocol_string(t.p(), isolate, property_name);
                    t.live()
                },
                unique_ptr::new_move(protocol_property.p()),
            );
        }
        result.assign(dict.p());
        return true;
    }
    {
        rt::object!(t = String16::construct_from_str(c"Cannot serialize value in JSONML".p()));
        report_error_with_message(context, try_catch, t);
    }
    false
}

pub unsafe fn substitute_object_tags(
    session_id: i32,
    group_name: Ptr<String16>,
    context: Local<Context>,
    json_ml: Local<Array>,
    max_depth: i32,
    budget: Ptr<CustomPreviewBudget>,
    result: Ptr<unique_ptr<ListValue, default_delete<ListValue>>>,
) -> bool {
    result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(ListValue::create()).0));
    if json_ml.length() == 0 {
        return true;
    }
    let isolate = Isolate::get_current();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate));
    if max_depth <= 0 {
        {
            rt::object!(t = String16::construct_from_str(c"Too deep hierarchy of inlined custom previews".p()));
            report_error_with_message(context, try_catch, t);
        }
        return false;
    }
    let mut first_value = Local::<Value>::new();
    if !json_ml.get_u32(context, 0).to_local(first_value.p()) {
        report_error(context, try_catch);
        return false;
    }
    if first_value.is_proxy() {
        {
            rt::object!(t = String16::construct_from_str(c"Proxy values are not allowed in JSONML".p()));
            report_error_with_message(context, try_catch, t);
        }
        return false;
    }
    if !first_value.is_string() {
        {
            rt::object!(t = String16::construct_from_str(c"tag name must be a string".p()));
            report_error_with_message(context, try_catch, t);
        }
        return false;
    }
    let object_literal: Local<String> = {
        rt::object!(t = String16::construct_from_str(c"object".p()));
        to_v8_string(isolate, t)
    };
    if first_value.as_string().string_equals(object_literal) {
        if json_ml.length() != 2 {
            {
                rt::object!(t = String16::construct_from_str(c"object tag should have 2 elements".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        if !budget.take_values(1) {
            {
                rt::object!(t = String16::construct_from_str(c"JSONML is too large".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        let mut attributes_value = Local::<Value>::new();
        if !json_ml.get_u32(context, 1).to_local(attributes_value.p()) {
            report_error(context, try_catch);
            return false;
        }
        if !attributes_value.is_object() {
            {
                rt::object!(t = String16::construct_from_str(c"attributes should be an Object".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        if attributes_value.is_proxy() {
            {
                rt::object!(t = String16::construct_from_str(c"Proxy values are not allowed in JSONML".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        let attributes = attributes_value.as_();
        let mut origin_value = Local::<Value>::new();
        if !attributes.get(context, Local::from_local(object_literal)).to_local(origin_value.p()) {
            report_error(context, try_catch);
            return false;
        }
        if origin_value.is_undefined() {
            {
                rt::object!(t = String16::construct_from_str(c"obligatory attribute \"object\" isn't specified".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        if origin_value.is_string() && !budget.take_characters(origin_value.as_string().length() as usize) {
            {
                rt::object!(t = String16::construct_from_str(c"JSONML is too large".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        let mut config_value = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            !attributes
                .get(
                    context,
                    Local::from_local(to_v8_string(isolate, {
                        t.p().construct_from_str(c"config".p());
                        t.live()
                    })),
                )
                .to_local(config_value.p())
        } {
            report_error(context, try_catch);
            return false;
        }
        let inspector = get_inspector(isolate).cast::<V8InspectorImpl>();
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context = inspector.get_context(InspectedContext::context_id_with_context(context))
        );
        if !inspected_context.to_bool() {
            {
                rt::object!(t = String16::construct_from_str(c"cannot find context with specified id".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = inspected_context.get_injected_script(session_id));
        if !injected_script.to_bool() {
            {
                rt::object!(t = String16::construct_from_str(c"cannot find context with specified id".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapper = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            injected_script.wrap_object_value(
                response,
                origin_value,
                group_name,
                {
                    *t.p().m() = WrapOptions {
                        mode: WrapMode::IdOnly,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::new(),
                        },
                    };
                    t_2.p().construct_move(t.live());
                    t_2.live()
                },
                MaybeLocal::from_local(config_value),
                max_depth - 1,
                budget,
                wrapper.p(),
            );
        }
        let _response = rt::guard(response);
        // Wrapping the object runs the (nested) custom formatters, which might
        // terminate execution. Don't call into V8 anymore in that case, since the
        // next V8 API call would clear the pending termination exception.
        if isolate.is_execution_terminating() {
            return false;
        }
        if budget.exhausted {
            if !response.is_success() {
                rt::object!(t = String16::construct_from_str(c"JSONML is too large".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        if !response.is_success() || !wrapper.to_bool() {
            {
                rt::object!(t = String16::construct_from_str(c"cannot wrap value".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        rt::object!(vector<u8, allocator<u8>>, cbor = wrapper.serialize());
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_wrapper = Protocol::Value::parse_binary(cbor.data_mut(), cbor.size()));
        if !protocol_wrapper.to_bool() {
            {
                rt::object!(t = String16::construct_from_str(c"cannot wrap value".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        result.push_value(unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(StringValue::create_str(c"object".p())).0,
        )));
        result.push_value(unique_ptr::new_move(protocol_wrapper.p()));
    } else {
        // Take all the child elements from the budget upfront, so that we fail
        // early (before converting any of them) if they don't fit.
        let length = json_ml.length();
        let child_count: u32 = if length > 0 { length - 1 } else { 0 };
        if !budget.take_values(child_count) || !budget.take_characters(first_value.as_string().length() as usize) {
            {
                rt::object!(t = String16::construct_from_str(c"JSONML is too large".p()));
                report_error_with_message(context, try_catch, t);
            }
            return false;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
            result.push_value(unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr::<
                StringValue,
            >({
                to_protocol_string(t.p(), isolate, first_value.as_string());
                *t_2.p().m() = StringValue::create(t.live());
                t_2.live()
            }));
        }
        for i in 1..length {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            let mut value = Local::<Value>::new();
            if !json_ml.get_u32(context, i).to_local(value.p()) {
                report_error(context, try_catch);
                return false;
            }
            if value.is_proxy() {
                {
                    rt::object!(t = String16::construct_from_str(c"Proxy values are not allowed in JSONML".p()));
                    report_error_with_message(context, try_catch, t);
                }
                return false;
            }
            if value.is_array() {
                rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, child_list = unique_ptr::<ListValue, default_delete<ListValue>>::new());
                if value.as_array_().length() > 0 {
                    if !substitute_object_tags(
                        session_id,
                        group_name,
                        context,
                        value.as_array_(),
                        max_depth - 1,
                        budget,
                        child_list.p(),
                    ) {
                        return false;
                    }
                } else {
                    child_list.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(ListValue::create()).0));
                }
                result.push_value(unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr(
                    child_list.p(),
                ));
            } else {
                rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, protocol_element = unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::new());
                if !json_ml_value_to_protocol_value(
                    session_id,
                    group_name,
                    context,
                    value,
                    max_depth - 1,
                    budget,
                    protocol_element.p(),
                ) {
                    return false;
                }
                result.push_value(unique_ptr::new_move(protocol_element.p()));
            }
        }
    }
    true
}

pub unsafe fn body_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let context = isolate.get_current_context();
    rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
    let body_config = info.data_v2().as_value().as_();
    let mut object_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !body_config
            .get(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"object".p());
                    t.live()
                })),
            )
            .to_local(object_value.p())
    } {
        report_error(context, try_catch);
        return;
    }
    if !object_value.is_object() {
        {
            rt::object!(t = String16::construct_from_str(c"object should be an Object".p()));
            report_error_with_message(context, try_catch, t);
        }
        return;
    }
    let object = object_value.as_();
    let mut formatter_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !body_config
            .get(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"formatter".p());
                    t.live()
                })),
            )
            .to_local(formatter_value.p())
    } {
        report_error(context, try_catch);
        return;
    }
    if !formatter_value.is_object() {
        {
            rt::object!(t = String16::construct_from_str(c"formatter should be an Object".p()));
            report_error_with_message(context, try_catch, t);
        }
        return;
    }
    let formatter = formatter_value.as_();
    let mut body_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !formatter
            .get(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"body".p());
                    t.live()
                })),
            )
            .to_local(body_value.p())
    } {
        report_error(context, try_catch);
        return;
    }
    if !body_value.is_function() {
        {
            rt::object!(t = String16::construct_from_str(c"body should be a Function".p()));
            report_error_with_message(context, try_catch, t);
        }
        return;
    }
    let body_function = body_value.as_function();
    let mut config_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !body_config
            .get(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"config".p());
                    t.live()
                })),
            )
            .to_local(config_value.p())
    } {
        report_error(context, try_catch);
        return;
    }
    let mut session_id_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !body_config
            .get(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"sessionId".p());
                    t.live()
                })),
            )
            .to_local(session_id_value.p())
    } {
        report_error(context, try_catch);
        return;
    }
    if !session_id_value.is_int32() {
        {
            rt::object!(t = String16::construct_from_str(c"sessionId should be an Int32".p()));
            report_error_with_message(context, try_catch, t);
        }
        return;
    }
    let mut group_name_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !body_config
            .get(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"groupName".p());
                    t.live()
                })),
            )
            .to_local(group_name_value.p())
    } {
        report_error(context, try_catch);
        return;
    }
    if !group_name_value.is_string() {
        {
            rt::object!(t = String16::construct_from_str(c"groupName should be a string".p()));
            report_error_with_message(context, try_catch, t);
        }
        return;
    }
    let mut formatted_value = Local::<Value>::new();
    let mut args: [Local<Value>; 2] = [Local::<Value>::from_local_object(object), config_value];
    if !body_function
        .call(context, Local::from_local_object(formatter), 2, args.p().cast())
        .to_local(formatted_value.p())
    {
        report_error(context, try_catch);
        return;
    }
    if (*formatted_value.arrow()).is_null() {
        Ptr::to(&mut info.get_return_value()).set_local(formatted_value);
        return;
    }
    if !formatted_value.is_array() {
        {
            rt::object!(t = String16::construct_from_str(c"body should return an Array".p()));
            report_error_with_message(context, try_catch, t);
        }
        return;
    }
    let json_ml = formatted_value.as_array_();
    rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, protocol_json_ml = unique_ptr::<ListValue, default_delete<ListValue>>::new());
    let mut budget = CustomPreviewBudget::new();
    let budget_before = budget.characters;
    if {
        let a = session_id_value.as_int32().value();
        rt::object!(String16, t = to_protocol_string(isolate, group_name_value.as_string()));
        !substitute_object_tags(a, t, context, json_ml, MAX_CUSTOM_PREVIEW_DEPTH, budget.p(), protocol_json_ml.p())
    } {
        return;
    }
    rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::new());
    {
        rt::object!(vector<u8, allocator<u8>>, t = protocol_json_ml.serialize());
        convert_cbor_to_json(span_from_vector(t), json.p());
    }
    let charged = budget_before.wrapping_sub(budget.characters);
    if json.size() > charged as usize && !budget.take_characters(json.size().wrapping_sub(charged as usize)) {
        {
            rt::object!(t = String16::construct_from_str(c"JSONML is too large".p()));
            report_error_with_message(context, try_catch, t);
        }
        return;
    }
    let mut detached_json_ml = Local::<Value>::new();
    let serialized = StringView::with_characters(json.data_mut(), json.size());
    if serialized.length() >= String::MAX_LENGTH as usize
        || !JSON::parse(
            context,
            to_v8_string_string_view(isolate, serialized.p()),
            OptionalScriptOrigin::from_nullopt_t(NULLOPT),
        )
        .to_local(detached_json_ml.p())
    {
        {
            rt::object!(t = String16::construct_from_str(c"cannot serialize body".p()));
            report_error_with_message(context, try_catch, t);
        }
        return;
    }
    Ptr::to(&mut info.get_return_value()).set_local(detached_json_ml);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn body_callback_plain(p0: *const FunctionCallbackInfo<Value>) { body_callback(Ptr::new(p0)) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn generate_custom_preview(
    injected_script: Ptr<InjectedScript>,
    group_name: Ptr<String16>,
    object: Local<Object>,
    maybe_config: MaybeLocal<Value>,
    max_depth: i32,
    mut budget: Ptr<CustomPreviewBudget>,
    preview: Ptr<unique_ptr<CustomPreview, default_delete<CustomPreview>>>,
) {
    let isolate = injected_script.context().isolate();
    let session_id = injected_script.session_id();
    let wrapping_context_id = injected_script.context().context_id();
    let mut context = Local::<Context>::new();
    if !object.get_creation_context_with_isolate(isolate).to_local(context.p()) {
        return;
    }
    rt::object!(context_scope = ContextScope::construct(context));
    rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(suppress = SuppressMicrotaskExecutionScope::construct(isolate, Ptr::null()));
    let mut config_value = Local::<Value>::new();
    if !maybe_config.to_local(config_value.p()) {
        config_value = Local::<Value>::from_local_primitive(undefined(isolate));
    }
    let global = context.global();
    let mut formatters_value = Local::<Value>::new();
    if {
        rt::temp!(t, String16);
        !global
            .get(
                context,
                Local::from_local(to_v8_string(isolate, {
                    t.p().construct_from_str(c"devtoolsFormatters".p());
                    t.live()
                })),
            )
            .to_local(formatters_value.p())
    } {
        report_error(context, try_catch);
        return;
    }
    if !formatters_value.is_array() {
        return;
    }
    let formatters = formatters_value.as_array_();
    let header_literal: Local<String> = {
        rt::object!(t = String16::construct_from_str(c"header".p()));
        to_v8_string(isolate, t)
    };
    let has_body_literal: Local<String> = {
        rt::object!(t = String16::construct_from_str(c"hasBody".p()));
        to_v8_string(isolate, t)
    };
    let mut i: u32 = 0;
    while i < formatters.length() {
        'next: {
            let mut formatter_value = Local::<Value>::new();
            if !formatters.get_u32(context, i).to_local(formatter_value.p()) {
                report_error(context, try_catch);
                return;
            }
            if !formatter_value.is_object() {
                {
                    let context_2 = context;
                    rt::object!(t = String16::construct_from_str(c"formatter should be an Object".p()));
                    report_error_with_message(context_2, try_catch, t);
                }
                return;
            }
            let formatter = formatter_value.as_();
            let mut header_value = Local::<Value>::new();
            if !formatter.get(context, Local::from_local(header_literal)).to_local(header_value.p()) {
                report_error(context, try_catch);
                return;
            }
            if !header_value.is_function() {
                {
                    let context_2 = context;
                    rt::object!(t = String16::construct_from_str(c"header should be a Function".p()));
                    report_error_with_message(context_2, try_catch, t);
                }
                return;
            }
            let header_function = header_value.as_function();
            let mut formatted_value = Local::<Value>::new();
            let mut args: [Local<Value>; 2] = [Local::<Value>::from_local_object(object), config_value];
            if !header_function
                .call(context, Local::from_local_object(formatter), 2, args.p().cast())
                .to_local(formatted_value.p())
            {
                report_error(context, try_catch);
                return;
            }
            if !formatted_value.is_array() {
                break 'next;
            }
            let json_ml = formatted_value.as_array_();
            let mut has_body_function_value = Local::<Value>::new();
            if !formatter.get(context, Local::from_local(has_body_literal)).to_local(has_body_function_value.p()) {
                report_error(context, try_catch);
                return;
            }
            if !has_body_function_value.is_function() {
                break 'next;
            }
            let has_body_function = has_body_function_value.as_function();
            let mut has_body_value = Local::<Value>::new();
            if !has_body_function
                .call(context, Local::from_local_object(formatter), 2, args.p().cast())
                .to_local(has_body_value.p())
            {
                report_error(context, try_catch);
                return;
            }
            let has_body = has_body_value.to_boolean(isolate).value();
            rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, protocol_json_ml = unique_ptr::<ListValue, default_delete<ListValue>>::new());
            let mut default_budget = CustomPreviewBudget::new();
            if budget.is_null() {
                budget = default_budget.p();
            }
            let budget_before = budget.characters;
            if !substitute_object_tags(
                session_id,
                group_name,
                context,
                json_ml,
                max_depth,
                budget,
                protocol_json_ml.p(),
            ) {
                return;
            }
            rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::new());
            {
                rt::object!(vector<u8, allocator<u8>>, t = protocol_json_ml.serialize());
                convert_cbor_to_json(span_from_vector(t), json.p());
            }
            let charged = budget_before.wrapping_sub(budget.characters);
            if json.size() > charged as usize && !budget.take_characters(json.size().wrapping_sub(charged as usize)) {
                {
                    let context_2 = context;
                    rt::object!(t = String16::construct_from_str(c"JSONML is too large".p()));
                    report_error_with_message(context_2, try_catch, t);
                }
                return;
            }
            let serialized = StringView::with_characters(json.data_mut(), json.size());
            if serialized.length() >= String::MAX_LENGTH as usize {
                budget.m().exhausted = true;
                {
                    let context_2 = context;
                    rt::object!(t = String16::construct_from_str(c"cannot serialize header".p()));
                    report_error_with_message(context_2, try_catch, t);
                }
                return;
            }
            rt::object!(String16, header = to_string16(serialized.p()));
            let mut body_function = Local::<Function>::new();
            if has_body {
                let body_config = Object::make(isolate);
                if {
                    rt::temp!(t, String16);
                    body_config
                        .create_data_property(
                            context,
                            Local::from_local(to_v8_string(isolate, {
                                t.p().construct_from_str(c"sessionId".p());
                                t.live()
                            })),
                            Local::from_local_integer(Integer::make(isolate, session_id)),
                        )
                        .is_nothing()
                } {
                    report_error(context, try_catch);
                    return;
                }
                if {
                    rt::temp!(t, String16);
                    body_config
                        .create_data_property(
                            context,
                            Local::from_local(to_v8_string(isolate, {
                                t.p().construct_from_str(c"formatter".p());
                                t.live()
                            })),
                            Local::from_local_object(formatter),
                        )
                        .is_nothing()
                } {
                    report_error(context, try_catch);
                    return;
                }
                if {
                    rt::temp!(t, String16);
                    body_config
                        .create_data_property(
                            context,
                            Local::from_local(to_v8_string(isolate, {
                                t.p().construct_from_str(c"groupName".p());
                                t.live()
                            })),
                            Local::from_local(to_v8_string(isolate, group_name)),
                        )
                        .is_nothing()
                } {
                    report_error(context, try_catch);
                    return;
                }
                if {
                    rt::temp!(t, String16);
                    body_config
                        .create_data_property(
                            context,
                            Local::from_local(to_v8_string(isolate, {
                                t.p().construct_from_str(c"config".p());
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
                    body_config
                        .create_data_property(
                            context,
                            Local::from_local(to_v8_string(isolate, {
                                t.p().construct_from_str(c"object".p());
                                t.live()
                            })),
                            Local::from_local_object(object),
                        )
                        .is_nothing()
                } {
                    report_error(context, try_catch);
                    return;
                }
                if !Function::make(
                    context,
                    Some(body_callback_plain),
                    Local::from_local_object(body_config),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                )
                .to_local(body_function.p())
                {
                    report_error(context, try_catch);
                    return;
                }
            }
            preview.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(Ptr::to(&mut rt::scoped(CustomPreview::create()).0).set_header(header).build()).0,
            ));
            if !body_function.base.is_empty() {
                let inspector = get_inspector(isolate).cast::<V8InspectorImpl>();
                rt::scoped!(
                    shared_ptr<InspectedContext>,
                    inspected_context = inspector.get_context(wrapping_context_id)
                );
                if !inspected_context.to_bool() {
                    {
                        let context_2 = context;
                        rt::object!(t = String16::construct_from_str(c"cannot find context with specified id".p()));
                        report_error_with_message(context_2, try_catch, t);
                    }
                    return;
                }
                rt::scoped!(shared_ptr<InjectedScript>, script = inspected_context.get_injected_script(session_id));
                if !script.to_bool() {
                    {
                        let context_2 = context;
                        rt::object!(t = String16::construct_from_str(c"cannot find context with specified id".p()));
                        report_error_with_message(context_2, try_catch, t);
                    }
                    return;
                }
                rt::temp!(t, String16);
                preview.set_body_getter_id({
                    script.bind_object(t.p(), Local::from_local_function(body_function), group_name);
                    t.live()
                });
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
