//
// Copyright (C) 2012 Google Inc. All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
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
// From src/inspector/injected-script.cc, src/inspector/injected-script.h
// What libv8.so has in another form than src/inspector/injected_script.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImplVtable;

impl ProtocolPromiseHandler {
    #[inline]
    pub unsafe fn add(
        mut session: *mut V8InspectorSessionImpl,
        context: Local<Context>,
        value: Local<Value>,
        mut execution_context_id: i32,
        object_group: *const String16,
        mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
        mut repl_mode: bool,
        mut callback: weak_ptr<EvaluateCallback>,
    ) {
        let _wrap_options = rt::guard(&raw mut wrap_options);
        let _callback = rt::guard(&raw mut callback);
        rt::object!(scope = InjectedScriptContextScope::construct(session, execution_context_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            return;
        }
        let mut resolver = Local::<PromiseResolver>::new();
        let mut promise: Local<Promise> = if Value::is_promise(Local::<Value>::arrow(&raw const value)) {
            // If value is a promise, we can chain the handlers directly onto `value`.
            value.as_promise()
        } else {
            // Otherwise we do `Promise.resolve(value)`.
            check!(!repl_mode, c"!replMode");
            if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(context), &raw mut resolver) {
                {
                    rt::temp!(t, DispatchResponse);
                    EvaluateCallback::send_failure_evaluate_callback(
                        weak_ptr::<EvaluateCallback>::new_copy(callback),
                        InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                        {
                            DispatchResponse::internal_error(t.p());
                            t.live()
                        },
                    );
                }
                return;
            }
            if !PromiseResolver::resolve(Local::<PromiseResolver>::arrow(&raw const resolver), context, value)
                .from_maybe(&false)
            {
                {
                    rt::temp!(t, DispatchResponse);
                    EvaluateCallback::send_failure_evaluate_callback(
                        weak_ptr::<EvaluateCallback>::new_copy(callback),
                        InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                        {
                            DispatchResponse::internal_error(t.p());
                            t.live()
                        },
                    );
                }
                return;
            }
            PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver))
        };
        let inspector = V8InspectorSessionImpl::inspector(session);
        let handler_id = PromiseHandlerTracker::create(
            V8InspectorImpl::promise_handler_tracker(inspector),
            &raw mut session,
            &raw mut execution_context_id,
            object_group,
            &raw mut wrap_options,
            &raw mut repl_mode,
            &raw mut callback,
            &raw mut promise,
        );
        let data = Number::make_f64(V8InspectorImpl::isolate(inspector), handler_id as f64);
        let then_callback_function = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            context,
            Some(Self::then_callback_c),
            Local::<Data>::from_local_number(data),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ));
        let catch_callback_function = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            context,
            Some(Self::catch_callback_c),
            Local::<Data>::from_local_number(data),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ));
        if Promise::then_with_on_rejected(
            Local::<Promise>::arrow(&raw const promise),
            context,
            then_callback_function,
            catch_callback_function,
        )
        .is_empty()
        {
            // Re-initialize after returning from JS.
            rt::object!(
                DispatchResponse,
                new_response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope)
            );
            if !DispatchResponse::is_success(new_response) {
                return;
            }
            {
                rt::temp!(t, DispatchResponse);
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::<EvaluateCallback>::new_copy(callback),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    {
                        DispatchResponse::internal_error(t.p());
                        t.live()
                    },
                );
            }
        }
    }

    pub unsafe extern "C" fn then_callback_c(p0: *const FunctionCallbackInfo<Value>) { Self::then_callback(p0) }

    pub unsafe extern "C" fn catch_callback_c(p0: *const FunctionCallbackInfo<Value>) { Self::catch_callback(p0) }

    #[inline]
    pub unsafe fn make_weak(this: *mut Self, id: isize) {
        if (*this).m_is_active
            || (*this).m_evaluation_result.base.base.is_empty()
            || PersistentBase::<Promise>::is_weak(&raw const (*this).m_evaluation_result.base)
        {
            return;
        }
        PersistentBase::<Promise>::set_weak_with_parameter(
            &raw mut (*this).m_evaluation_result.base,
            id as usize as *mut isize,
            Some(Self::cleanup),
            WeakCallbackType::Parameter,
        );
    }

    #[inline]
    pub unsafe fn cleanup(data: *const WeakCallbackInfo<isize>) {
        let id = WeakCallbackInfo::<isize>::get_parameter(data) as usize as isize;
        let handler_tracker = V8InspectorImpl::promise_handler_tracker(get_inspector(
            WeakCallbackInfo::<isize>::get_isolate(data),
        ) as *mut V8InspectorImpl);
        // {discard} deletes the {ProtocolPromiseHandler} which resets the handle.
        PromiseHandlerTracker::discard(handler_tracker, id, DiscardReason::PromiseCollected);
    }

    #[inline]
    pub unsafe fn catch_callback_local(this: *mut Self, result: Local<Value>) {
        (*this).m_is_active = true;
        // Hold strongly onto m_evaluationResult now to prevent `cleanup` from
        // running in case any code below triggers GC.
        if PersistentBase::<Promise>::is_weak(&raw const (*this).m_evaluation_result.base) {
            PersistentBase::<Promise>::clear_weak(&raw mut (*this).m_evaluation_result.base);
        }
        let session =
            V8InspectorImpl::session_by_id((*this).m_inspector, (*this).m_context_group_id, (*this).m_session_id);
        if session.is_null() {
            return;
        }
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(session));
        rt::object!(scope = InjectedScriptContextScope::construct(session, (*this).m_execution_context_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            return;
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::wrap_object(
                t.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                result,
                &raw const (*this).m_object_group,
                (*this).m_wrap_options.deref(),
                &raw mut wrapped_value,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                response,
            );
            return;
        }
        let isolate = V8InspectorImpl::isolate(V8InspectorSessionImpl::inspector(session));
        let maybe_message: MaybeLocal<Message> = if (*this).m_evaluation_result.base.base.is_empty() {
            MaybeLocal::<Message>::new()
        } else {
            get_message_from_promise(PersistentBase::<Promise>::get(
                &raw const (*this).m_evaluation_result.base,
                isolate,
            ))
        };
        let mut message = Local::<Message>::new();
        // In case a MessageObject was attached to the rejected promise, we
        // construct the exception details from the message object. Otherwise
        // we try to capture a fresh stack trace.
        if MaybeLocal::<Message>::to_local(&raw const maybe_message, &raw mut message) {
            let exception = result;
            let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector(session));
            ((**(object as *const *const V8InspectorClientVtable)).dispatch_error)(
                object,
                rt::same_bytes(InjectedScriptScope::context(scope as *const InjectedScriptScope)),
                rt::same_bytes(message),
                rt::same_bytes(exception),
            );
            rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
            {
                rt::temp!(t, DispatchResponse);
                InjectedScript::create_exception_details_message(
                    t.p(),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    message,
                    exception,
                    &raw const (*this).m_object_group,
                    &raw mut exception_details,
                );
                DispatchResponse::assign_move(response, t.live());
            }
            if !DispatchResponse::is_success(response) {
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    response,
                );
                return;
            }
            EvaluateCallback::send_success_evaluate_callback(
                weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut wrapped_value),
                unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new_move(&raw mut exception_details),
            );
            return;
        }
        rt::scoped!(String16, message_string = String16::new());
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack = unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::new());
        if Value::is_native_error(Local::<Value>::arrow(&raw const result)) {
            let mut detail = Local::<String>::new();
            if MaybeLocal::<String>::to_local(
                &Value::to_detail_string(
                    Local::<Value>::arrow(&raw const result),
                    Isolate::get_current_context(isolate),
                ),
                &raw mut detail,
            ) {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, String16);
                    add(t_2.p(), c" ".as_ptr(), {
                        to_protocol_string(t.p(), isolate, detail);
                        t.live()
                    });
                    String16::assign_move(&raw mut message_string, t_2.live());
                }
            }
            let stack_trace = Exception::get_stack_trace(result);
            if !stack_trace.base.base.is_empty() {
                unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move_v8_stack_trace_impl(
                    &raw mut stack,
                    &mut rt::scoped(V8Debugger::create_stack_trace(
                        V8InspectorImpl::debugger((*this).m_inspector),
                        stack_trace,
                    ))
                    .0,
                );
            }
        }
        if !stack.to_bool() {
            unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move_v8_stack_trace_impl(
                &raw mut stack,
                &mut rt::scoped(V8Debugger::capture_stack_trace(V8InspectorImpl::debugger((*this).m_inspector), true))
                    .0,
            );
        }
        // REPL mode implicitly handles the script like an async function.
        // Do not prepend the '(in promise)' prefix for these exceptions since that
        // would be confusing for the user. The stringified error is part of the
        // exception and does not need to be added in REPL mode, otherwise it would
        // be printed twice.
        let mut exception_details_text = rt::room!(String16);
        if (*this).m_repl_mode {
            String16::construct_from_str(&raw mut exception_details_text, c"Uncaught".as_ptr());
        } else {
            add(&raw mut exception_details_text, c"Uncaught (in promise)".as_ptr(), &raw const message_string);
        }
        let _exception_details_text = rt::guard(&raw mut exception_details_text);
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = ExceptionDetailsBuilder::<30>::build(ExceptionDetailsBuilder::<14>::set_column_number(ExceptionDetailsBuilder::<6>::set_line_number(ExceptionDetailsBuilder::<2>::set_text(ExceptionDetailsBuilder::<0>::set_exception_id(&mut rt::scoped(ExceptionDetails::create()).0, V8InspectorImpl::next_exception_id((*this).m_inspector) as i32), &raw const exception_details_text), if stack.to_bool() && !{
            let object = stack.arrow() as *const V8StackTraceImpl;
            ((**(object as *const *const V8StackTraceImplVtable)).is_empty)(object)
        } {
            let object = stack.arrow() as *const V8StackTraceImpl;
            ((**(object as *const *const V8StackTraceImplVtable)).top_line_number)(object)
        } else { 0 }), if stack.to_bool() && !{
            let object = stack.arrow() as *const V8StackTraceImpl;
            ((**(object as *const *const V8StackTraceImplVtable)).is_empty)(object)
        } {
            let object = stack.arrow() as *const V8StackTraceImpl;
            ((**(object as *const *const V8StackTraceImplVtable)).top_column_number)(object)
        } else { 0 })));
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::add_exception_to_details(
                t.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                result,
                exception_details.get(),
                &raw const (*this).m_object_group,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                response,
            );
            return;
        }
        if stack.to_bool() {
            ExceptionDetails::set_stack_trace(
                exception_details.arrow(),
                V8StackTraceImpl::build_inspector_object_impl(
                    stack.arrow(),
                    V8InspectorImpl::debugger((*this).m_inspector),
                ),
            );
        }
        if stack.to_bool()
            && !{
                let object = stack.arrow() as *const V8StackTraceImpl;
                ((**(object as *const *const V8StackTraceImplVtable)).is_empty)(object)
            }
        {
            {
                rt::temp!(t, String16);
                ExceptionDetails::set_script_id(exception_details.arrow(), {
                    String16::from_integer(t.p(), {
                        let object = stack.arrow() as *const V8StackTraceImpl;
                        ((**(object as *const *const V8StackTraceImplVtable)).top_script_id)(object)
                    });
                    t.live()
                });
            }
        }
        EvaluateCallback::send_success_evaluate_callback(
            weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
            InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut wrapped_value),
            unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new_move(&raw mut exception_details),
        );
    }
}

