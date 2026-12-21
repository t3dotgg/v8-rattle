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
        Self::near_heap_limit_callback(Ptr::new(p0), p1, p2)
    }

    pub unsafe extern "C" fn terminate_execution_completed_callback_c(p0: *mut Isolate) {
        Self::terminate_execution_completed_callback(Ptr::new(p0))
    }
}

impl MatchPrototypePredicate {
    #[inline]
    pub unsafe fn filter(&self, object: Local<Object>) -> bool {
        if object.is_module_namespace_object() {
            return false;
        }
        let mut object_context = Local::<Context>::new();
        if !get_creation_context(object).to_local(object_context.p()) {
            return false;
        }
        if object_context.ne(self.m_context.p()) {
            return false;
        }
        let object_2 = self.m_inspector.client();
        if !((*object_2.cast::<Ptr<V8InspectorClientVtable>>()).is_inspectable_heap_object)(
            object_2.raw(),
            rt::same_bytes(object),
        ) {
            return false;
        }
        // Get prototype chain for current object until first visited prototype.
        let mut prototype = object.get_prototype();
        while prototype.is_object() {
            if self.m_prototype.eq(prototype.p()) {
                return true;
            }
            prototype = prototype.as_().get_prototype();
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchPrototypePredicateVtable {
    pub destroy: unsafe extern "C" fn(*mut MatchPrototypePredicate),
    pub delete: unsafe extern "C" fn(*mut MatchPrototypePredicate),
    pub filter: unsafe extern "C" fn(*mut MatchPrototypePredicate, u64) -> bool,
}

unsafe extern "C" fn match_prototype_predicate_vtable_destroy(p0: *mut MatchPrototypePredicate) { (*p0).destroy() }

unsafe extern "C" fn match_prototype_predicate_vtable_delete(p0: *mut MatchPrototypePredicate) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn match_prototype_predicate_vtable_filter(p0: *mut MatchPrototypePredicate, p1: u64) -> bool {
    (*p0).filter(rt::same_bytes(p1))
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_DEBUGGER_VTABLE));
        self.m().base_async_event_delegate.vptr = Ptr::new(rt::table!(V8_DEBUGGER_VTABLE, 1));
        self.m_isolate.remove_call_completed_callback(Some(Self::terminate_execution_completed_callback_c));
        let microtask_queue = self.m_terminate_execution_callback_microtask_queue.get();
        if !microtask_queue.is_null() {
            ((*microtask_queue.cast::<Ptr<MicrotaskQueueVtable>>()).remove_microtasks_completed_callback)(
                microtask_queue.raw(),
                Some(Self::terminate_execution_completed_callback_ignoring_data_c),
                microtask_queue.raw() as *mut rt::c_void,
            );
        }
        self.m_terminate_execution_callback_microtask_queue.clear();
        self.m_terminate_execution_callback_context.reset();
        self.m_terminate_execution_callback_microtask_queue.destroy();
        self.m_terminate_execution_callback_context.destroy();
        self.m_terminate_execution_callback.destroy::<(), (), (), ()>();
        self.m_context_group_id_to_debugger_id.destroy_2();
        self.m_stored_stack_traces.destroy();
        self.m_max_call_stack_size_to_capture_map.destroy_2();
        self.m_max_async_call_stack_depth_map.destroy_2();
        self.m_all_async_stacks.destroy::<()>();
        self.m_external_parents.destroy::<12, 12>();
        self.m_async_parents.destroy();
        self.m_current_external_parent.destroy();
        self.m_current_async_parent.destroy_2();
        self.m_current_tasks.destroy();
        self.m_recurring_tasks.destroy();
        self.m_async_task_stacks.destroy();
        self.m_cached_stack_frames.destroy();
        self.m_continue_to_location_stack.destroy::<(), (), (), ()>();
        self.m_continue_to_location_target_call_frames.destroy();
        rt::base_after!(self.p(), DebugDelegate, AsyncEventDelegate).destroy();
        DebugDelegate::destroy(self);
    }

