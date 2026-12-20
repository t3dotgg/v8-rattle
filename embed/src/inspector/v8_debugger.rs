// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger.cc, src/inspector/v8-debugger.h
// What libv8.so has in another form than src/inspector/v8_debugger.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;
use crate::include::v8_microtask_queue::MicrotaskQueueVtable;
use crate::lib::functional::__policy_func;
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
        if Value::is_module_namespace_object(Local::arrow(&raw const object) as *const Value) {
            return false;
        }
        let mut object_context = Local::<Context>::new();
        if !MaybeLocal::to_local(&get_creation_context(object), &raw mut object_context) {
            return false;
        }
        if Local::ne(&raw const object_context, &raw const (*this).m_context) {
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
        let mut prototype = Object::get_prototype(Local::arrow(&raw const object));
        while Value::is_object(Local::arrow(&raw const prototype)) {
            if Local::eq(&raw const (*this).m_prototype, &raw const prototype) {
                return true;
            }
            prototype = Object::get_prototype(Local::arrow(&prototype.as_()));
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
        type_info: ptr::null(),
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
        let microtask_queue = BasicPersistent::get(&raw const (*this).m_terminate_execution_callback_microtask_queue);
        if !microtask_queue.is_null() {
            ((**(microtask_queue as *const *const MicrotaskQueueVtable)).remove_microtasks_completed_callback)(
                microtask_queue,
                Some(Self::terminate_execution_completed_callback_ignoring_data_c),
                microtask_queue as *mut rt::c_void,
            );
        }
        BasicPersistent::clear(&raw mut (*this).m_terminate_execution_callback_microtask_queue);
        PersistentBase::reset(&raw mut (*this).m_terminate_execution_callback_context.base);
        BasicPersistent::destroy(&raw mut (*this).m_terminate_execution_callback_microtask_queue);
        Global::destroy(&raw mut (*this).m_terminate_execution_callback_context);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).m_terminate_execution_callback);
        UnorderedMapV8DebuggerId::destroy(&raw mut (*this).m_context_group_id_to_debugger_id);
        UnorderedMapAsyncStackTraceUsize::destroy_2(&raw mut (*this).m_stored_stack_traces);
        UnorderedMapI32V8RuntimeAgentImpl::destroy(&raw mut (*this).m_max_call_stack_size_to_capture_map);
        UnorderedMapI32V8DebuggerAgentImpl::destroy(&raw mut (*this).m_max_async_call_stack_depth_map);
        ListAsyncStackTrace::destroy_2(&raw mut (*this).m_all_async_stacks);
        deque::destroy::<12, 12>(&raw mut (*this).m_external_parents);
        UnorderedMapAsyncStackTraceI32::destroy_2(&raw mut (*this).m_async_parents);
        vector::destroy(&raw mut (*this).m_current_external_parent);
        VectorAsyncStackTrace::destroy_2(&raw mut (*this).m_current_async_parent);
        vector::destroy(&raw mut (*this).m_current_tasks);
        UnorderedSetVoid::destroy(&raw mut (*this).m_recurring_tasks);
        UnorderedMapAsyncStackTraceVoid::destroy_2(&raw mut (*this).m_async_task_stacks);
        UnorderedMapStackFrame::destroy_2(&raw mut (*this).m_cached_stack_frames);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).m_continue_to_location_stack);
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
                    rt::temp!(
                        t,
                        function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>
                    );
                    V8InspectorImpl::for_each_session((*this).m_inspector, (*this).m_paused_context_group_id, {
                        function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(t.p(), DisableClosure { scheduled_oom_break: &raw mut scheduled_oom_break, has_agent_accepts_pause: &raw mut has_agent_accepts_pause });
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
        (*this).m_task_with_scheduled_break = ptr::null_mut();
        (*this).m_external_async_task_pause_requested = false;
        (*this).m_task_with_scheduled_break_pause_requested = false;
        (*this).m_pause_on_next_call_requested = false;
        (*this).m_pause_on_async_call = false;
        leave_debugging_for_isolate((*this).m_isolate);
        set_debug_delegate((*this).m_isolate, ptr::null_mut());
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
            ptr::null_mut(),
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
    pub unsafe fn __invoke(isolate: *mut Isolate, p2: *mut rt::c_void) { Self::call(ptr::null(), isolate, p2); }

    pub unsafe extern "C" fn __invoke_c(p0: *mut Isolate, p1: *mut rt::c_void) { Self::__invoke(p0, p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: *mut rt::c_void) {
        break_right_now(isolate, BreakReasons { bits: 128, _of: PhantomData });
    }
}

impl V8Debugger {
    pub unsafe fn quit_message_loop_if_agents_finished_instrumentation(this: *mut Self) {
        let mut all_agents_finished_instrumentation = true;
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, (*this).m_paused_context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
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
        BasicPersistent::clear(&raw mut (*this).m_terminate_execution_callback_microtask_queue);
        if !context.base.base.is_empty() {
            PersistentBase::reset_with_isolate(
                &raw mut (*this).m_terminate_execution_callback_context.base,
                (*this).m_isolate,
                &raw const context,
            );
            PersistentBase::set_weak(&raw mut (*this).m_terminate_execution_callback_context.base);
            let microtask_queue = Context::get_microtask_queue(Local::arrow(&raw const context));
            if !microtask_queue.is_null() {
                BasicPersistent::assign_2(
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
        let microtask_queue = BasicPersistent::get(&raw const (*this).m_terminate_execution_callback_microtask_queue);
        if !microtask_queue.is_null() {
            ((**(microtask_queue as *const *const MicrotaskQueueVtable)).remove_microtasks_completed_callback)(
                microtask_queue,
                Some(Self::terminate_execution_completed_callback_ignoring_data_c),
                microtask_queue as *mut rt::c_void,
            );
        }
        BasicPersistent::clear(&raw mut (*this).m_terminate_execution_callback_microtask_queue);
        Isolate::cancel_terminate_execution((*this).m_isolate);
        PersistentBase::reset(&raw mut (*this).m_terminate_execution_callback_context.base);
        (*this).m_terminate_execution_reported = true;
        {
            rt::scoped!(unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>, callback = unique_ptr::new_move(&raw mut (*this).m_terminate_execution_callback));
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
        (*this).m_task_with_scheduled_break = ptr::null_mut();
        (*this).m_external_async_task_pause_requested = false;
        (*this).m_task_with_scheduled_break_pause_requested = false;
        let is_oom_break = break_reasons.contains(BreakReason::OOM);
        let mut has_agents = false;
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                    t.p(),
                    V8DebuggerHandleProgramBreakClosure_2 { is_oom_break, has_agents: &raw mut has_agents },
                );
                t.live()
            });
        }
        if !has_agents {
            return;
        }
        if vector::size(breakpoint_ids) == 1
            && *vector::index(breakpoint_ids, 0) == (*this).m_continue_to_location_breakpoint_id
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
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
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
                rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
                V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                    function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(t.p(), V8DebuggerHandleProgramBreakClosure_3 { _empty: 0 });
                    t.live()
                });
            }
            let object = V8InspectorImpl::client((*this).m_inspector);
            ((**(object as *const *const V8InspectorClientVtable)).run_message_loop_on_pause)(object, context_group_id);
            (*this).m_paused_context_group_id = 0;
        }
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                    t.p(),
                    V8DebuggerHandleProgramBreakClosure_4 { _empty: 0 },
                );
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
            ptr::null_mut(),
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
    pub unsafe fn __invoke(isolate: *mut Isolate, p2: *mut rt::c_void) { Self::call(ptr::null(), isolate, p2); }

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
        let delivered = break_right_now(isolate, BreakReasons { bits: 64, _of: PhantomData });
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
    pub unsafe fn script_compiled(this: *mut Self, mut script: Local<Script>, has_compile_error: bool) {
        if (*this).m_ignore_script_parsed_events_counter != 0 {
            return;
        }
        if !Isolate::in_context((*this).m_isolate) {
            return;
        }
        let context_id = InspectedContext::context_id_with_context(Isolate::get_current_context((*this).m_isolate));
        if context_id == 0 {
            return;
        }
        let isolate = (*this).m_isolate;
        let client = V8InspectorImpl::client((*this).m_inspector);
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session(
                (*this).m_inspector,
                V8InspectorImpl::context_group_id_i32((*this).m_inspector, context_id),
                {
                    function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(t.p(), ScriptCompiledClosure { isolate, script: &raw mut script, has_compile_error, context_id, client });
                    t.live()
                },
            );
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
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                    t.p(),
                    V8DebuggerBreakOnInstrumentationClosure { has_agents: &raw mut has_agents },
                );
                t.live()
            });
        }
        if !has_agents {
            return ActionAfterInstrumentation::PauseIfBreakpointsHit;
        }
        (*this).m_paused_context_group_id = context_group_id;
        (*this).m_instrumentation_pause = true;
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                    t.p(),
                    V8DebuggerBreakOnInstrumentationClosure_2 { instrumentation_id },
                );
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
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                    t.p(),
                    V8DebuggerBreakOnInstrumentationClosure_3 { has_agents: &raw mut has_agents },
                );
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
    pub unsafe fn is_function_blackboxed(
        this: *mut Self,
        script: Local<Script>,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        let context_group_id = Self::current_context_group_id(this);
        if context_group_id == 0 {
            return false;
        }
        let mut has_agents = false;
        let mut all_blackboxed = true;
        rt::object!(script_id = String16::from_integer(Script::id(Local::arrow(&raw const script))));
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                    t.p(),
                    IsFunctionBlackboxedClosure {
                        has_agents: &raw mut has_agents,
                        all_blackboxed: &raw mut all_blackboxed,
                        script_id,
                        start,
                        end,
                    },
                );
                t.live()
            });
        }
        has_agents && all_blackboxed
    }
}

