// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/custom-preview.cc, src/inspector/custom-preview.h
// What libv8.so has in another form than src/inspector/custom_preview.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;

pub unsafe fn report_error(context: Local<Context>, try_catch: Ptr<TryCatch>) {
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
    let object = inspector.client();
    rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = V8ConsoleMessage::create_for_console_api(context, context_id, group_id, inspector, ((*object.cast::<Ptr<V8InspectorClientVtable>>()).current_time_ms)(object.raw()), ConsoleAPIType::Error, span::<Local<Value>>::from_value_value(arguments.p()), Ptr::to(&mut rt::scoped(String16::new()).0), unique_ptr::from_ptrrtcvoid(Ptr::null())));
    if inspector.context_group_id_i32(context_id) == 0 {
        return;
    }
    inspector.ensure_console_message_storage(group_id).add_message(unique_ptr::new_move(console_message.p()));
}

pub unsafe extern "C" fn body_callback_c(p0: *const FunctionCallbackInfo<Value>) { body_callback(Ptr::new(p0)) }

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
                    Some(body_callback_c),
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
