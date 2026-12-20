// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger.cc, src/inspector/v8-debugger.h
// What libv8.so has in another form than src/inspector/v8_debugger.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;
use crate::include::v8_microtask_queue::MicrotaskQueueVtable;
use crate::src::inspector::v8_inspector_impl::V8InspectorImplVtable;

impl V8Debugger {
    pub unsafe extern "C" fn near_heap_limit_callback_c(p0: *mut rt::c_void, p1: usize, p2: usize) -> usize {
        Self::near_heap_limit_callback(p0, p1, p2)
    }

    pub unsafe extern "C" fn terminate_execution_completed_callback_c(p0: *mut Isolate) {
        Self::terminate_execution_completed_callback(p0)
    }
}

impl MatchPrototypePredicate {
    #[inline]
    pub unsafe fn filter(this: *mut Self, object: Local<Object>) -> bool {
        if Value::is_module_namespace_object(Local::<Object>::arrow(&raw const object) as *const Value) {
            return false;
        }
        let mut object_context = Local::<Context>::new();
        if !MaybeLocal::<Context>::to_local(&get_creation_context(object), &raw mut object_context) {
            return false;
        }
        if Local::<Context>::ne(&raw const object_context, &raw const (*this).m_context) {
            return false;
        }
        let object_2 = V8InspectorImpl::client((*this).m_inspector);
        if !((**(object_2 as *const *const V8InspectorClientVtable)).is_inspectable_heap_object)(
            object_2,
            rt::same_bytes(object),
        ) {
            return false;
        }
        // Get prototype chain for current object until first visited prototype.
        let mut prototype = Object::get_prototype(Local::<Object>::arrow(&raw const object));
        while Value::is_object(Local::<Value>::arrow(&raw const prototype)) {
            if Local::<Value>::eq::<Value>(&raw const (*this).m_prototype, &raw const prototype) {
                return true;
            }
            prototype = Object::get_prototype(Local::<Object>::arrow(&prototype.as_()));
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchPrototypePredicateVtable {
    pub destroy: unsafe extern "C" fn(*mut MatchPrototypePredicate),
    pub delete: unsafe extern "C" fn(*mut MatchPrototypePredicate),
    pub filter: unsafe extern "C" fn(*mut MatchPrototypePredicate, usize) -> bool,
}

unsafe extern "C" fn match_prototype_predicate_vtable_destroy(p0: *mut MatchPrototypePredicate) {
    MatchPrototypePredicate::destroy(p0)
}

unsafe extern "C" fn match_prototype_predicate_vtable_delete(p0: *mut MatchPrototypePredicate) {
    MatchPrototypePredicate::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn match_prototype_predicate_vtable_filter(p0: *mut MatchPrototypePredicate, p1: usize) -> bool {
    MatchPrototypePredicate::filter(p0, rt::same_bytes(p1))
}

pub static MATCH_PROTOTYPE_PREDICATE_VTABLE: rt::Const<(rt::VTable<MatchPrototypePredicateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatchPrototypePredicateVtable {
            destroy: match_prototype_predicate_vtable_destroy,
            delete: match_prototype_predicate_vtable_delete,
            filter: match_prototype_predicate_vtable_filter,
        },
    },));

impl V8Debugger {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_debug_delegate.vptr = rt::table!(V8_DEBUGGER_VTABLE);
        (*this).base_async_event_delegate.vptr = rt::table!(V8_DEBUGGER_VTABLE, 1);
        Isolate::remove_call_completed_callback(
            (*this).m_isolate,
            Some(Self::terminate_execution_completed_callback_c),
        );
        let microtask_queue = BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::get(
            &raw const (*this).m_terminate_execution_callback_microtask_queue,
        );
        if !microtask_queue.is_null() {
            ((**(microtask_queue as *const *const MicrotaskQueueVtable)).remove_microtasks_completed_callback)(
                microtask_queue,
                Some(Self::terminate_execution_completed_callback_ignoring_data_c),
                microtask_queue as *mut rt::c_void,
            );
        }
        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::clear(
            &raw mut (*this).m_terminate_execution_callback_microtask_queue,
        );
        PersistentBase::<Context>::reset(&raw mut (*this).m_terminate_execution_callback_context.base);
        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::destroy(
            &raw mut (*this).m_terminate_execution_callback_microtask_queue,
        );
        Global::<Context>::destroy(&raw mut (*this).m_terminate_execution_callback_context);
        unique_ptr::<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>::destroy::<(), (), ()>(
            &raw mut (*this).m_terminate_execution_callback,
        );
        UnorderedMapV8DebuggerId::destroy(&raw mut (*this).m_context_group_id_to_debugger_id);
        UnorderedMapAsyncStackTraceUsize::destroy_2(&raw mut (*this).m_stored_stack_traces);
        UnorderedMapI32V8RuntimeAgentImpl::destroy(&raw mut (*this).m_max_call_stack_size_to_capture_map);
        UnorderedMapI32V8DebuggerAgentImpl::destroy(&raw mut (*this).m_max_async_call_stack_depth_map);
        ListAsyncStackTrace::destroy_2(&raw mut (*this).m_all_async_stacks);
        deque::<pair<i32, V8StackTraceId>>::destroy::<12, 12>(&raw mut (*this).m_external_parents);
        UnorderedMapAsyncStackTraceI32::destroy_2(&raw mut (*this).m_async_parents);
        vector::<V8StackTraceId, allocator<V8StackTraceId>>::destroy(&raw mut (*this).m_current_external_parent);
        VectorAsyncStackTrace::destroy_2(&raw mut (*this).m_current_async_parent);
        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::destroy(&raw mut (*this).m_current_tasks);
        UnorderedSetVoid::destroy(&raw mut (*this).m_recurring_tasks);
        UnorderedMapAsyncStackTraceVoid::destroy_2(&raw mut (*this).m_async_task_stacks);
        UnorderedMapStackFrame::destroy_2(&raw mut (*this).m_cached_stack_frames);
        unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::destroy_v8_stack_trace_impl(
            &raw mut (*this).m_continue_to_location_stack,
        );
        String16::destroy(&raw mut (*this).m_continue_to_location_target_call_frames);
        AsyncEventDelegate::destroy(rt::base_after::<DebugDelegate, _, _>(this));
        DebugDelegate::destroy(this as *mut DebugDelegate);
    }

    pub unsafe fn enable(this: *mut Self) {
        let v = (*this).m_enable_count;
        (*this).m_enable_count = v.wrapping_add(1);
        if v != 0 {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        set_debug_delegate((*this).m_isolate, this as *mut DebugDelegate);
        Isolate::add_near_heap_limit_callback(
            (*this).m_isolate,
            Some(Self::near_heap_limit_callback_c),
            this as *mut rt::c_void,
        );
        change_break_on_exception((*this).m_isolate, ExceptionBreakState::NoBreakOnException);
        (*this).m_pause_on_exceptions_state = ExceptionBreakState::NoBreakOnException;
        enter_debugging_for_isolate((*this).m_isolate);
    }

    pub unsafe fn disable(this: *mut Self) {
        if Self::is_paused(this) {
            let mut scheduled_oom_break = (*this).m_scheduled_oom_break;
            let mut has_agent_accepts_pause = false;
            if (*this).m_instrumentation_pause {
                Self::quit_message_loop_if_agents_finished_instrumentation(this);
            } else {
                {
                    rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
                    V8InspectorImpl::for_each_session((*this).m_inspector, (*this).m_paused_context_group_id, {
                        function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<DisableClosure>(
                            t.p(),
                            DisableClosure {
                                scheduled_oom_break: &raw mut scheduled_oom_break,
                                has_agent_accepts_pause: &raw mut has_agent_accepts_pause,
                            },
                        );
                        t.live()
                    });
                }
                if !has_agent_accepts_pause {
                    let object = V8InspectorImpl::client((*this).m_inspector);
                    ((**(object as *const *const V8InspectorClientVtable)).quit_message_loop_on_pause)(object);
                }
            }
        }
        (*this).m_enable_count = (*this).m_enable_count.wrapping_sub(1);
        if (*this).m_enable_count != 0 {
            return;
        }
        Self::clear_continue_to_location(this);
        (*this).m_task_with_scheduled_break = std::ptr::null_mut::<rt::c_void>();
        (*this).m_external_async_task_pause_requested = false;
        (*this).m_task_with_scheduled_break_pause_requested = false;
        (*this).m_pause_on_next_call_requested = false;
        (*this).m_pause_on_async_call = false;
        leave_debugging_for_isolate((*this).m_isolate);
        set_debug_delegate((*this).m_isolate, std::ptr::null_mut::<DebugDelegate>());
        Isolate::remove_near_heap_limit_callback(
            (*this).m_isolate,
            Some(Self::near_heap_limit_callback_c),
            (*this).m_original_heap_limit,
        );
        (*this).m_original_heap_limit = 0;
    }
}

impl V8Debugger {
    pub unsafe fn interrupt_and_break(this: *mut Self, target_context_group_id: i32) {
        // Don't allow nested breaks.
        if Self::is_paused(this) {
            return;
        }
        (*this).m_target_context_group_id = target_context_group_id;
        Isolate::request_interrupt(
            (*this).m_isolate,
            InterruptAndBreakClosure::to_fn(&InterruptAndBreakClosure { _empty: 0 }),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptAndBreakClosure {
    pub _empty: u8,
}

impl InterruptAndBreakClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut Isolate, p2: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, p2);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *mut Isolate, p1: *mut rt::c_void) { Self::__invoke(p0, p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: *mut rt::c_void) {
        break_right_now(isolate, BreakReasons { bits: 128, _of: std::marker::PhantomData });
    }
}

impl V8Debugger {
    pub unsafe fn quit_message_loop_if_agents_finished_instrumentation(this: *mut Self) {
        let mut all_agents_finished_instrumentation = true;
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, (*this).m_paused_context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                    QuitMessageLoopIfAgentsFinishedInstrumentationClosure,
                >(
                    t.p(),
                    QuitMessageLoopIfAgentsFinishedInstrumentationClosure {
                        all_agents_finished_instrumentation: &raw mut all_agents_finished_instrumentation,
                    },
                );
                t.live()
            });
        }
        if all_agents_finished_instrumentation {
            let object = V8InspectorImpl::client((*this).m_inspector);
            ((**(object as *const *const V8InspectorClientVtable)).quit_message_loop_on_pause)(object);
        }
    }
}

