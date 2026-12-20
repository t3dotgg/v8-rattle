// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/custom-preview.cc, src/inspector/custom-preview.h
// What libv8.so has in another form than src/inspector/custom_preview.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;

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
    let object = V8InspectorImpl::client(inspector);
    rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = V8ConsoleMessage::create_for_console_api(context, context_id, group_id, inspector, ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object), ConsoleAPIType::Error, span::<Local<Value>, *const Local<Value>>::from_r_value(&raw mut arguments), &mut rt::scoped(String16::new()).0, unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())));
    if V8InspectorImpl::context_group_id_i32(inspector, context_id) == 0 {
        return;
    }
    V8ConsoleMessageStorage::add_message(
        V8InspectorImpl::ensure_console_message_storage(inspector, group_id),
        unique_ptr::<V8ConsoleMessage, default_delete<V8ConsoleMessage>>::new_move(&raw mut console_message),
    );
}

pub unsafe extern "C" fn body_callback_c(p0: *const FunctionCallbackInfo<Value>) { body_callback(p0) }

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
                        Some(body_callback_c),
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