impl InjectedScript {
    pub unsafe fn wrap_evaluate_result(
        ret: *mut DispatchResponse,
        this: *mut Self,
        maybe_result_value: MaybeLocal<Value>,
        try_catch: *const TryCatch,
        object_group: *const String16,
        wrap_options: *const WrapOptions,
        throw_on_side_effect: bool,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        exception_details: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let mut result_value = Local::<Value>::new();
        if !TryCatch::has_caught(try_catch) {
            if !MaybeLocal::<Value>::to_local(&raw const maybe_result_value, &raw mut result_value) {
                if !TryCatch::can_continue(try_catch) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                DispatchResponse::internal_error(ret);
                return;
            }
            rt::object!(response = DispatchResponse::success());
            {
                rt::scoped!(
                    OptionalSideEffectCheckScope,
                    side_effect_check_scope = OptionalSideEffectCheckScope::new()
                );
                if throw_on_side_effect {
                    OptionalSideEffectCheckScope::emplace_3::<Isolate>(
                        &raw mut side_effect_check_scope,
                        &mut InspectedContext::isolate((*this).m_context),
                    );
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::wrap_object(t.p(), this, result_value, object_group, wrap_options, result);
                    DispatchResponse::assign_move(response, t.live());
                }
            }
            if DispatchResponse::is_success(response) {
                if {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"console".as_ptr());
                    String16::eq(object_group, t.live())
                } {
                    PersistentBase::<Value>::reset_with_isolate(
                        &raw mut (*this).m_last_evaluation_result.base,
                        InspectedContext::isolate((*this).m_context),
                        &raw const result_value,
                    );
                    PersistentBase::<Value>::annotate_strong_retainer(
                        &raw mut (*this).m_last_evaluation_result.base,
                        GLOBAL_HANDLE_LABEL.p() as *const i8,
                    );
                }
                DispatchResponse::success(ret);
                return;
            }
            if !TryCatch::has_terminated(try_catch) && (!throw_on_side_effect || !TryCatch::has_caught(try_catch)) {
                *ret = DispatchResponse::new_move(response);
                return;
            }
        }
        if TryCatch::has_terminated(try_catch) || !TryCatch::can_continue(try_catch) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let exception = TryCatch::exception(try_catch);
        if !throw_on_side_effect {
            let object = V8InspectorImpl::client(InspectedContext::inspector((*this).m_context));
            ((**(object as *const *const V8InspectorClientVtable)).dispatch_error)(
                object,
                rt::same_bytes(InspectedContext::context((*this).m_context)),
                rt::same_bytes(TryCatch::message(try_catch)),
                rt::same_bytes(exception),
            );
        }
        rt::object!(response = DispatchResponse::success());
        if throw_on_side_effect {
            rt::object!(side_effect_try_catch = TryCatch::construct(InspectedContext::isolate((*this).m_context)));
            {
                rt::object!(
                    side_effect_check_scope =
                        SideEffectCheckScope::construct(InspectedContext::isolate((*this).m_context))
                );
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    rt::temp!(t_3, WrapOptions);
                    rt::temp!(t_4, DispatchResponse);
                    Self::wrap_object(
                        t_4.p(),
                        this,
                        exception,
                        object_group,
                        {
                            if Value::is_native_error(Local::<Value>::arrow(&raw const exception)) {
                                WrapOptions::construct_move(t_3.p(), {
                                    *t.p() = WrapOptions {
                                        mode: WrapMode::IdOnly,
                                        serialization_options: WrapSerializationOptions {
                                            max_depth: MAX_INT,
                                            additional_parameters: Global::<Object>::new(),
                                        },
                                    };
                                    t.live()
                                });
                            } else {
                                WrapOptions::construct_move(t_3.p(), {
                                    *t_2.p() = WrapOptions {
                                        mode: WrapMode::Preview,
                                        serialization_options: WrapSerializationOptions {
                                            max_depth: MAX_INT,
                                            additional_parameters: Global::<Object>::new(),
                                        },
                                    };
                                    t_2.live()
                                });
                            }
                            t_3.live()
                        },
                        result,
                    );
                    DispatchResponse::assign_move(response, t_4.live());
                }
            }
            if !DispatchResponse::is_success(response) {
                if TryCatch::has_caught(side_effect_try_catch) {
                    rt::object!(
                        side_effect_check_scope =
                            SideEffectCheckScope::construct(InspectedContext::isolate((*this).m_context))
                    );
                    {
                        rt::temp!(t, WrapOptions);
                        rt::temp!(t_2, WrapOptions);
                        rt::temp!(t_3, DispatchResponse);
                        Self::wrap_object(
                            t_3.p(),
                            this,
                            TryCatch::exception(side_effect_try_catch),
                            object_group,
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
                            result,
                        );
                        DispatchResponse::assign_move(response, t_3.live());
                    }
                    if !DispatchResponse::is_success(response) {
                        *ret = DispatchResponse::new_move(response);
                        return;
                    }
                    Self::create_exception_details(ret, this, side_effect_try_catch, object_group, exception_details);
                    return;
                }
                if TryCatch::has_terminated(side_effect_try_catch) || !TryCatch::can_continue(side_effect_try_catch) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                *ret = DispatchResponse::new_move(response);
                return;
            }
        } else {
            {
                rt::temp!(t, WrapOptions);
                rt::temp!(t_2, WrapOptions);
                rt::temp!(t_3, WrapOptions);
                rt::temp!(t_4, DispatchResponse);
                Self::wrap_object(
                    t_4.p(),
                    this,
                    exception,
                    object_group,
                    {
                        if Value::is_native_error(Local::<Value>::arrow(&raw const exception)) {
                            WrapOptions::construct_move(t_3.p(), {
                                *t.p() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::<Object>::new(),
                                    },
                                };
                                t.live()
                            });
                        } else {
                            WrapOptions::construct_move(t_3.p(), {
                                *t_2.p() = WrapOptions {
                                    mode: WrapMode::Preview,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::<Object>::new(),
                                    },
                                };
                                t_2.live()
                            });
                        }
                        t_3.live()
                    },
                    result,
                );
                DispatchResponse::assign_move(response, t_4.live());
            }
            if !DispatchResponse::is_success(response) {
                *ret = DispatchResponse::new_move(response);
                return;
            }
        }
        {
            rt::temp!(t, DispatchResponse);
            Self::create_exception_details(t.p(), this, try_catch, object_group, exception_details);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        DispatchResponse::success(ret);
    }
}

