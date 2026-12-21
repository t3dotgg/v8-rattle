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
        mut session: Ptr<V8InspectorSessionImpl>,
        context: Local<Context>,
        value: Local<Value>,
        mut execution_context_id: i32,
        object_group: Ptr<String16>,
        mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
        mut repl_mode: bool,
        mut callback: weak_ptr<EvaluateCallback>,
    ) {
        let _wrap_options = rt::guard(wrap_options.p());
        let _callback = rt::guard(callback.p());
        rt::object!(scope = InjectedScriptContextScope::construct(session, execution_context_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            return;
        }
        let mut resolver = Local::<PromiseResolver>::new();
        let mut promise: Local<Promise> = if value.is_promise() {
            // If value is a promise, we can chain the handlers directly onto `value`.
            value.as_promise()
        } else {
            // Otherwise we do `Promise.resolve(value)`.
            check!(!repl_mode, c"!replMode");
            if !PromiseResolver::make(context).to_local(resolver.p()) {
                {
                    let a = weak_ptr::new_copy(callback);
                    let a_2 = scope.injected_script();
                    rt::object!(t = DispatchResponse::internal_error());
                    EvaluateCallback::send_failure_evaluate_callback(a, a_2, t);
                }
                return;
            }
            if !resolver.resolve(context, value).from_maybe(Ptr::to(&mut false)) {
                {
                    let a = weak_ptr::new_copy(callback);
                    let a_2 = scope.injected_script();
                    rt::object!(t = DispatchResponse::internal_error());
                    EvaluateCallback::send_failure_evaluate_callback(a, a_2, t);
                }
                return;
            }
            resolver.get_promise()
        };
        let inspector = session.inspector();
        let handler_id = inspector.promise_handler_tracker().create(
            session.p(),
            execution_context_id.p(),
            object_group,
            wrap_options.p(),
            repl_mode.p(),
            callback.p(),
            promise.p(),
        );
        let data = Number::make_f64(inspector.isolate(), handler_id as f64);
        let then_callback_function = Ptr::to(&mut Function::make(
            context,
            Some(Self::then_callback_c),
            Local::from_local_number(data),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        let catch_callback_function = Ptr::to(&mut Function::make(
            context,
            Some(Self::catch_callback_c),
            Local::from_local_number(data),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        if promise.then_with_on_rejected(context, then_callback_function, catch_callback_function).is_empty() {
            // Re-initialize after returning from JS.
            rt::object!(DispatchResponse, new_response = scope.initialize());
            if !new_response.is_success() {
                return;
            }
            let a = weak_ptr::new_copy(callback);
            let a_2 = scope.injected_script();
            rt::object!(t = DispatchResponse::internal_error());
            EvaluateCallback::send_failure_evaluate_callback(a, a_2, t);
        }
    }

    pub unsafe extern "C" fn then_callback_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::then_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn catch_callback_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::catch_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn make_weak(&self, id: isize) {
        if self.m_is_active || self.m_evaluation_result.is_empty() || self.m_evaluation_result.is_weak() {
            return;
        }
        self.m_evaluation_result.set_weak_with_parameter(
            Ptr::new(id as usize as *mut isize),
            Some(Self::cleanup_plain),
            WeakCallbackType::Parameter,
        );
    }

    #[inline]
    pub unsafe fn catch_callback_local(&self, result: Local<Value>) {
        self.m().m_is_active = true;
        // Hold strongly onto m_evaluationResult now to prevent `cleanup` from
        // running in case any code below triggers GC.
        if self.m_evaluation_result.is_weak() {
            self.m_evaluation_result.clear_weak();
        }
        let session = self.m_inspector.session_by_id(self.m_context_group_id, self.m_session_id);
        if session.is_null() {
            return;
        }
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(session));
        rt::object!(scope = InjectedScriptContextScope::construct(session, self.m_execution_context_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            return;
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = scope.injected_script().wrap_object(
                    result,
                    self.m_object_group.p(),
                    self.m_wrap_options.deref(),
                    wrapped_value.p()
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::new_copy(self.m_callback),
                scope.injected_script(),
                response,
            );
            return;
        }
        let isolate = session.inspector().isolate();
        let maybe_message: MaybeLocal<Message> = if self.m_evaluation_result.is_empty() {
            MaybeLocal::<Message>::new()
        } else {
            get_message_from_promise(self.m_evaluation_result.get(isolate))
        };
        let mut message = Local::<Message>::new();
        // In case a MessageObject was attached to the rejected promise, we
        // construct the exception details from the message object. Otherwise
        // we try to capture a fresh stack trace.
        if maybe_message.to_local(message.p()) {
            let exception = result;
            let object = session.inspector().client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).dispatch_error)(
                object.raw(),
                rt::same_bytes(scope.context()),
                rt::same_bytes(message),
                rt::same_bytes(exception),
            );
            rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
            {
                rt::object!(
                    DispatchResponse,
                    t = scope.injected_script().create_exception_details_message(
                        message,
                        exception,
                        self.m_object_group.p(),
                        exception_details.p()
                    )
                );
                response.assign_move(t);
            }
            if !response.is_success() {
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::new_copy(self.m_callback),
                    scope.injected_script(),
                    response,
                );
                return;
            }
            EvaluateCallback::send_success_evaluate_callback(
                weak_ptr::new_copy(self.m_callback),
                scope.injected_script(),
                unique_ptr::new_move(wrapped_value.p()),
                unique_ptr::new_move(exception_details.p()),
            );
            return;
        }
        rt::scoped!(String16, message_string = String16::new());
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack = unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::new());
        if result.is_native_error() {
            let mut detail = Local::<String>::new();
            if result.to_detail_string(isolate.get_current_context()).to_local(detail.p()) {
                rt::object!(String16, t = to_protocol_string(isolate, detail));
                rt::object!(String16, t_2 = add(c" ".p(), t));
                message_string.assign_move(t_2);
            }
            let stack_trace = Exception::get_stack_trace(result);
            if !stack_trace.base.is_empty() {
                stack.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(self.m_inspector.debugger().create_stack_trace(stack_trace)).0,
                ));
            }
        }
        if !stack.to_bool() {
            stack.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(self.m_inspector.debugger().capture_stack_trace(true)).0,
            ));
        }
        // REPL mode implicitly handles the script like an async function.
        // Do not prepend the '(in promise)' prefix for these exceptions since that
        // would be confusing for the user. The stringified error is part of the
        // exception and does not need to be added in REPL mode, otherwise it would
        // be printed twice.
        let mut exception_details_text = rt::room!(String16);
        if self.m_repl_mode {
            exception_details_text.construct_from_str(c"Uncaught".p());
        } else {
            add(exception_details_text.p(), c"Uncaught (in promise)".p(), message_string.p());
        }
        let _exception_details_text = rt::guard(exception_details_text.p());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = Ptr::to(&mut rt::scoped(ExceptionDetails::create()).0).set_exception_id(self.m_inspector.next_exception_id() as i32).set_text(exception_details_text.p()).set_line_number(if stack.to_bool() && !{
            let object = stack.arrow();
            ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).is_empty)(object.raw())
        } {
            let object = stack.arrow();
            ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).top_line_number)(object.raw())
        } else { 0 }).set_column_number(if stack.to_bool() && !{
            let object = stack.arrow();
            ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).is_empty)(object.raw())
        } {
            let object = stack.arrow();
            ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).top_column_number)(object.raw())
        } else { 0 }).build());
        {
            rt::object!(
                DispatchResponse,
                t = scope.injected_script().add_exception_to_details(
                    result,
                    exception_details.get(),
                    self.m_object_group.p()
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::new_copy(self.m_callback),
                scope.injected_script(),
                response,
            );
            return;
        }
        if stack.to_bool() {
            exception_details.set_stack_trace(stack.build_inspector_object_impl(self.m_inspector.debugger()));
        }
        if stack.to_bool()
            && !{
                let object = stack.arrow();
                ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).is_empty)(object.raw())
            }
        {
            rt::temp!(t, String16);
            exception_details.set_script_id({
                let object = stack.arrow();
                String16::from_integer(
                    t.p(),
                    ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).top_script_id)(object.raw()),
                );
                t.live()
            });
        }
        EvaluateCallback::send_success_evaluate_callback(
            weak_ptr::new_copy(self.m_callback),
            scope.injected_script(),
            unique_ptr::new_move(wrapped_value.p()),
            unique_ptr::new_move(exception_details.p()),
        );
    }
}