    pub unsafe fn enable(&self) {
        let v = self.m_enable_count;
        self.m().m_enable_count = v.wrapping_add(1);
        if v != 0 {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        set_debug_delegate(self.m_isolate, self.p().cast());
        self.m_isolate.add_near_heap_limit_callback(Some(Self::near_heap_limit_callback_c), self.p().cast());
        change_break_on_exception(self.m_isolate, ExceptionBreakState::NoBreakOnException);
        self.m().m_pause_on_exceptions_state = ExceptionBreakState::NoBreakOnException;
        enter_debugging_for_isolate(self.m_isolate);
    }

    pub unsafe fn disable(&self) {
        if self.is_paused() {
            let scheduled_oom_break = self.m_scheduled_oom_break;
            let mut has_agent_accepts_pause = false;
            if self.m_instrumentation_pause {
                self.quit_message_loop_if_agents_finished_instrumentation();
            } else {
                self.m_inspector.for_each_session(
                    self.m_paused_context_group_id,
                    Ptr::to(
                        &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(
                            rt::function!({
                                let has_agent_accepts_pause = has_agent_accepts_pause.p();
                                move |session: Ptr<V8InspectorSessionImpl>| {
                                    if session.debugger_agent().accepts_pause(scheduled_oom_break) {
                                        *has_agent_accepts_pause.m() = true;
                                    }
                                }
                            }),
                        )
                        .0,
                    ),
                );
                if !has_agent_accepts_pause {
                    let object = self.m_inspector.client();
                    ((*object.cast::<Ptr<V8InspectorClientVtable>>()).quit_message_loop_on_pause)(object.raw());
                }
            }
        }
        self.m().m_enable_count = self.m_enable_count.wrapping_sub(1);
        if self.m_enable_count != 0 {
            return;
        }
        self.clear_continue_to_location();
        self.m().m_task_with_scheduled_break = Ptr::null();
        self.m().m_external_async_task_pause_requested = false;
        self.m().m_task_with_scheduled_break_pause_requested = false;
        self.m().m_pause_on_next_call_requested = false;
        self.m().m_pause_on_async_call = false;
        leave_debugging_for_isolate(self.m_isolate);
        set_debug_delegate(self.m_isolate, Ptr::null());
        self.m_isolate
            .remove_near_heap_limit_callback(Some(Self::near_heap_limit_callback_c), self.m_original_heap_limit);
        self.m().m_original_heap_limit = 0;
    }

    pub unsafe fn interrupt_and_break(&self, target_context_group_id: i32) {
        // Don't allow nested breaks.
        if self.is_paused() {
            return;
        }
        self.m().m_target_context_group_id = target_context_group_id;
        self.m_isolate.request_interrupt(InterruptAndBreakClosure { _empty: 0 }.to_fn(), Ptr::null());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptAndBreakClosure {
    pub _empty: u8,
}

impl InterruptAndBreakClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: Ptr<Isolate>, p2: Ptr<rt::c_void>) { rt::zeroed!(Self).call(isolate, p2); }

    pub unsafe extern "C" fn __invoke_c(p0: *mut Isolate, p1: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)> { Some(Self::__invoke_c) }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<Isolate>, p2: Ptr<rt::c_void>) {
        break_right_now(isolate, BreakReasons { bits: 128, _of: PhantomData });
    }
}