impl V8Debugger {
    pub unsafe fn continue_program(this: *mut Self, target_context_group_id: i32, terminate_on_resume: bool) {
        if (*this).m_paused_context_group_id != target_context_group_id {
            return;
        }
        if Self::is_paused(this) {
            if (*this).m_instrumentation_pause {
                Self::quit_message_loop_if_agents_finished_instrumentation(this);
            } else if terminate_on_resume {
                set_terminate_on_resume((*this).m_isolate);
                if (*this).m_terminate_execution_reported {
                    let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
                    let object = V8InspectorImpl::client((*this).m_inspector);
                    let context: Local<Context> = rt::same_bytes(((**(object
                        as *const *const V8InspectorClientVtable))
                        .ensure_default_context_in_group)(
                        object, target_context_group_id
                    ));
                    Self::install_terminate_execution_callbacks(this, context);
                }
                let object = V8InspectorImpl::client((*this).m_inspector);
                ((**(object as *const *const V8InspectorClientVtable)).quit_message_loop_on_pause)(object);
            } else {
                let object = V8InspectorImpl::client((*this).m_inspector);
                ((**(object as *const *const V8InspectorClientVtable)).quit_message_loop_on_pause)(object);
            }
        }
    }

    pub unsafe fn install_terminate_execution_callbacks(this: *mut Self, context: Local<Context>) {
        Isolate::add_call_completed_callback((*this).m_isolate, Some(Self::terminate_execution_completed_callback_c));
        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::clear(
            &raw mut (*this).m_terminate_execution_callback_microtask_queue,
        );
        if !context.base.base.is_empty() {
            PersistentBase::<Context>::reset_with_isolate(
                &raw mut (*this).m_terminate_execution_callback_context.base,
                (*this).m_isolate,
                &raw const context,
            );
            PersistentBase::<Context>::set_weak(&raw mut (*this).m_terminate_execution_callback_context.base);
            let microtask_queue = Context::get_microtask_queue(Local::<Context>::arrow(&raw const context));
            if !microtask_queue.is_null() {
                BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::assign_2(
                    &raw mut (*this).m_terminate_execution_callback_microtask_queue,
                    microtask_queue,
                );
                ((**(microtask_queue as *const *const MicrotaskQueueVtable)).add_microtasks_completed_callback)(
                    microtask_queue,
                    Some(Self::terminate_execution_completed_callback_ignoring_data_c),
                    microtask_queue as *mut rt::c_void,
                );
            }
        }
        (*this).m_terminate_execution_reported = false;
    }