impl InjectedScript {
    pub unsafe fn wrap_evaluate_result(
        &self,
        ret: Ptr<DispatchResponse>,
        maybe_result_value: MaybeLocal<Value>,
        try_catch: Ptr<TryCatch>,
        object_group: Ptr<String16>,
        wrap_options: Ptr<WrapOptions>,
        throw_on_side_effect: bool,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
        exception_details: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        let mut result_value = Local::<Value>::new();
        if !try_catch.has_caught() {
            if !maybe_result_value.to_local(result_value.p()) {
                if !try_catch.can_continue() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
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
                    side_effect_check_scope
                        .emplace_with_arg_2::<Ptr<Isolate>, Ptr<Isolate>>(Ptr::to(&mut self.m_context.isolate()));
                }
                rt::object!(DispatchResponse, t = self.wrap_object(result_value, object_group, wrap_options, result));
                response.assign_move(t);
            }
            if response.is_success() {
                if {
                    rt::object!(t = String16::construct_from_str(c"console".p()));
                    (*object_group).eq(t)
                } {
                    self.m_last_evaluation_result.reset_with_isolate(self.m_context.isolate(), result_value.p());
                    self.m_last_evaluation_result.annotate_strong_retainer(GLOBAL_HANDLE_LABEL.p().cast());
                }
                DispatchResponse::success(ret);
                return;
            }
            if !try_catch.has_terminated() && (!throw_on_side_effect || !try_catch.has_caught()) {
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
        }
        if try_catch.has_terminated() || !try_catch.can_continue() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Execution was terminated".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let exception = try_catch.exception();
        if !throw_on_side_effect {
            let object = self.m_context.inspector().client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).dispatch_error)(
                object.raw(),
                rt::same_bytes(self.m_context.context()),
                rt::same_bytes(try_catch.message()),
                rt::same_bytes(exception),
            );
        }
        rt::object!(response = DispatchResponse::success());
        if throw_on_side_effect {
            rt::object!(side_effect_try_catch = TryCatch::construct(self.m_context.isolate()));
            {
                rt::object!(side_effect_check_scope = SideEffectCheckScope::construct(self.m_context.isolate()));
                rt::temp!(t, WrapOptions);
                rt::temp!(t_2, WrapOptions);
                rt::temp!(t_3, WrapOptions);
                rt::object!(
                    DispatchResponse,
                    t_4 = self.wrap_object(
                        exception,
                        object_group,
                        {
                            if exception.is_native_error() {
                                *t.p().m() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::new(),
                                    },
                                };
                                t_3.p().construct_move(t.live());
                            } else {
                                *t_2.p().m() = WrapOptions {
                                    mode: WrapMode::Preview,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::new(),
                                    },
                                };
                                t_3.p().construct_move(t_2.live());
                            }
                            t_3.live()
                        },
                        result
                    )
                );
                response.assign_move(t_4);
            }
            if !response.is_success() {
                if side_effect_try_catch.has_caught() {
                    rt::object!(side_effect_check_scope = SideEffectCheckScope::construct(self.m_context.isolate()));
                    {
                        let a = side_effect_try_catch.exception();
                        rt::scoped!(
                            WrapOptions,
                            t = WrapOptions {
                                mode: WrapMode::IdOnly,
                                serialization_options: WrapSerializationOptions {
                                    max_depth: MAX_INT,
                                    additional_parameters: Global::new()
                                }
                            }
                        );
                        rt::object!(t_2 = WrapOptions::construct_move(t.p()));
                        rt::object!(DispatchResponse, t_3 = self.wrap_object(a, object_group, t_2, result));
                        response.assign_move(t_3);
                    }
                    if !response.is_success() {
                        *ret.m() = DispatchResponse::new_move(response);
                        return;
                    }
                    self.create_exception_details(ret, side_effect_try_catch, object_group, exception_details);
                    return;
                }
                if side_effect_try_catch.has_terminated() || !side_effect_try_catch.can_continue() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
        } else {
            {
                rt::temp!(t, WrapOptions);
                rt::temp!(t_2, WrapOptions);
                rt::temp!(t_3, WrapOptions);
                rt::object!(
                    DispatchResponse,
                    t_4 = self.wrap_object(
                        exception,
                        object_group,
                        {
                            if exception.is_native_error() {
                                *t.p().m() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::new(),
                                    },
                                };
                                t_3.p().construct_move(t.live());
                            } else {
                                *t_2.p().m() = WrapOptions {
                                    mode: WrapMode::Preview,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::new(),
                                    },
                                };
                                t_3.p().construct_move(t_2.live());
                            }
                            t_3.live()
                        },
                        result
                    )
                );
                response.assign_move(t_4);
            }
            if !response.is_success() {
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
        }
        {
            rt::object!(
                DispatchResponse,
                t = self.create_exception_details(try_catch, object_group, exception_details)
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        DispatchResponse::success(ret);
    }
}