impl V8Debugger {
    pub unsafe fn quit_message_loop_if_agents_finished_instrumentation(&self) {
        let mut all_agents_finished_instrumentation = true;
        self.m_inspector.for_each_session(
            self.m_paused_context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                    let all_agents_finished_instrumentation = all_agents_finished_instrumentation.p();
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        if !session.debugger_agent().instrumentation_finished() {
                            *all_agents_finished_instrumentation.m() = false;
                        }
                    }
                }))
                .0,
            ),
        );
        if all_agents_finished_instrumentation {
            let object = self.m_inspector.client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).quit_message_loop_on_pause)(object.raw());
        }
    }

    pub unsafe fn continue_program(&self, target_context_group_id: i32, terminate_on_resume: bool) {
        if self.m_paused_context_group_id != target_context_group_id {
            return;
        }
        if self.is_paused() {
            if self.m_instrumentation_pause {
                self.quit_message_loop_if_agents_finished_instrumentation();
            } else if terminate_on_resume {
                set_terminate_on_resume(self.m_isolate);
                if self.m_terminate_execution_reported {
                    let _handles = rt::scoped(HandleScope::new(self.m_isolate));
                    let object = self.m_inspector.client();
                    let context: Local<Context> = rt::same_bytes(((*object.cast::<Ptr<V8InspectorClientVtable>>())
                        .ensure_default_context_in_group)(
                        object.raw(), target_context_group_id
                    ));
                    self.install_terminate_execution_callbacks(context);
                }
                let object = self.m_inspector.client();
                ((*object.cast::<Ptr<V8InspectorClientVtable>>()).quit_message_loop_on_pause)(object.raw());
            } else {
                let object = self.m_inspector.client();
                ((*object.cast::<Ptr<V8InspectorClientVtable>>()).quit_message_loop_on_pause)(object.raw());
            }
        }
    }

    pub unsafe fn install_terminate_execution_callbacks(&self, context: Local<Context>) {
        self.m_isolate.add_call_completed_callback(Some(Self::terminate_execution_completed_callback_c));
        self.m_terminate_execution_callback_microtask_queue.clear();
        if !context.base.is_empty() {
            self.m_terminate_execution_callback_context.reset_with_isolate(self.m_isolate, context.p());
            self.m_terminate_execution_callback_context.set_weak();
            let microtask_queue = context.get_microtask_queue();
            if !microtask_queue.is_null() {
                self.m_terminate_execution_callback_microtask_queue.assign_2(microtask_queue);
                ((*microtask_queue.cast::<Ptr<MicrotaskQueueVtable>>()).add_microtasks_completed_callback)(
                    microtask_queue.raw(),
                    Some(Self::terminate_execution_completed_callback_ignoring_data_c),
                    microtask_queue.raw() as *mut rt::c_void,
                );
            }
        }
        self.m().m_terminate_execution_reported = false;
    }

    pub unsafe fn report_termination(&self) {
        if self.m_terminate_execution_reported {
            return;
        }
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        self.m_isolate.remove_call_completed_callback(Some(Self::terminate_execution_completed_callback_c));
        let microtask_queue = self.m_terminate_execution_callback_microtask_queue.get();
        if !microtask_queue.is_null() {
            ((*microtask_queue.cast::<Ptr<MicrotaskQueueVtable>>()).remove_microtasks_completed_callback)(
                microtask_queue.raw(),
                Some(Self::terminate_execution_completed_callback_ignoring_data_c),
                microtask_queue.raw() as *mut rt::c_void,
            );
        }
        self.m_terminate_execution_callback_microtask_queue.clear();
        self.m_isolate.cancel_terminate_execution();
        self.m_terminate_execution_callback_context.reset();
        self.m().m_terminate_execution_reported = true;
        rt::scoped!(unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>, callback = unique_ptr::new_move(self.m_terminate_execution_callback.p()));
        if callback.to_bool() {
            callback.arrow().cast::<TerminateExecutionCallbackImpl>().send_success();
        }
    }

    pub unsafe extern "C" fn terminate_execution_completed_callback_ignoring_data_c(
        p0: *mut Isolate,
        p1: *mut rt::c_void,
    ) {
        Self::terminate_execution_completed_callback_ignoring_data(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn terminate_execution_completed_callback_ignoring_data(isolate: Ptr<Isolate>, data: Ptr<rt::c_void>) {
        // Ensure that after every microtask completed callback we remove the
        // callback regardless of how `terminateExecutionCompletedCallback` behaves.
        ((*data.cast::<Ptr<MicrotaskQueueVtable>>()).remove_microtasks_completed_callback)(
            data.raw() as *mut MicrotaskQueue,
            Some(Self::terminate_execution_completed_callback_ignoring_data_c),
            data.raw(),
        );
        Self::terminate_execution_completed_callback(isolate);
    }

    pub unsafe fn handle_program_break(
        &self,
        paused_context: Local<Context>,
        exception: Local<Value>,
        breakpoint_ids: Ptr<vector<i32, allocator<i32>>>,
        break_reasons: BreakReasons,
        exception_type: ExceptionType,
        is_uncaught: bool,
    ) {
        // Don't allow nested breaks.
        if self.is_paused() {
            return;
        }
        let context_group_id = self.m_inspector.context_group_id(paused_context);
        if self.m_target_context_group_id != 0 && context_group_id != self.m_target_context_group_id {
            prepare_step(self.m_isolate, StepAction::StepOut, false);
            return;
        }
        if self.m_task_with_scheduled_break_pause_requested || self.m_external_async_task_pause_requested {
            break_reasons.add(BreakReason::AsyncStep);
        }
        if self.m_pause_on_next_call_requested {
            break_reasons.add(BreakReason::Agent);
        }
        self.m().m_target_context_group_id = 0;
        self.m().m_pause_on_next_call_requested = false;
        self.m().m_pause_on_async_call = false;
        self.m().m_task_with_scheduled_break = Ptr::null();
        self.m().m_external_async_task_pause_requested = false;
        self.m().m_task_with_scheduled_break_pause_requested = false;
        let is_oom_break = break_reasons.contains(BreakReason::OOM);
        let mut has_agents = false;
        self.m_inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                    let has_agents = has_agents.p();
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        if session.debugger_agent().accepts_pause(is_oom_break) {
                            *has_agents.m() = true;
                        }
                    }
                }))
                .0,
            ),
        );
        if !has_agents {
            return;
        }
        if breakpoint_ids.size() == 1 && *breakpoint_ids.index(0) == self.m_continue_to_location_breakpoint_id {
            rt::object!(context_scope = ContextScope::construct(paused_context));
            if !self.should_continue_to_current_location() {
                return;
            }
        }
        self.clear_continue_to_location();
        self.m().m_paused_context_group_id = context_group_id;
        // Breaks scheduled through an API interrupt (Debugger.pause, OOM) arrive
        // here with JavaScript execution disallowed. Like the pause message loop,
        // the paused and resumed notifications can reach an embedder channel that
        // runs JavaScript.
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct(self.m_isolate));
        self.m_inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                    let break_reasons = break_reasons.p();
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        if session.debugger_agent().accepts_pause(is_oom_break) {
                            session.debugger_agent().did_pause(
                                InspectedContext::context_id_with_context(paused_context),
                                exception,
                                breakpoint_ids,
                                exception_type,
                                is_uncaught,
                                *break_reasons,
                            );
                        }
                    }
                }))
                .0,
            ),
        );
        {
            rt::object!(scope = ContextScope::construct(paused_context));
            self.m_inspector.for_each_session(
                context_group_id,
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                        |session: Ptr<V8InspectorSessionImpl>| {
                            if !session.heap_profiler_agent().is_null() {
                                session.heap_profiler_agent().take_pending_heap_snapshots();
                            }
                        }
                    ))
                    .0,
                ),
            );
            let object = self.m_inspector.client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).run_message_loop_on_pause)(
                object.raw(),
                context_group_id,
            );
            self.m().m_paused_context_group_id = 0;
        }
        self.m_inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                    |session: Ptr<V8InspectorSessionImpl>| {
                        if session.debugger_agent().enabled() {
                            session.debugger_agent().clear_break_details();
                            session.debugger_agent().did_continue();
                        }
                    }
                ))
                .0,
            ),
        );
        if is_oom_break {
            if self.m_scheduled_oom_break {
                self.m_isolate.restore_original_heap_limit();
            }
            self.m().m_scheduled_oom_break = false;
        }
    }
}