    pub unsafe fn report_termination(this: *mut Self) {
        if (*this).m_terminate_execution_reported {
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        Isolate::remove_call_completed_callback(
            (*this).m_isolate,
            Some(Self::terminate_execution_completed_callback_c),
        );
        let microtask_queue = BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::get(
            &raw const (*this).m_terminate_execution_callback_microtask_queue,
        );
        if !microtask_queue.is_null() {
            ((**(microtask_queue as *const *const MicrotaskQueueVtable)).remove_microtasks_completed_callback)(
                microtask_queue,
                Some(Self::terminate_execution_completed_callback_ignoring_data_c),
                microtask_queue as *mut rt::c_void,
            );
        }
        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::clear(
            &raw mut (*this).m_terminate_execution_callback_microtask_queue,
        );
        Isolate::cancel_terminate_execution((*this).m_isolate);
        PersistentBase::<Context>::reset(&raw mut (*this).m_terminate_execution_callback_context.base);
        (*this).m_terminate_execution_reported = true;
        {
            rt::scoped!(unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>, callback = unique_ptr::<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>::new_move(&raw mut (*this).m_terminate_execution_callback));
            if callback.to_bool() {
                TerminateExecutionCallbackImpl::send_success(callback.arrow() as *mut TerminateExecutionCallbackImpl);
            }
        }
    }

    pub unsafe extern "C" fn terminate_execution_completed_callback_ignoring_data_c(
        p0: *mut Isolate,
        p1: *mut rt::c_void,
    ) {
        Self::terminate_execution_completed_callback_ignoring_data(p0, p1)
    }

    pub unsafe fn terminate_execution_completed_callback_ignoring_data(isolate: *mut Isolate, data: *mut rt::c_void) {
        // Ensure that after every microtask completed callback we remove the
        // callback regardless of how `terminateExecutionCompletedCallback` behaves.
        ((**(data as *const *const MicrotaskQueueVtable)).remove_microtasks_completed_callback)(
            data as *mut MicrotaskQueue,
            Some(Self::terminate_execution_completed_callback_ignoring_data_c),
            data,
        );
        Self::terminate_execution_completed_callback(isolate);
    }

    pub unsafe fn continue_to_location(
        ret: *mut DispatchResponse,
        this: *mut Self,
        target_context_group_id: i32,
        script: *mut V8DebuggerScript,
        mut location: unique_ptr<Debugger::Location, default_delete<Debugger::Location>>,
        target_call_frames: *const String16,
    ) {
        let _location = rt::guard(&raw mut location);
        (*this).m_target_context_group_id = target_context_group_id;
        rt::local!(
            v8_location = Location::construct_with_line_number(
                Debugger::Location::get_line_number(location.arrow()),
                Debugger::Location::get_column_number(location.arrow(), 0)
            )
        );
        if V8DebuggerScript::set_breakpoint(
            script,
            &mut rt::scoped(String16::new()).0,
            v8_location,
            &raw mut (*this).m_continue_to_location_breakpoint_id,
        ) {
            String16::assign(&raw mut (*this).m_continue_to_location_target_call_frames, target_call_frames);
            if {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), *ANY.p());
                String16::ne(&raw const (*this).m_continue_to_location_target_call_frames, t.live())
            } {
                unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move_v8_stack_trace_impl(
                    &raw mut (*this).m_continue_to_location_stack,
                    &mut rt::scoped(V8StackTraceImpl::capture(
                        this,
                        V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE,
                    ))
                    .0,
                );
            }
            Self::continue_program(this, target_context_group_id, false);
            // TODO(kozyatinskiy): Return actual line and column number.
            DispatchResponse::success(ret);
        } else {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Cannot continue to specified location".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }

    pub unsafe fn clear_continue_to_location(this: *mut Self) {
        if (*this).m_continue_to_location_breakpoint_id == NO_BREAKPOINT_ID {
            return;
        }
        remove_breakpoint((*this).m_isolate, (*this).m_continue_to_location_breakpoint_id);
        (*this).m_continue_to_location_breakpoint_id = NO_BREAKPOINT_ID;
        String16::assign_move(
            &raw mut (*this).m_continue_to_location_target_call_frames,
            &mut rt::scoped(String16::new()).0,
        );
        unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::reset_v8_stack_trace_impl(
            &raw mut (*this).m_continue_to_location_stack,
            std::ptr::null_mut::<V8StackTraceImpl>(),
        );
    }

    pub unsafe fn handle_program_break(
        this: *mut Self,
        mut paused_context: Local<Context>,
        mut exception: Local<Value>,
        breakpoint_ids: *const vector<i32, allocator<i32>>,
        mut break_reasons: BreakReasons,
        mut exception_type: ExceptionType,
        mut is_uncaught: bool,
    ) {
        // Don't allow nested breaks.
        if Self::is_paused(this) {
            return;
        }
        let context_group_id = V8InspectorImpl::context_group_id((*this).m_inspector, paused_context);
        if (*this).m_target_context_group_id != 0 && context_group_id != (*this).m_target_context_group_id {
            prepare_step((*this).m_isolate, StepAction::StepOut, false);
            return;
        }
        if (*this).m_task_with_scheduled_break_pause_requested || (*this).m_external_async_task_pause_requested {
            BreakReasons::add(&raw mut break_reasons, BreakReason::AsyncStep);
        }
        if (*this).m_pause_on_next_call_requested {
            BreakReasons::add(&raw mut break_reasons, BreakReason::Agent);
        }
        (*this).m_target_context_group_id = 0;
        (*this).m_pause_on_next_call_requested = false;
        (*this).m_pause_on_async_call = false;
        (*this).m_task_with_scheduled_break = std::ptr::null_mut::<rt::c_void>();
        (*this).m_external_async_task_pause_requested = false;
        (*this).m_task_with_scheduled_break_pause_requested = false;
        let is_oom_break = break_reasons.contains(BreakReason::OOM);
        let mut has_agents = false;
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                    V8DebuggerHandleProgramBreakClosure_2,
                >(
                    t.p(), V8DebuggerHandleProgramBreakClosure_2 { is_oom_break, has_agents: &raw mut has_agents }
                );
                t.live()
            });
        }
        if !has_agents {
            return;
        }
        if vector::<i32, allocator<i32>>::size(breakpoint_ids) == 1
            && *vector::<i32, allocator<i32>>::index(breakpoint_ids, 0) == (*this).m_continue_to_location_breakpoint_id
        {
            rt::object!(context_scope = ContextScope::construct(paused_context));
            if !Self::should_continue_to_current_location(this) {
                return;
            }
        }
        Self::clear_continue_to_location(this);
        (*this).m_paused_context_group_id = context_group_id;
        // Breaks scheduled through an API interrupt (Debugger.pause, OOM) arrive
        // here with JavaScript execution disallowed. Like the pause message loop,
        // the paused and resumed notifications can reach an embedder channel that
        // runs JavaScript.
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct((*this).m_isolate));
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                    V8DebuggerHandleProgramBreakClosure,
                >(
                    t.p(),
                    V8DebuggerHandleProgramBreakClosure {
                        paused_context: &raw mut paused_context,
                        exception: &raw mut exception,
                        breakpoint_ids,
                        exception_type: &raw mut exception_type,
                        is_uncaught: &raw mut is_uncaught,
                        is_oom_break,
                        break_reasons: &raw mut break_reasons,
                    },
                );
                t.live()
            });
        }
        {
            rt::object!(scope = ContextScope::construct(paused_context));
            {
                rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
                V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                    function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                        V8DebuggerHandleProgramBreakClosure_3,
                    >(t.p(), V8DebuggerHandleProgramBreakClosure_3 { _empty: 0 });
                    t.live()
                });
            }
            let object = V8InspectorImpl::client((*this).m_inspector);
            ((**(object as *const *const V8InspectorClientVtable)).run_message_loop_on_pause)(object, context_group_id);
            (*this).m_paused_context_group_id = 0;
        }
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                    V8DebuggerHandleProgramBreakClosure_4,
                >(t.p(), V8DebuggerHandleProgramBreakClosure_4 { _empty: 0 });
                t.live()
            });
        }
        if is_oom_break {
            if (*this).m_scheduled_oom_break {
                Isolate::restore_original_heap_limit((*this).m_isolate);
            }
            (*this).m_scheduled_oom_break = false;
        }
    }
}