impl InjectedScriptScope {
    pub unsafe fn ignore_exceptions_and_mute_console(this: *mut Self) {
        (*this).m_ignore_exceptions_and_mute_console = true;
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).mute_metrics)(object, (*this).m_context_group_id);
        V8InspectorImpl::mute_exceptions((*this).m_inspector, (*this).m_context_group_id);
        (*this).m_previous_pause_on_exceptions_state =
            Self::set_pause_on_exceptions_state(this, ExceptionBreakState::NoBreakOnException);
    }

    pub unsafe fn pretend_user_gesture(this: *mut Self) {
        (*this).m_user_gesture = true;
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).begin_user_gesture)(object);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(INJECTED_SCRIPT_SCOPE_VTABLE);
        if TryCatch::has_terminated(&raw const (*this).m_try_catch) {
            V8Debugger::report_termination(V8InspectorImpl::debugger((*this).m_inspector));
        }
        if (*this).m_ignore_exceptions_and_mute_console {
            Self::set_pause_on_exceptions_state(this, (*this).m_previous_pause_on_exceptions_state);
            let object = V8InspectorImpl::client((*this).m_inspector);
            ((**(object as *const *const V8InspectorClientVtable)).unmute_metrics)(object, (*this).m_context_group_id);
            V8InspectorImpl::unmute_exceptions((*this).m_inspector, (*this).m_context_group_id);
        }
        if (*this).m_user_gesture {
            let object = V8InspectorImpl::client((*this).m_inspector);
            ((**(object as *const *const V8InspectorClientVtable)).end_user_gesture)(object);
        }
        Self::cleanup(this);
        unique_ptr::<CommandLineAPIScope, default_delete<CommandLineAPIScope>>::destroy_2::<()>(
            &raw mut (*this).m_command_line_api_scope,
        );
        TryCatch::destroy(&raw mut (*this).m_try_catch);
        HandleScope::destroy(&raw mut (*this).m_handle_scope);
        <shared_ptr<InspectedContext>>::destroy(&raw mut (*this).m_inspected_context);
        <shared_ptr<InjectedScript>>::destroy(&raw mut (*this).m_injected_script);
    }
}