impl V8Debugger {
    pub unsafe fn should_be_skipped(this: *mut Self, script: Local<Script>, line: i32, column: i32) -> bool {
        let context_group_id = Self::current_context_group_id(this);
        if context_group_id == 0 {
            return false;
        }
        let mut has_agents = false;
        let mut all_should_be_skipped = true;
        rt::object!(script_id = String16::from_integer(Script::id(Local::arrow(&raw const script))));
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                    t.p(),
                    ShouldBeSkippedClosure {
                        has_agents: &raw mut has_agents,
                        all_should_be_skipped: &raw mut all_should_be_skipped,
                        script_id,
                        line,
                        column,
                    },
                );
                t.live()
            });
        }
        has_agents && all_should_be_skipped
    }
}

impl V8Debugger {
    pub unsafe fn should_enter_function(
        this: *mut Self,
        script: Local<Script>,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        let context_group_id = Self::current_context_group_id(this);
        if context_group_id == 0 {
            return false;
        }
        let mut should_enter = false;
        rt::object!(script_id = String16::from_integer(Script::id(Local::arrow(&raw const script))));
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                    t.p(),
                    ShouldEnterFunctionClosure { should_enter: &raw mut should_enter, script_id, start, end },
                );
                t.live()
            });
        }
        should_enter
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
        let origin = Message::get_script_origin(Local::arrow(&raw const message));
        rt::scoped!(String16, url = String16::new());
        if Value::is_string(Local::arrow(&ScriptOrigin::resource_name(&raw const origin))) {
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
            Message::get_line_number(Local::arrow(&raw const message), context).from_maybe(&0) as u32,
            Message::get_start_column(Local::arrow(&raw const message)).wrapping_add(1) as u32,
            rt::same_bytes(unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::from_unique_ptr(
                &mut rt::scoped(Self::create_stack_trace(
                    this,
                    Message::get_stack_trace(Local::arrow(&raw const message)),
                ))
                .0,
            )),
            ScriptOrigin::script_id(&raw const origin),
        );
    }

    pub unsafe fn set_async_call_stack_depth(this: *mut Self, agent: *mut V8DebuggerAgentImpl, depth: i32) {
        if depth <= 0 {
            UnorderedMapI32V8DebuggerAgentImpl::erase_value(
                &raw mut (*this).m_max_async_call_stack_depth_map,
                &raw const agent,
            );
        } else {
            *UnorderedMapI32V8DebuggerAgentImpl::index_copy_ptr(
                &raw mut (*this).m_max_async_call_stack_depth_map,
                &raw const agent,
            ) = depth;
        }
        let mut max_async_call_stack_depth: i32 = 0;
        let mut begin =
            UnorderedMapI32V8DebuggerAgentImpl::begin_mut(&raw mut (*this).m_max_async_call_stack_depth_map);
        let end = UnorderedMapI32V8DebuggerAgentImpl::end_mut(&raw mut (*this).m_max_async_call_stack_depth_map);
        while !eq(begin, end) {
            let pair = begin.deref() as *const pair<*mut V8DebuggerAgentImpl, i32>;
            if (*pair).second > max_async_call_stack_depth {
                max_async_call_stack_depth = (*pair).second;
            }
            __hash_map_iterator::inc(&raw mut begin);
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
            let p_ = if max_async_call_stack_depth != 0 { this } else { ptr::null_mut::<Self>() };
            if p_.is_null() { ptr::null_mut() } else { rt::base_after::<DebugDelegate, _, _>(p_) }
        });
    }
}

impl V8Debugger {
    pub unsafe fn capture_stack_trace(
        this: *mut Self,
        full_stack: bool,
    ) -> unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>> {
        let context_group_id = Self::current_context_group_id(this);
        if context_group_id == 0 {
            return unique_ptr::from_mutrtcvoid(ptr::null_mut());
        }
        let mut stack_size: i32 = 1;
        if full_stack {
            stack_size = V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE;
        } else {
            {
                rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
                V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                    function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(t.p(), CaptureStackTraceClosure { this_: this, stack_size: &raw mut stack_size });
                    t.live()
                });
            }
        }
        V8StackTraceImpl::capture(this, stack_size)
    }
}