impl V8Debugger {
    pub unsafe fn near_heap_limit_callback(
        data: *mut rt::c_void,
        current_heap_limit: usize,
        initial_heap_limit: usize,
    ) -> usize {
        let this_ptr = data as *mut Self;
        if (*this_ptr).m_scheduled_oom_break {
            // nearHeapLimitCallback can arrive multiple times before the interrupt
            // fires.
            return heap_limit_for_debugging(initial_heap_limit);
        }
        (*this_ptr).m_original_heap_limit = current_heap_limit;
        (*this_ptr).m_scheduled_oom_break = true;
        let context = Isolate::get_entered_or_microtask_context((*this_ptr).m_isolate);
        (*this_ptr).m_target_context_group_id = if context.base.base.is_empty() {
            0
        } else {
            V8InspectorImpl::context_group_id((*this_ptr).m_inspector, context)
        };
        Isolate::request_interrupt(
            (*this_ptr).m_isolate,
            NearHeapLimitCallbackClosure::to_fn(&NearHeapLimitCallbackClosure { _empty: 0 }),
            std::ptr::null_mut::<rt::c_void>(),
        );
        heap_limit_for_debugging(initial_heap_limit)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NearHeapLimitCallbackClosure {
    pub _empty: u8,
}

impl NearHeapLimitCallbackClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut Isolate, p2: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, p2);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *mut Isolate, p1: *mut rt::c_void) { Self::__invoke(p0, p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: *mut rt::c_void) {
        // There's a redundancy between setting `m_scheduledOOMBreak` and
        // passing the reason along in `break_right_now`. The
        // `m_scheduledOOMBreak` is used elsewhere, so we cannot remove it. And
        // for being explicit, we still pass the break reason along.
        let delivered = break_right_now(isolate, BreakReasons { bits: 64, _of: std::marker::PhantomData });
        // If the break was dropped (e.g. breaks disabled, ignore_events, or
        // stack overflow), clear m_scheduledOOMBreak so a future
        // near-heap-limit callback can schedule another break attempt.
        if !delivered {
            let inspector = get_inspector(isolate) as *mut V8InspectorImpl;
            if inspector.is_null() {
                return;
            }
            let debugger = V8InspectorImpl::debugger(inspector);
            if (*debugger).m_scheduled_oom_break {
                // restore_original_heap_limit is a no-op in V8, so the limit stays
                // raised.
                Isolate::restore_original_heap_limit(isolate);
                (*debugger).m_scheduled_oom_break = false;
            }
        }
    }
}