impl V8Debugger {
    pub unsafe fn near_heap_limit_callback(
        data: Ptr<rt::c_void>,
        current_heap_limit: usize,
        initial_heap_limit: usize,
    ) -> usize {
        let this_ptr = data.cast::<Self>();
        if this_ptr.m_scheduled_oom_break {
            // nearHeapLimitCallback can arrive multiple times before the interrupt
            // fires.
            return heap_limit_for_debugging(initial_heap_limit);
        }
        this_ptr.m().m_original_heap_limit = current_heap_limit;
        this_ptr.m().m_scheduled_oom_break = true;
        let context = this_ptr.m_isolate.get_entered_or_microtask_context();
        this_ptr.m().m_target_context_group_id =
            if context.base.is_empty() { 0 } else { this_ptr.m_inspector.context_group_id(context) };
        this_ptr.m_isolate.request_interrupt(NearHeapLimitCallbackClosure { _empty: 0 }.to_fn(), Ptr::null());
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
    pub unsafe fn __invoke(isolate: Ptr<Isolate>, p2: Ptr<rt::c_void>) { rt::zeroed!(Self).call(isolate, p2); }

    pub unsafe extern "C" fn __invoke_c(p0: *mut Isolate, p1: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)> { Some(Self::__invoke_c) }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<Isolate>, p2: Ptr<rt::c_void>) {
        // There's a redundancy between setting `m_scheduledOOMBreak` and
        // passing the reason along in `break_right_now`. The
        // `m_scheduledOOMBreak` is used elsewhere, so we cannot remove it. And
        // for being explicit, we still pass the break reason along.
        let delivered = break_right_now(isolate, BreakReasons { bits: 64, _of: PhantomData });
        // If the break was dropped (e.g. breaks disabled, ignore_events, or
        // stack overflow), clear m_scheduledOOMBreak so a future
        // near-heap-limit callback can schedule another break attempt.
        if !delivered {
            let inspector = get_inspector(isolate).cast::<V8InspectorImpl>();
            if inspector.is_null() {
                return;
            }
            let debugger = inspector.debugger();
            if debugger.m_scheduled_oom_break {
                // restore_original_heap_limit is a no-op in V8, so the limit stays
                // raised.
                isolate.restore_original_heap_limit();
                debugger.m().m_scheduled_oom_break = false;
            }
        }
    }
}