impl InjectedScriptScope {
    pub unsafe fn ignore_exceptions_and_mute_console(&self) {
        self.m().m_ignore_exceptions_and_mute_console = true;
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).mute_metrics)(object.raw(), self.m_context_group_id);
        self.m_inspector.mute_exceptions(self.m_context_group_id);
        self.m().m_previous_pause_on_exceptions_state =
            self.set_pause_on_exceptions_state(ExceptionBreakState::NoBreakOnException);
    }

    pub unsafe fn pretend_user_gesture(&self) {
        self.m().m_user_gesture = true;
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).begin_user_gesture)(object.raw());
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INJECTED_SCRIPT_SCOPE_VTABLE));
        if self.m_try_catch.has_terminated() {
            self.m_inspector.debugger().report_termination();
        }
        if self.m_ignore_exceptions_and_mute_console {
            self.set_pause_on_exceptions_state(self.m_previous_pause_on_exceptions_state);
            let object = self.m_inspector.client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).unmute_metrics)(object.raw(), self.m_context_group_id);
            self.m_inspector.unmute_exceptions(self.m_context_group_id);
        }
        if self.m_user_gesture {
            let object = self.m_inspector.client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).end_user_gesture)(object.raw());
        }
        self.cleanup();
        self.m_command_line_api_scope.destroy::<(), (), (), ()>();
        self.m_try_catch.destroy();
        self.m_handle_scope.destroy();
        self.m_inspected_context.destroy();
        self.m_injected_script.destroy();
    }
}