impl V8Debugger {
    pub unsafe fn break_on_instrumentation(
        this: *mut Self,
        paused_context: Local<Context>,
        instrumentation_id: i32,
    ) -> ActionAfterInstrumentation {
        // Don't allow nested breaks.
        if Self::is_paused(this) {
            return ActionAfterInstrumentation::PauseIfBreakpointsHit;
        }
        let context_group_id = V8InspectorImpl::context_group_id((*this).m_inspector, paused_context);
        let mut has_agents = false;
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                    V8DebuggerBreakOnInstrumentationClosure,
                >(t.p(), V8DebuggerBreakOnInstrumentationClosure { has_agents: &raw mut has_agents });
                t.live()
            });
        }
        if !has_agents {
            return ActionAfterInstrumentation::PauseIfBreakpointsHit;
        }
        (*this).m_paused_context_group_id = context_group_id;
        (*this).m_instrumentation_pause = true;
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                    V8DebuggerBreakOnInstrumentationClosure_2,
                >(t.p(), V8DebuggerBreakOnInstrumentationClosure_2 { instrumentation_id });
                t.live()
            });
        }
        {
            rt::object!(scope = ContextScope::construct(paused_context));
            let object = V8InspectorImpl::client((*this).m_inspector);
            ((**(object as *const *const V8InspectorClientVtable)).run_message_loop_on_instrumentation_pause)(
                object,
                context_group_id,
            );
        }
        let requested_pause_after_instrumentation = (*this).m_requested_pause_after_instrumentation;
        (*this).m_requested_pause_after_instrumentation = false;
        (*this).m_paused_context_group_id = 0;
        (*this).m_instrumentation_pause = false;
        has_agents = false;
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                    V8DebuggerBreakOnInstrumentationClosure_3,
                >(t.p(), V8DebuggerBreakOnInstrumentationClosure_3 { has_agents: &raw mut has_agents });
                t.live()
            });
        }
        if !has_agents {
            ActionAfterInstrumentation::Continue
        } else if requested_pause_after_instrumentation {
            ActionAfterInstrumentation::Pause
        } else {
            ActionAfterInstrumentation::PauseIfBreakpointsHit
        }
    }
}