impl InjectedScript {
    pub unsafe fn bind_object(ret: *mut String16, this: *mut Self, value: Local<Value>, group_name: *const String16) {
        if (*this).m_last_bound_object_id <= 0 {
            (*this).m_last_bound_object_id = 1;
        }
        let id = (*this).m_last_bound_object_id;
        (*this).m_last_bound_object_id = id.wrapping_add(1);
        PersistentBase::<Value>::reset_with_isolate(
            UnorderedMapValueGlobal::index_copy(&raw mut (*this).m_id_to_wrapped_object, &raw const id)
                as *mut PersistentBase<Value>,
            InspectedContext::isolate((*this).m_context),
            &raw const value,
        );
        PersistentBase::<Value>::annotate_strong_retainer(
            UnorderedMapValueGlobal::index_copy(&raw mut (*this).m_id_to_wrapped_object, &raw const id)
                as *mut PersistentBase<Value>,
            GLOBAL_HANDLE_LABEL.p() as *const i8,
        );
        if !String16::is_empty(group_name) && id > 0 {
            String16::assign(
                UnorderedMapString16::index_copy_2(&raw mut (*this).m_id_to_object_group_name, &raw const id),
                group_name,
            );
            vector::<i32, allocator<i32>>::push_back_copy(
                UnorderedMapI32VectorString16::index_copy(&raw mut (*this).m_name_to_object_group, group_name),
                id,
            );
        }
        RemoteObjectId::serialize(ret, Self::isolate_id(this), InspectedContext::context_id((*this).m_context), id);
    }
}