impl V8Debugger {
    pub unsafe fn break_on_instrumentation(
        &self,
        paused_context: Local<Context>,
        instrumentation_id: i32,
    ) -> ActionAfterInstrumentation {
        // Don't allow nested breaks.
        if self.is_paused() {
            return ActionAfterInstrumentation::PauseIfBreakpointsHit;
        }
        let context_group_id = self.m_inspector.context_group_id(paused_context);
        let mut has_agents = false;
        self.m_inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                    let has_agents = has_agents.p();
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        // isOOMBreak
                        if session.debugger_agent().accepts_pause(false) {
                            *has_agents.m() = true;
                        }
                    }
                }))
                .0,
            ),
        );
        if !has_agents {
            return ActionAfterInstrumentation::PauseIfBreakpointsHit;
        }
        self.m().m_paused_context_group_id = context_group_id;
        self.m().m_instrumentation_pause = true;
        self.m_inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        // isOOMBreak
                        if session.debugger_agent().accepts_pause(false) {
                            session.debugger_agent().did_pause_on_instrumentation(instrumentation_id);
                        }
                    }
                ))
                .0,
            ),
        );
        {
            rt::object!(scope = ContextScope::construct(paused_context));
            let object = self.m_inspector.client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).run_message_loop_on_instrumentation_pause)(
                object.raw(),
                context_group_id,
            );
        }
        let requested_pause_after_instrumentation = self.m_requested_pause_after_instrumentation;
        self.m().m_requested_pause_after_instrumentation = false;
        self.m().m_paused_context_group_id = 0;
        self.m().m_instrumentation_pause = false;
        has_agents = false;
        self.m_inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                    let has_agents = has_agents.p();
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        if session.debugger_agent().enabled() {
                            session.debugger_agent().did_continue();
                        }
                        // isOOMBreak
                        if session.debugger_agent().accepts_pause(false) {
                            *has_agents.m() = true;
                        }
                    }
                }))
                .0,
            ),
        );
        if !has_agents {
            ActionAfterInstrumentation::Continue
        } else if requested_pause_after_instrumentation {
            ActionAfterInstrumentation::Pause
        } else {
            ActionAfterInstrumentation::PauseIfBreakpointsHit
        }
    }

    pub unsafe fn breakpoint_condition_evaluated(
        &self,
        context: Local<Context>,
        breakpoint_id: i32,
        exception_thrown: bool,
        exception: Local<Value>,
    ) {
        if !exception_thrown || exception.base.is_empty() {
            return;
        }
        let message = create_message_from_exception(self.isolate(), exception);
        let origin = message.get_script_origin();
        rt::scoped!(String16, url = String16::new());
        if origin.resource_name().is_string() {
            rt::object!(String16, t = to_protocol_string(self.isolate(), origin.resource_name().as_string()));
            url.assign_move(t);
        }
        // The message text is prepended to the exception text itself so we don't
        // need to get it from the v8::Message.
        let message_text = StringView::new();
        let detailed_message = StringView::new();
        ((*self.m_inspector.cast::<Ptr<V8InspectorImplVtable>>()).exception_thrown)(
            self.m_inspector.raw(),
            rt::same_bytes(context),
            rt::same_bytes(message_text),
            rt::same_bytes(exception),
            rt::same_bytes(detailed_message),
            rt::same_bytes(to_string_view(url.p())),
            message.get_line_number(context).from_maybe(Ptr::to(&mut 0)) as u32,
            message.get_start_column().wrapping_add(1) as u32,
            rt::same_bytes(unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(self.create_stack_trace(message.get_stack_trace())).0,
            ))),
            origin.script_id(),
        );
    }

    pub unsafe fn set_async_call_stack_depth(&self, agent: Ptr<V8DebuggerAgentImpl>, depth: i32) {
        if depth <= 0 {
            self.m_max_async_call_stack_depth_map.erase_value(agent.p());
        } else {
            *self.m_max_async_call_stack_depth_map.index_copy_2(agent.p()).m() = depth;
        }
        let mut max_async_call_stack_depth: i32 = 0;
        let begin = self.m_max_async_call_stack_depth_map.begin_mut();
        let end = self.m_max_async_call_stack_depth_map.end_mut();
        while !eq(begin, end) {
            let pair = begin.deref();
            if pair.second > max_async_call_stack_depth {
                max_async_call_stack_depth = pair.second;
            }
            begin.inc();
        }
        if self.m_max_async_call_stack_depth == max_async_call_stack_depth {
            return;
        }
        // TODO(dgozman): ideally, this should be per context group.
        self.m().m_max_async_call_stack_depth = max_async_call_stack_depth;
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).max_async_call_stack_depth_changed)(
            object.raw(),
            self.m_max_async_call_stack_depth,
        );
        if max_async_call_stack_depth == 0 {
            self.all_async_tasks_canceled();
        }
        set_async_event_delegate(self.m_isolate, {
            let p_ = if max_async_call_stack_depth != 0 { self.p() } else { Ptr::<Self>::null() };
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<DebugDelegate>()).cast() }
        });
    }
}