impl V8Debugger {
    pub unsafe fn breakpoint_condition_evaluated(
        this: *mut Self,
        context: Local<Context>,
        breakpoint_id: i32,
        exception_thrown: bool,
        exception: Local<Value>,
    ) {
        if !exception_thrown || exception.base.base.is_empty() {
            return;
        }
        let message = create_message_from_exception(Self::isolate(this), exception);
        let origin = Message::get_script_origin(Local::<Message>::arrow(&raw const message));
        rt::scoped!(String16, url = String16::new());
        if Value::is_string(Local::<Value>::arrow(&ScriptOrigin::resource_name(&raw const origin))) {
            {
                rt::temp!(t, String16);
                to_protocol_string(
                    t.p(),
                    Self::isolate(this),
                    ScriptOrigin::resource_name(&raw const origin).as_string(),
                );
                String16::assign_move(&raw mut url, t.live());
            }
        }
        // The message text is prepended to the exception text itself so we don't
        // need to get it from the v8::Message.
        let message_text = StringView::new();
        let detailed_message = StringView::new();
        ((**((*this).m_inspector as *const *const V8InspectorImplVtable)).exception_thrown)(
            (*this).m_inspector,
            rt::same_bytes(context),
            message_text,
            rt::same_bytes(exception),
            detailed_message,
            to_string_view(&raw const url),
            Message::get_line_number(Local::<Message>::arrow(&raw const message), context).from_maybe(&0) as u32,
            Message::get_start_column(Local::<Message>::arrow(&raw const message)).wrapping_add(1) as u32,
            rt::same_bytes(unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::from_unique_ptr::<
                unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
                V8StackTraceImpl,
            >(
                &mut rt::scoped(Self::create_stack_trace(
                    this,
                    Message::get_stack_trace(Local::<Message>::arrow(&raw const message)),
                ))
                .0,
            )),
            ScriptOrigin::script_id(&raw const origin),
        );
    }

    pub unsafe fn set_async_call_stack_depth(this: *mut Self, agent: *mut V8DebuggerAgentImpl, depth: i32) {
        if depth <= 0 {
            UnorderedMapI32V8DebuggerAgentImpl::erase_k(
                &raw mut (*this).m_max_async_call_stack_depth_map,
                &raw const agent,
            );
        } else {
            *UnorderedMapI32V8DebuggerAgentImpl::index_copy_ptr_2::<allocator<HashNodeI32V8DebuggerAgentImpl>>(
                &raw mut (*this).m_max_async_call_stack_depth_map,
                &raw const agent,
            ) = depth;
        }
        let mut max_async_call_stack_depth: i32 = 0;
        let mut begin =
            UnorderedMapI32V8DebuggerAgentImpl::begin_mut(&raw mut (*this).m_max_async_call_stack_depth_map);
        let end = UnorderedMapI32V8DebuggerAgentImpl::end_mut(&raw mut (*this).m_max_async_call_stack_depth_map);
        while !eq::<*mut V8DebuggerAgentImpl, i32>(begin, end) {
            let pair = begin.deref() as *const pair<*mut V8DebuggerAgentImpl, i32>;
            if (*pair).second > max_async_call_stack_depth {
                max_async_call_stack_depth = (*pair).second;
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeI32V8DebuggerAgentImpl>>::inc(&raw mut begin);
        }
        if (*this).m_max_async_call_stack_depth == max_async_call_stack_depth {
            return;
        }
        // TODO(dgozman): ideally, this should be per context group.
        (*this).m_max_async_call_stack_depth = max_async_call_stack_depth;
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).max_async_call_stack_depth_changed)(
            object,
            (*this).m_max_async_call_stack_depth,
        );
        if max_async_call_stack_depth == 0 {
            Self::all_async_tasks_canceled(this);
        }
        set_async_event_delegate((*this).m_isolate, {
            let p_ = if max_async_call_stack_depth != 0 { this } else { std::ptr::null_mut::<Self>() };
            if p_.is_null() {
                std::ptr::null_mut::<AsyncEventDelegate>()
            } else {
                rt::base_after::<DebugDelegate, _, _>(p_)
            }
        });
    }
}
