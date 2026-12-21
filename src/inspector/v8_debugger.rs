// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger.cc, src/inspector/v8-debugger.h

use crate::gen_::src::inspector::protocol::Debugger;
use crate::gen_::src::inspector::protocol::Debugger::{ANY, CURRENT};
use crate::gen_::src::inspector::protocol::Runtime::{TerminateExecutionCallback, TerminateExecutionCallbackImpl};
use crate::imports::stdout;
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_function::Function;
use crate::include::v8_inspector::{StringView, V8StackTrace, V8StackTraceId};
use crate::include::v8_isolate::{AllowJavascriptExecutionScope, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::null;
use crate::include::v8_profiler::QueryObjectPredicate;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::hash_table;
use crate::lib::deque::deque;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::hash_table::{__hash_node, __hash_node_destructor, ne_hash_const_iterator};
use crate::lib::list::ListAsyncStackTrace;
use crate::lib::map::{MapI32UnorderedSet, ne};
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_785_VALUE, source_location};
use crate::lib::string::string;
use crate::lib::unordered_map::{
    UnorderedMapAsyncStackTraceI32, UnorderedMapAsyncStackTraceUsize, UnorderedMapAsyncStackTraceVoid,
    UnorderedMapI32V8DebuggerAgentImpl, UnorderedMapI32V8RuntimeAgentImpl, UnorderedMapStackFrame,
    UnorderedMapV8DebuggerId, __hash_map_const_iterator, eq, eq_hash_const_iterator, unordered_map,
};
use crate::lib::unordered_set::UnorderedSetVoid;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{
    VectorAsyncStackTrace, VectorObjectGlobal, VectorScriptGlobal, VectorV8DebuggerScriptUniquePtr, vector,
};
use crate::opaque::__hash_value_type;
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::logging::{check, unreachable};
use crate::src::copies::lib::algorithm::find_if_i32;
use crate::src::copies::lib::memory::{make_shared_stack_frame, make_unique_v8_debugger_script};
use crate::src::copies::lib::utility::eq_isize_isize;
use crate::src::debug::debug_interface::{
    ActionAfterInstrumentation, AsyncEventDelegate, AsyncEventDelegateVtable, BreakReason, DebugDelegate,
    ExceptionBreakState, ExceptionType, GeneratorObject, ScopeIterator, ScopeIteratorScopeType,
    ScopeIteratorVariableInfo, Script, StepAction, break_right_now, can_break_program, change_break_on_exception,
    clear_break_on_next_function_call, clear_stepping, create_message_from_exception, enter_debugging_for_isolate,
    get_context_scripts, get_creation_context, get_inspector, get_internal_properties, get_loaded_scripts,
    get_private_members, leave_debugging_for_isolate, prepare_restart_frame, prepare_step, private_member_filter,
    remove_breakpoint, set_async_event_delegate, set_break_on_next_function_call, set_break_points_active,
    set_debug_delegate, set_terminate_on_resume,
};
use crate::src::debug::interface_types::{DebugAsyncActionType, Location};
use crate::src::inspector::v8_stack_trace_impl;
use crate::src::inspector::inspected_context::{InspectedContext, V8InternalValueType};
use crate::src::inspector::string_16::{String16, add};
use crate::src::inspector::string_util::{
    to_protocol_string, to_protocol_string_with_type_check, to_string16, to_string_view, to_v8_string,
    to_v8_string_internalized_str,
};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, V8StackTraceImpl};
use crate::src::inspector::v8_value_utils::{create_data_property, create_data_property_array};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::microtask_queue;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WrapMode {
    Json,
    IdOnly,
    Preview,
    Deep,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapSerializationOptions {
    pub max_depth: i32,
    pub additional_parameters: Global<Object>,
}

impl WrapSerializationOptions {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().max_depth = other.max_depth;
        self.additional_parameters.construct_move(other.additional_parameters.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().max_depth = other.max_depth;
        self.additional_parameters.assign(other.additional_parameters.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.additional_parameters.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapOptions {
    pub mode: WrapMode,
    pub serialization_options: WrapSerializationOptions,
}

impl WrapOptions {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().mode = other.mode;
        self.serialization_options.construct_move(other.serialization_options.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().mode = other.mode;
        self.serialization_options.assign_move(other.serialization_options.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.serialization_options.destroy(); }
}

impl rt::Destroy for WrapOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut WrapOptions) { WrapOptions::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger {
    pub base_debug_delegate: DebugDelegate,
    pub base_async_event_delegate: AsyncEventDelegate,
    pub m_isolate: Ptr<Isolate>,
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_enable_count: i32,
    pub m_breakpoints_active_count: i32,
    pub m_ignore_script_parsed_events_counter: i32,
    pub m_original_heap_limit: usize,
    pub m_scheduled_oom_break: bool,
    pub m_target_context_group_id: i32,
    pub m_paused_context_group_id: i32,
    pub m_instrumentation_pause: bool,
    pub m_requested_pause_after_instrumentation: bool,
    pub m_continue_to_location_breakpoint_id: i32,
    pub m_continue_to_location_target_call_frames: String16,
    pub m_continue_to_location_stack: unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
    pub m_cached_stack_frames: UnorderedMapStackFrame,
    pub m_async_task_stacks: UnorderedMapAsyncStackTraceVoid,
    pub m_recurring_tasks: UnorderedSetVoid,
    pub m_max_async_call_stacks: usize,
    pub m_max_async_call_stack_depth: i32,
    pub m_max_call_stack_size_to_capture: i32,
    pub m_current_tasks: vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>,
    pub m_current_async_parent: VectorAsyncStackTrace,
    pub m_current_external_parent: vector<V8StackTraceId, allocator<V8StackTraceId>>,
    pub m_async_parents: UnorderedMapAsyncStackTraceI32,
    pub m_external_parents: deque<pair<i32, V8StackTraceId>>,
    /// V8Debugger owns all the async stacks, while most of the other references
    /// are weak, which allows to collect some stacks when there are too many.
    pub m_all_async_stacks: ListAsyncStackTrace,
    pub m_max_async_call_stack_depth_map: UnorderedMapI32V8DebuggerAgentImpl,
    pub m_max_call_stack_size_to_capture_map: UnorderedMapI32V8RuntimeAgentImpl,
    pub m_task_with_scheduled_break: Ptr<rt::c_void>,
    /// If any of the following three is true, we schedule pause on next JS
    /// execution using set_break_on_next_function_call.
    /// External async task.
    pub m_external_async_task_pause_requested: bool,
    /// Local async task.
    pub m_task_with_scheduled_break_pause_requested: bool,
    /// setPauseOnNextCall API call.
    pub m_pause_on_next_call_requested: bool,
    pub m_pause_on_exceptions_state: ExceptionBreakState,
    /// Whether we should pause on async call execution (if any) while stepping in.
    /// See Debugger.stepInto for details.
    pub m_pause_on_async_call: bool,
    pub m_stored_stack_traces: UnorderedMapAsyncStackTraceUsize,
    pub m_last_stack_trace_id: usize,
    pub m_context_group_id_to_debugger_id: UnorderedMapV8DebuggerId,
    pub m_terminate_execution_callback:
        unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>,
    pub m_terminate_execution_callback_context: Global<Context>,
    pub m_terminate_execution_callback_microtask_queue: BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    pub m_terminate_execution_reported: bool,
}

rt::derives!(V8Debugger, base_debug_delegate: DebugDelegate);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeTargetKind {
    FUNCTION,
    GENERATOR,
}

/// We cache symbolized stack frames by (scriptId,lineNumber,columnNumber)
/// to reduce memory pressure for huge web apps with lots of deep async
/// stacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedStackFrameKey {
    pub script_id: i32,
    pub line_number: i32,
    pub column_number: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedStackFrameKeyEqual {
    pub _empty: u8,
}

impl CachedStackFrameKeyEqual {
    #[inline]
    pub unsafe fn call(self, a: CachedStackFrameKey, b: CachedStackFrameKey) -> bool {
        a.script_id == b.script_id && a.line_number == b.line_number && a.column_number == b.column_number
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedStackFrameKeyHash {
    pub _empty: u8,
}

impl CachedStackFrameKeyHash {
    #[inline]
    pub unsafe fn call(self, key: CachedStackFrameKey) -> usize {
        let mut code: usize = 0;
        code = code.wrapping_mul(31).wrapping_add(key.script_id as usize);
        code = code.wrapping_mul(31).wrapping_add(key.line_number as usize);
        code = code.wrapping_mul(31).wrapping_add(key.column_number as usize);
        code
    }
}

impl V8Debugger {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8DebuggerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.m_isolate }

    #[inline]
    pub unsafe fn is_paused(&self) -> bool { self.m_paused_context_group_id != 0 }

    #[inline]
    pub unsafe fn max_async_call_chain_depth(&self) -> i32 { self.m_max_async_call_stack_depth }

    #[inline]
    pub unsafe fn max_call_stack_size_to_capture(&self) -> i32 { self.m_max_call_stack_size_to_capture }

    #[inline]
    pub unsafe fn inspector(&self) -> Ptr<V8InspectorImpl> { self.m_inspector }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn near_heap_limit_callback_plain(p0: *mut rt::c_void, p1: usize, p2: usize) -> usize {
        Self::near_heap_limit_callback(Ptr::new(p0), p1, p2)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn terminate_execution_completed_callback_plain(p0: *mut Isolate) {
        Self::terminate_execution_completed_callback(Ptr::new(p0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerVtable {
    pub destroy: unsafe fn(*mut V8Debugger),
    pub delete: unsafe fn(*mut V8Debugger),
    pub script_compiled: unsafe fn(*mut V8Debugger, usize, bool),
    pub break_program_requested: unsafe fn(*mut V8Debugger, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut V8Debugger, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut V8Debugger, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut V8Debugger, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut V8Debugger, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut V8Debugger, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut V8Debugger, usize, i32, bool, usize),
    pub async_event_occurred: unsafe fn(*mut V8Debugger, u32, i32, bool, i32),
}

pub static V8_DEBUGGER_VTABLE: rt::Const<(rt::VTable<V8DebuggerVtable>, rt::VTable<AsyncEventDelegateVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: V8DebuggerVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                script_compiled: |p0, p1, p2| unsafe { (*p0).script_compiled(rt::same_bytes(p1), p2) },
                break_program_requested: |p0, p1, p2, p3| unsafe {
                    (*p0).break_program_requested(rt::same_bytes(p1), Ptr::new(p2), rt::same_bytes(p3))
                },
                break_on_instrumentation: |p0, p1, p2| unsafe {
                    (*p0).break_on_instrumentation(rt::same_bytes(p1), p2) as i32
                },
                exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
                    (*p0).exception_thrown(
                        rt::same_bytes(p1),
                        rt::same_bytes(p2),
                        rt::same_bytes(p3),
                        p4,
                        ExceptionType::from_raw(p5),
                    )
                },
                is_function_blackboxed: |p0, p1, p2, p3| unsafe {
                    (*p0).is_function_blackboxed(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
                },
                should_be_skipped: |p0, p1, p2, p3| unsafe { (*p0).should_be_skipped(rt::same_bytes(p1), p2, p3) },
                should_enter_function: |p0, p1, p2, p3| unsafe {
                    (*p0).should_enter_function(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
                },
                breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
                    (*p0).breakpoint_condition_evaluated(rt::same_bytes(p1), p2, p3, rt::same_bytes(p4))
                },
                async_event_occurred: |p0, p1, p2, p3, p4| unsafe {
                    (*p0).async_event_occurred(DebugAsyncActionType::from_raw(p1), p2, p3, p4)
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(V8Debugger, base_async_event_delegate) as isize),
            type_info: ptr::null(),
            slots: AsyncEventDelegateVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(V8Debugger, base_async_event_delegate))
                        .cast::<V8Debugger>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(V8Debugger, base_async_event_delegate))
                        .cast::<V8Debugger>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8)
                            .sub(offset_of!(V8Debugger, base_async_event_delegate))
                            .cast::<rt::c_void>(),
                    );
                },
                async_event_occurred: |p0, p1, p2, p3, p4| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(V8Debugger, base_async_event_delegate))
                        .cast::<V8Debugger>()
                        .async_event_occurred(DebugAsyncActionType::from_raw(p1), p2, p3, p4)
                },
            },
        },
    ));

pub const MAX_ASYNC_TASK_STACKS: usize = 8 * 1024;

pub const MAX_EXTERNAL_PARENTS: usize = 1 * 1024;

pub const NO_BREAKPOINT_ID: i32 = 0;

pub unsafe fn cleanup_expired_weak_pointers<T: Copy, U: Copy, V: Copy, W: Copy>(
    map: Ptr<unordered_map<T, weak_ptr<U>, V, W>>,
) where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    >: rt::Destroy,
{
    let mut it = map.begin_mut();
    while !eq(it, map.end_mut()) {
        if it.second.expired() {
            it = map.erase(it);
        } else {
            it.inc();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchPrototypePredicate {
    pub base: QueryObjectPredicate,
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_context: Local<Context>,
    pub m_prototype: Local<Value>,
}

rt::derives!(MatchPrototypePredicate, base: QueryObjectPredicate);

impl MatchPrototypePredicate {
    #[inline]
    pub unsafe fn destroy(&self) { QueryObjectPredicate::destroy(self); }

    #[inline]
    pub unsafe fn new(inspector: Ptr<V8InspectorImpl>, context: Local<Context>, prototype: Local<Object>) -> Self {
        let mut this = Self {
            base: QueryObjectPredicate::new(),
            m_inspector: inspector,
            m_context: context,
            m_prototype: Local::from_local_object(prototype),
        };
        this.vptr = Ptr::new(rt::table!(MATCH_PROTOTYPE_PREDICATE_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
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
        if !self.m_inspector.client().dyn_is_inspectable_heap_object(object) {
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

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchPrototypePredicateVtable {
    pub destroy: unsafe fn(*mut MatchPrototypePredicate),
    pub delete: unsafe fn(*mut MatchPrototypePredicate),
    pub filter: unsafe fn(*mut MatchPrototypePredicate, usize) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static MATCH_PROTOTYPE_PREDICATE_VTABLE: rt::Const<(rt::VTable<MatchPrototypePredicateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatchPrototypePredicateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            filter: |p0, p1| unsafe { (*p0).filter(rt::same_bytes(p1)) },
        },
    },));

impl V8Debugger {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, inspector: Ptr<V8InspectorImpl>) {
        *self.p().cast::<DebugDelegate>().m() = DebugDelegate::new();
        *rt::base_after!(self.p(), DebugDelegate, AsyncEventDelegate).m() = AsyncEventDelegate::new();
        self.m().vptr = Ptr::new(rt::table!(V8_DEBUGGER_VTABLE));
        self.m().base_async_event_delegate.vptr = Ptr::new(rt::table!(V8_DEBUGGER_VTABLE, 1));
        self.m().m_isolate = isolate;
        self.m().m_inspector = inspector;
        self.m().m_enable_count = 0;
        self.m().m_breakpoints_active_count = 0;
        self.m().m_ignore_script_parsed_events_counter = 0;
        self.m().m_original_heap_limit = 0;
        self.m().m_scheduled_oom_break = false;
        self.m().m_target_context_group_id = 0;
        self.m().m_paused_context_group_id = 0;
        self.m().m_instrumentation_pause = false;
        self.m().m_requested_pause_after_instrumentation = false;
        self.m().m_continue_to_location_breakpoint_id = NO_BREAKPOINT_ID;
        self.m().m_continue_to_location_target_call_frames = String16::new();
        self.m().m_continue_to_location_stack = unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::new();
        self.m().m_cached_stack_frames = UnorderedMapStackFrame::new();
        self.m().m_async_task_stacks = UnorderedMapAsyncStackTraceVoid::new();
        self.m().m_recurring_tasks = UnorderedSetVoid::new();
        self.m().m_max_async_call_stacks = MAX_ASYNC_TASK_STACKS;
        self.m().m_max_async_call_stack_depth = 0;
        self.m().m_max_call_stack_size_to_capture = V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE;
        self.m().m_current_tasks = vector::<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>::new();
        self.m().m_current_async_parent = VectorAsyncStackTrace::new();
        self.m().m_current_external_parent = vector::<V8StackTraceId, allocator<V8StackTraceId>>::new();
        self.m().m_async_parents = UnorderedMapAsyncStackTraceI32::new();
        self.m().m_external_parents = deque::<pair<i32, V8StackTraceId>>::new();
        self.m_all_async_stacks.construct();
        self.m().m_max_async_call_stack_depth_map = UnorderedMapI32V8DebuggerAgentImpl::new();
        self.m().m_max_call_stack_size_to_capture_map = UnorderedMapI32V8RuntimeAgentImpl::new();
        self.m().m_task_with_scheduled_break = Ptr::null();
        self.m().m_external_async_task_pause_requested = false;
        self.m().m_task_with_scheduled_break_pause_requested = false;
        self.m().m_pause_on_next_call_requested = false;
        self.m().m_pause_on_exceptions_state = ExceptionBreakState::NoBreakOnException;
        self.m().m_pause_on_async_call = false;
        self.m().m_stored_stack_traces = UnorderedMapAsyncStackTraceUsize::new();
        self.m().m_last_stack_trace_id = 0;
        self.m().m_context_group_id_to_debugger_id = UnorderedMapV8DebuggerId::new();
        self.m().m_terminate_execution_callback =
            unique_ptr::<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>::new();
        self.m().m_terminate_execution_callback_context = Global::<Context>::new();
        self.m().m_terminate_execution_callback_microtask_queue =
            BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_785_VALUE.p(),
            }));
        self.m().m_terminate_execution_reported = true;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_DEBUGGER_VTABLE));
        self.m().base_async_event_delegate.vptr = Ptr::new(rt::table!(V8_DEBUGGER_VTABLE, 1));
        self.m_isolate.remove_call_completed_callback(Some(Self::terminate_execution_completed_callback_plain));
        let microtask_queue = self.m_terminate_execution_callback_microtask_queue.get();
        if !microtask_queue.is_null() {
            microtask_queue.cast::<microtask_queue::MicrotaskQueue>().remove_microtasks_completed_callback(
                Some(Self::terminate_execution_completed_callback_ignoring_data_plain),
                microtask_queue.cast(),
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

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn enable(&self) {
        let v = self.m_enable_count;
        self.m().m_enable_count = v.wrapping_add(1);
        if v != 0 {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        set_debug_delegate(self.m_isolate, self.p().cast());
        self.m_isolate.add_near_heap_limit_callback(Some(Self::near_heap_limit_callback_plain), self.p().cast());
        change_break_on_exception(self.m_isolate, ExceptionBreakState::NoBreakOnException);
        self.m().m_pause_on_exceptions_state = ExceptionBreakState::NoBreakOnException;
        enter_debugging_for_isolate(self.m_isolate);
    }

    #[cfg(not(feature = "libv8.so"))]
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
                    self.m_inspector.client().dyn_quit_message_loop_on_pause();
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
            .remove_near_heap_limit_callback(Some(Self::near_heap_limit_callback_plain), self.m_original_heap_limit);
        self.m().m_original_heap_limit = 0;
    }

    pub unsafe fn is_paused_in_context_group(&self, context_group_id: i32) -> bool {
        self.is_paused() && self.m_paused_context_group_id == context_group_id
    }

    pub unsafe fn enabled(&self) -> bool { self.m_enable_count > 0 }

    /// Each script inherits debug data from v8::Context where it has been
    /// compiled.
    /// Only scripts whose debug data matches |contextGroupId| will be reported.
    /// Passing 0 will result in reporting all scripts.
    pub unsafe fn get_compiled_scripts(
        &self,
        ret: Ptr<VectorV8DebuggerScriptUniquePtr>,
        context_group_id: i32,
        agent: Ptr<V8DebuggerAgentImpl>,
    ) {
        rt::dcheck!(context_group_id != 0);
        *ret.m() = VectorV8DebuggerScriptUniquePtr::new();
        let _result = rt::guard(ret);
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        rt::scoped!(VectorScriptGlobal, scripts = VectorScriptGlobal::new());
        get_loaded_scripts(self.m_isolate, scripts.p());
        rt::object!(context_scripts = MapI32UnorderedSet::construct());
        get_context_scripts(self.m_isolate, context_scripts);
        let mut i: usize = 0;
        while i < scripts.size() {
            'next: {
                let script = scripts.index_mut(i).get(self.m_isolate);
                if !script.was_compiled() {
                    break 'next;
                }
                let mut context_id: i32 = 0;
                if !script.is_embedded() {
                    let script_id = script.id();
                    let begin = context_scripts.begin_mut();
                    let end = context_scripts.end_mut();
                    'outer: while ne(begin, end) {
                        'next2: {
                            let parts = begin.deref();
                            let candidate_context_id = parts.first.p();
                            let script_ids = parts.second.p();
                            if self.m_inspector.context_group_id_i32(*candidate_context_id) != context_group_id {
                                break 'next2;
                            }
                            rt::scoped!(
                                shared_ptr<InspectedContext>,
                                context = self.m_inspector.get_context(*candidate_context_id)
                            );
                            if !context.to_bool() || context.context().base.is_empty() {
                                break 'next2;
                            }
                            if ne_hash_const_iterator(script_ids.find(script_id.p()), script_ids.end()) {
                                context_id = *candidate_context_id;
                                break 'outer;
                            }
                        }
                        begin.inc();
                    }
                    if context_id == 0 {
                        break 'next;
                    }
                }
                ret.push_back(Ptr::to(
                    &mut rt::scoped(make_unique_v8_debugger_script(
                        self.m_isolate,
                        script,
                        false,
                        context_id,
                        agent,
                        self.m_inspector.client(),
                    ))
                    .0,
                ));
            }
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn set_breakpoints_active(&self, active: bool) {
        if !self.enabled() {
            unreachable!();
        }
        self.m().m_breakpoints_active_count = self.m_breakpoints_active_count.wrapping_add(if active { 1 } else { -1 });
        rt::dcheck!(self.m_breakpoints_active_count >= 0);
        set_break_points_active(self.m_isolate, self.m_breakpoints_active_count != 0);
    }

    pub unsafe fn remove_breakpoint(&self, id: i32) { remove_breakpoint(self.m_isolate, id); }

    // DCHECK(enabled());
    pub unsafe fn get_pause_on_exceptions_state(&self) -> ExceptionBreakState { self.m_pause_on_exceptions_state }

    pub unsafe fn set_pause_on_exceptions_state(&self, pause_on_exceptions_state: ExceptionBreakState) {
        rt::dcheck!(self.enabled());
        if self.m_pause_on_exceptions_state == pause_on_exceptions_state {
            return;
        }
        change_break_on_exception(self.m_isolate, pause_on_exceptions_state);
        self.m().m_pause_on_exceptions_state = pause_on_exceptions_state;
    }

    pub unsafe fn set_pause_on_next_call(&self, pause: bool, target_context_group_id: i32) {
        if self.is_paused() {
            return;
        }
        rt::dcheck!(target_context_group_id != 0);
        if !pause && self.m_target_context_group_id != 0 && self.m_target_context_group_id != target_context_group_id {
            return;
        }
        if pause {
            let did_have_break = self.has_scheduled_break_on_next_function_call();
            self.m().m_pause_on_next_call_requested = true;
            if !did_have_break {
                self.m().m_target_context_group_id = target_context_group_id;
                set_break_on_next_function_call(self.m_isolate);
            }
        } else {
            self.m().m_pause_on_next_call_requested = false;
            if !self.has_scheduled_break_on_next_function_call() {
                clear_break_on_next_function_call(self.m_isolate);
            }
        }
    }

    pub unsafe fn can_break_program(&self) -> bool { can_break_program(self.m_isolate) }

    pub unsafe fn is_in_instrumentation_pause(&self) -> bool { self.m_instrumentation_pause }

    pub unsafe fn break_program(&self, target_context_group_id: i32) {
        rt::dcheck!(self.can_break_program());
        // Don't allow nested breaks.
        if self.is_paused() {
            return;
        }
        rt::dcheck!(target_context_group_id != 0);
        self.m().m_target_context_group_id = target_context_group_id;
        break_right_now(self.m_isolate, BreakReasons::new());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn interrupt_and_break(&self, target_context_group_id: i32) {
        // Don't allow nested breaks.
        if self.is_paused() {
            return;
        }
        rt::dcheck!(target_context_group_id != 0);
        self.m().m_target_context_group_id = target_context_group_id;
        self.m_isolate.request_interrupt(
            Some(|isolate: *mut Isolate, _: *mut rt::c_void| {
                let isolate = Ptr::new(isolate);
                break_right_now(isolate, BreakReasons { bits: 128, _of: PhantomData });
            }),
            Ptr::null(),
        );
    }

    pub unsafe fn request_pause_after_instrumentation(&self) {
        self.m().m_requested_pause_after_instrumentation = true;
    }

    #[cfg(not(feature = "libv8.so"))]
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
            self.m_inspector.client().dyn_quit_message_loop_on_pause();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
                    let context =
                        self.m_inspector.client().dyn_ensure_default_context_in_group(target_context_group_id);
                    self.install_terminate_execution_callbacks(context);
                }
                self.m_inspector.client().dyn_quit_message_loop_on_pause();
            } else {
                self.m_inspector.client().dyn_quit_message_loop_on_pause();
            }
        }
    }

    pub unsafe fn break_program_on_assert(&self, target_context_group_id: i32) {
        if !self.enabled() {
            return;
        }
        if matches!(self.m_pause_on_exceptions_state, ExceptionBreakState::NoBreakOnException) {
            return;
        }
        if self.m_isolate.is_execution_terminating() {
            return;
        }
        // Don't allow nested breaks.
        if self.is_paused() {
            return;
        }
        if !self.can_break_program() {
            return;
        }
        rt::dcheck!(target_context_group_id != 0);
        self.m().m_target_context_group_id = target_context_group_id;
        break_right_now(self.m_isolate, BreakReasons { bits: 16, _of: PhantomData });
    }

    pub unsafe fn step_into_statement(&self, target_context_group_id: i32, break_on_async_call: bool) {
        rt::dcheck!(self.is_paused());
        rt::dcheck!(target_context_group_id != 0);
        self.m().m_target_context_group_id = target_context_group_id;
        self.m().m_pause_on_async_call = break_on_async_call;
        prepare_step(self.m_isolate, StepAction::StepInto, false);
        self.continue_program(target_context_group_id, false);
    }

    pub unsafe fn step_over_statement(&self, target_context_group_id: i32, enter_functions: bool) {
        rt::dcheck!(self.is_paused());
        rt::dcheck!(target_context_group_id != 0);
        self.m().m_target_context_group_id = target_context_group_id;
        prepare_step(self.m_isolate, StepAction::StepOver, enter_functions);
        self.continue_program(target_context_group_id, false);
    }

    pub unsafe fn step_out_of_function(&self, target_context_group_id: i32) {
        rt::dcheck!(self.is_paused());
        rt::dcheck!(target_context_group_id != 0);
        self.m().m_target_context_group_id = target_context_group_id;
        prepare_step(self.m_isolate, StepAction::StepOut, false);
        self.continue_program(target_context_group_id, false);
    }

    pub unsafe fn terminate_execution(
        &self,
        context: Local<Context>,
        mut callback: unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>,
    ) {
        let _callback = rt::guard(callback.p());
        if !self.m_terminate_execution_reported {
            if callback.to_bool() {
                let a = callback.arrow();
                rt::scoped!(
                    string,
                    t = string::with_value(
                        c"There is current termination request in progress".p(),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                a.cast::<TerminateExecutionCallbackImpl>().send_failure(t_2);
            }
            return;
        }
        self.m_terminate_execution_callback.assign_move::<(), (), ()>(callback.p());
        self.install_terminate_execution_callbacks(context);
        self.m_isolate.terminate_execution();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install_terminate_execution_callbacks(&self, context: Local<Context>) {
        self.m_isolate.add_call_completed_callback(Some(Self::terminate_execution_completed_callback_plain));
        self.m_terminate_execution_callback_microtask_queue.clear();
        if !context.base.is_empty() {
            self.m_terminate_execution_callback_context.reset_with_isolate(self.m_isolate, context.p());
            self.m_terminate_execution_callback_context.set_weak();
            let microtask_queue = context.get_microtask_queue();
            if !microtask_queue.is_null() {
                self.m_terminate_execution_callback_microtask_queue.assign_2(microtask_queue);
                microtask_queue.cast::<microtask_queue::MicrotaskQueue>().add_microtasks_completed_callback(
                    Some(Self::terminate_execution_completed_callback_ignoring_data_plain),
                    microtask_queue.cast(),
                );
            }
        }
        rt::dcheck!(self.m_terminate_execution_reported);
        self.m().m_terminate_execution_reported = false;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_termination(&self) {
        if self.m_terminate_execution_reported {
            rt::dcheck!(self.m_terminate_execution_callback_context.base.base.is_empty());
            return;
        }
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        self.m_isolate.remove_call_completed_callback(Some(Self::terminate_execution_completed_callback_plain));
        let microtask_queue = self.m_terminate_execution_callback_microtask_queue.get();
        if !microtask_queue.is_null() {
            microtask_queue.cast::<microtask_queue::MicrotaskQueue>().remove_microtasks_completed_callback(
                Some(Self::terminate_execution_completed_callback_ignoring_data_plain),
                microtask_queue.cast(),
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

    pub unsafe fn terminate_execution_completed_callback(isolate: Ptr<Isolate>) {
        let inspector = get_inspector(isolate).cast::<V8InspectorImpl>();
        if inspector.is_null() {
            return;
        }
        let debugger = inspector.debugger();
        debugger.report_termination();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn terminate_execution_completed_callback_ignoring_data(isolate: Ptr<Isolate>, data: Ptr<rt::c_void>) {
        rt::dcheck!(!data.is_null());
        // Ensure that after every microtask completed callback we remove the
        // callback regardless of how `terminateExecutionCompletedCallback` behaves.
        data.cast::<MicrotaskQueue>().cast::<microtask_queue::MicrotaskQueue>().remove_microtasks_completed_callback(
            Some(Self::terminate_execution_completed_callback_ignoring_data_plain),
            data,
        );
        Self::terminate_execution_completed_callback(isolate);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn terminate_execution_completed_callback_ignoring_data_plain(p0: *mut Isolate, p1: *mut rt::c_void) {
        Self::terminate_execution_completed_callback_ignoring_data(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn continue_to_location(
        &self,
        ret: Ptr<DispatchResponse>,
        target_context_group_id: i32,
        script: Ptr<V8DebuggerScript>,
        mut location: unique_ptr<Debugger::Location, default_delete<Debugger::Location>>,
        target_call_frames: Ptr<String16>,
    ) {
        let _location = rt::guard(location.p());
        rt::dcheck!(self.is_paused());
        rt::dcheck!(target_context_group_id != 0);
        self.m().m_target_context_group_id = target_context_group_id;
        rt::local!(
            v8_location =
                Location::construct_with_line_number(location.get_line_number(), location.get_column_number(0))
        );
        if script.set_breakpoint(
            Ptr::to(&mut rt::scoped(String16::new()).0),
            v8_location,
            self.m_continue_to_location_breakpoint_id.p(),
        ) {
            self.m_continue_to_location_target_call_frames.assign(target_call_frames);
            if {
                rt::object!(t = String16::construct_from_str(*ANY.p()));
                self.m_continue_to_location_target_call_frames.ne(t)
            } {
                self.m_continue_to_location_stack.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(V8StackTraceImpl::capture(
                        self.p(),
                        V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE,
                    ))
                    .0,
                ));
                // DCHECK(m_continueToLocationStack);
            }
            self.continue_program(target_context_group_id, false);
            // TODO(kozyatinskiy): Return actual line and column number.
            DispatchResponse::success(ret);
        } else {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Cannot continue to specified location".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
        }
    }

    pub unsafe fn restart_frame(&self, target_context_group_id: i32, call_frame_ordinal: i32) -> bool {
        rt::dcheck!(self.is_paused());
        rt::dcheck!(target_context_group_id != 0);
        self.m().m_target_context_group_id = target_context_group_id;
        prepare_restart_frame(self.m_isolate, call_frame_ordinal)
    }

    pub unsafe fn should_continue_to_current_location(&self) -> bool {
        if {
            rt::object!(t = String16::construct_from_str(*ANY.p()));
            self.m_continue_to_location_target_call_frames.eq(t)
        } {
            return true;
        }
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, current_stack = V8StackTraceImpl::capture(self.p(), V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE));
        if {
            rt::object!(t = String16::construct_from_str(*CURRENT.p()));
            self.m_continue_to_location_target_call_frames.eq(t)
        } {
            return self.m_continue_to_location_stack.is_equal_ignoring_top_frame(current_stack.get());
        }
        true
    }

    pub unsafe fn clear_continue_to_location(&self) {
        if self.m_continue_to_location_breakpoint_id == NO_BREAKPOINT_ID {
            return;
        }
        remove_breakpoint(self.m_isolate, self.m_continue_to_location_breakpoint_id);
        self.m().m_continue_to_location_breakpoint_id = NO_BREAKPOINT_ID;
        self.m_continue_to_location_target_call_frames.assign_move(Ptr::to(&mut rt::scoped(String16::new()).0));
        self.m_continue_to_location_stack.reset::<(), (), (), ()>(Ptr::null());
    }

    #[cfg(not(feature = "libv8.so"))]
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
        rt::dcheck!(
            self.has_scheduled_break_on_next_function_call()
                == (self.m_task_with_scheduled_break_pause_requested
                    || self.m_external_async_task_pause_requested
                    || self.m_pause_on_next_call_requested)
        );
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
        rt::dcheck!(!is_oom_break || self.m_scheduled_oom_break);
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
        rt::dcheck!(context_group_id != 0);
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
            self.m_inspector.client().dyn_run_message_loop_on_pause(context_group_id);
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

pub unsafe fn heap_limit_for_debugging(initial_heap_limit: usize) -> usize {
    let debug_heap_size_factor: usize = 4;
    let max_limit: usize = usize::MAX / 4;
    max_limit.min(initial_heap_limit.wrapping_mul(debug_heap_size_factor))
}

impl V8Debugger {
    #[cfg(not(feature = "libv8.so"))]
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
        this_ptr.m_isolate.request_interrupt(
            Some(|isolate: *mut Isolate, _: *mut rt::c_void| {
                let isolate = Ptr::new(isolate);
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
            }),
            Ptr::null(),
        );
        heap_limit_for_debugging(initial_heap_limit)
    }

    pub unsafe fn script_compiled(&self, script: Local<Script>, has_compile_error: bool) {
        if self.m_ignore_script_parsed_events_counter != 0 {
            return;
        }
        if !self.m_isolate.in_context() {
            return;
        }
        let context_id = InspectedContext::context_id_with_context(self.m_isolate.get_current_context());
        if context_id == 0 {
            return;
        }
        let isolate = self.m_isolate;
        let client = self.m_inspector.client();
        self.m_inspector.for_each_session(
            self.m_inspector.context_group_id_i32(context_id),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        let agent = session.debugger_agent();
                        if !agent.enabled() {
                            return;
                        }
                        agent.did_parse_source(make_unique_v8_debugger_script(
                            isolate,
                            script,
                            has_compile_error,
                            context_id,
                            agent,
                            client,
                        ));
                    }
                ))
                .0,
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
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
            self.m_inspector.client().dyn_run_message_loop_on_instrumentation_pause(context_group_id);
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

    pub unsafe fn break_program_requested(
        &self,
        paused_context: Local<Context>,
        break_points_hit: Ptr<vector<i32, allocator<i32>>>,
        reasons: BreakReasons,
    ) {
        self.handle_program_break(
            paused_context,
            Local::new(),
            break_points_hit,
            reasons,
            ExceptionType::Exception,
            false,
        );
    }

    pub unsafe fn exception_thrown(
        &self,
        paused_context: Local<Context>,
        exception: Local<Value>,
        promise: Local<Value>,
        is_uncaught: bool,
        exception_type: ExceptionType,
    ) {
        rt::scoped!(vector<i32, allocator<i32>>, break_points_hit = vector::<i32, allocator<i32>>::new());
        self.handle_program_break(
            paused_context,
            exception,
            break_points_hit.p(),
            BreakReasons { bits: 8, _of: PhantomData },
            exception_type,
            is_uncaught,
        );
    }

    pub unsafe fn is_function_blackboxed(
        &self,
        script: Local<Script>,
        start: Ptr<Location>,
        end: Ptr<Location>,
    ) -> bool {
        let context_group_id = self.current_context_group_id();
        if context_group_id == 0 {
            return false;
        }
        let mut has_agents = false;
        let mut all_blackboxed = true;
        rt::object!(script_id = String16::from_integer(script.id()));
        self.m_inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                    let has_agents = has_agents.p();
                    let all_blackboxed = all_blackboxed.p();
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        let agent = session.debugger_agent();
                        if !agent.enabled() {
                            return;
                        }
                        *has_agents.m() = true;
                        *all_blackboxed.m() &= agent.is_function_blackboxed(script_id, start, end);
                    }
                }))
                .0,
            ),
        );
        has_agents && all_blackboxed
    }

    pub unsafe fn should_be_skipped(&self, script: Local<Script>, line: i32, column: i32) -> bool {
        let context_group_id = self.current_context_group_id();
        if context_group_id == 0 {
            return false;
        }
        let mut has_agents = false;
        let mut all_should_be_skipped = true;
        rt::object!(script_id = String16::from_integer(script.id()));
        self.m_inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                    let has_agents = has_agents.p();
                    let all_should_be_skipped = all_should_be_skipped.p();
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        let agent = session.debugger_agent();
                        if !agent.enabled() {
                            return;
                        }
                        *has_agents.m() = true;
                        let skip = agent.should_be_skipped(script_id, line, column);
                        *all_should_be_skipped.m() &= skip;
                    }
                }))
                .0,
            ),
        );
        has_agents && all_should_be_skipped
    }

    pub unsafe fn should_enter_function(
        &self,
        script: Local<Script>,
        start: Ptr<Location>,
        end: Ptr<Location>,
    ) -> bool {
        let context_group_id = self.current_context_group_id();
        if context_group_id == 0 {
            return false;
        }
        let mut should_enter = false;
        rt::object!(script_id = String16::from_integer(script.id()));
        self.m_inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                    let should_enter = should_enter.p();
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        let agent = session.debugger_agent();
                        if !agent.enabled() {
                            return;
                        }
                        *should_enter.m() |= agent.should_enter_function(script_id, start, end);
                    }
                }))
                .0,
            ),
        );
        should_enter
    }

    #[cfg(not(feature = "libv8.so"))]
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
        self.m_inspector.exception_thrown(
            context,
            message_text,
            exception,
            detailed_message,
            to_string_view(url.p()),
            message.get_line_number(context).from_maybe(Ptr::to(&mut 0)) as u32,
            message.get_start_column().wrapping_add(1) as u32,
            unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(self.create_stack_trace(message.get_stack_trace())).0,
            )),
            origin.script_id(),
        );
    }

    /// v8::debug::DebugEventListener implementation.
    pub unsafe fn async_event_occurred(
        &self,
        type_: DebugAsyncActionType,
        id: i32,
        is_blackboxed: bool,
        skip_frame_count: i32,
    ) {
        let dont_skip_frames: i32 = 0;
        // Async task events from Promises are given misaligned pointers to prevent
        // from overlapping with other Blink task identifiers.
        let task = Ptr::new(id.wrapping_mul(2).wrapping_add(1) as usize as *mut rt::c_void);
        match type_ {
            DebugAsyncActionType::DebugPromiseThen => {
                {
                    rt::object!(t = String16::construct_from_str(c"Promise.then".p()));
                    self.async_task_scheduled_for_stack(Ptr::to(&mut to_string_view(t)), task, false, dont_skip_frames);
                }
                if !is_blackboxed {
                    self.async_task_candidate_for_stepping(task);
                }
            }
            DebugAsyncActionType::DebugPromiseCatch => {
                {
                    rt::object!(t = String16::construct_from_str(c"Promise.catch".p()));
                    self.async_task_scheduled_for_stack(Ptr::to(&mut to_string_view(t)), task, false, dont_skip_frames);
                }
                if !is_blackboxed {
                    self.async_task_candidate_for_stepping(task);
                }
            }
            DebugAsyncActionType::DebugPromiseFinally => {
                {
                    rt::object!(t = String16::construct_from_str(c"Promise.finally".p()));
                    self.async_task_scheduled_for_stack(Ptr::to(&mut to_string_view(t)), task, false, dont_skip_frames);
                }
                if !is_blackboxed {
                    self.async_task_candidate_for_stepping(task);
                }
            }
            DebugAsyncActionType::DebugWillHandle => {
                self.async_task_started_for_stack(task);
                self.async_task_started_for_stepping(task);
            }
            DebugAsyncActionType::DebugDidHandle => {
                self.async_task_finished_for_stack(task);
                self.async_task_finished_for_stepping(task);
            }
            DebugAsyncActionType::DebugAwait => {
                rt::object!(t = String16::construct_from_str(c"await".p()));
                self.async_task_scheduled_for_stack(Ptr::to(&mut to_string_view(t)), task, false, skip_frame_count);
            }
            DebugAsyncActionType::DebugStackTraceCaptured => {
                self.async_stack_trace_captured(id);
            }
        }
    }

    pub unsafe fn current_async_parent(&self) -> shared_ptr<AsyncStackTrace> {
        if self.m_current_async_parent.empty() {
            <shared_ptr<AsyncStackTrace>>::from_ptrrtcvoid(Ptr::null())
        } else {
            shared_ptr::new_copy(*self.m_current_async_parent.back_mut())
        }
    }

    pub unsafe fn current_external_parent(&self) -> V8StackTraceId {
        if self.m_current_external_parent.empty() {
            rt::local!(v = V8StackTraceId::construct());
            *v
        } else {
            *self.m_current_external_parent.back_mut()
        }
    }

    pub unsafe fn get_target_scopes(
        &self,
        context: Local<Context>,
        value: Local<Value>,
        kind: ScopeTargetKind,
    ) -> MaybeLocal<Value> {
        rt::scoped!(unique_ptr<ScopeIterator, default_delete<ScopeIterator>>, iterator = unique_ptr::<ScopeIterator, default_delete<ScopeIterator>>::new());
        let mut generator_function = Local::<Function>::new();
        match kind {
            ScopeTargetKind::FUNCTION => {
                iterator.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(ScopeIterator::create_for_function(self.m_isolate, value.as_function())).0,
                ));
            }
            ScopeTargetKind::GENERATOR => {
                let generator_object = GeneratorObject::cast(value);
                if !generator_object.is_suspended() {
                    return MaybeLocal::new();
                }
                generator_function = generator_object.function();
                iterator.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(ScopeIterator::create_for_generator_object(self.m_isolate, value.as_())).0,
                ));
            }
        }
        if !iterator.to_bool() {
            return MaybeLocal::new();
        }
        let result = Array::make(self.m_isolate, 0);
        if !result
            .set_prototype(context, Local::from_local_primitive(null(self.m_isolate)))
            .from_maybe(Ptr::to(&mut false))
        {
            return MaybeLocal::new();
        }
        // [[Scopes]] reflects the runtime context chain: For generators, list the
        // generator's own scopes up to its function scope, then continue with the
        // closure's context chain like for functions (instead of the lexical outer
        // scopes). Empty scopes are omitted, except for a generator's own scope.
        let advance = {
            let generator_function = generator_function.p();
            let iterator = iterator.p();
            move || {
                if !generator_function.base.is_empty()
                    && matches!(iterator.get_type(), ScopeIteratorScopeType::ScopeTypeLocal)
                {
                    iterator.assign_move::<(), (), ()>(Ptr::to(
                        &mut rt::scoped(ScopeIterator::create_for_function(self.m_isolate, *generator_function)).0,
                    ));
                    generator_function.base.clear();
                } else {
                    iterator.advance();
                }
            }
        };
        while iterator.to_bool() && !iterator.done() {
            'next: {
                if !matches!(iterator.get_type(), ScopeIteratorScopeType::ScopeTypeLocal)
                    && matches!(iterator.get_variable_info(), ScopeIteratorVariableInfo::Empty)
                {
                    break 'next;
                }
                let scope = Object::make(self.m_isolate);
                if !self.add_internal_object(context, scope, V8InternalValueType::Scope) {
                    return MaybeLocal::new();
                }
                rt::object!(
                    String16,
                    name_suffix =
                        to_protocol_string_with_type_check(self.m_isolate, iterator.get_function_debug_name())
                );
                rt::scoped!(String16, description = String16::new());
                if name_suffix.length() != 0 {
                    rt::object!(String16, t = add(c" (".p(), name_suffix));
                    rt::temp!(t_2, String16);
                    rt::object!(
                        String16,
                        t_3 = (*t).add({
                            t_2.p().construct_from_str(c")".p());
                            t_2.live()
                        })
                    );
                    name_suffix.assign_move(t_3);
                }
                match iterator.get_type() {
                    ScopeIteratorScopeType::ScopeTypeGlobal => {
                        rt::object!(String16, t = add(c"Global".p(), name_suffix));
                        description.assign_move(t);
                    }
                    ScopeIteratorScopeType::ScopeTypeLocal => {
                        rt::object!(String16, t = add(c"Local".p(), name_suffix));
                        description.assign_move(t);
                    }
                    ScopeIteratorScopeType::ScopeTypeWith => {
                        rt::object!(String16, t = add(c"With Block".p(), name_suffix));
                        description.assign_move(t);
                    }
                    ScopeIteratorScopeType::ScopeTypeClosure => {
                        rt::object!(String16, t = add(c"Closure".p(), name_suffix));
                        description.assign_move(t);
                    }
                    ScopeIteratorScopeType::ScopeTypeCatch => {
                        rt::object!(String16, t = add(c"Catch".p(), name_suffix));
                        description.assign_move(t);
                    }
                    ScopeIteratorScopeType::ScopeTypeBlock => {
                        rt::object!(String16, t = add(c"Block".p(), name_suffix));
                        description.assign_move(t);
                    }
                    ScopeIteratorScopeType::ScopeTypeScript => {
                        rt::object!(String16, t = add(c"Script".p(), name_suffix));
                        description.assign_move(t);
                    }
                    ScopeIteratorScopeType::ScopeTypeEval => {
                        rt::object!(String16, t = add(c"Eval".p(), name_suffix));
                        description.assign_move(t);
                    }
                    ScopeIteratorScopeType::ScopeTypeModule => {
                        rt::object!(String16, t = add(c"Module".p(), name_suffix));
                        description.assign_move(t);
                    }
                    ScopeIteratorScopeType::ScopeTypeWasmExpressionStack => {
                        rt::object!(String16, t = add(c"Wasm Expression Stack".p(), name_suffix));
                        description.assign_move(t);
                    }
                }
                let object = iterator.get_object();
                create_data_property(
                    context,
                    scope,
                    Local::from_local(to_v8_string_internalized_str(self.m_isolate, c"description".p())),
                    Local::from_local(to_v8_string(self.m_isolate, description.p())),
                );
                create_data_property(
                    context,
                    scope,
                    Local::from_local(to_v8_string_internalized_str(self.m_isolate, c"object".p())),
                    Local::from_local_object(object),
                );
                create_data_property_array(context, result, result.length() as i32, Local::from_local_object(scope));
            }
            advance();
        }
        if !self.add_internal_object(context, Local::from_local_array(result), V8InternalValueType::ScopeList) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local_2(result)
    }

    pub unsafe fn function_scopes(&self, context: Local<Context>, function: Local<Function>) -> MaybeLocal<Value> {
        self.get_target_scopes(context, Local::from_local_function(function), ScopeTargetKind::FUNCTION)
    }

    pub unsafe fn generator_scopes(&self, context: Local<Context>, generator: Local<Value>) -> MaybeLocal<Value> {
        self.get_target_scopes(context, generator, ScopeTargetKind::GENERATOR)
    }

    pub unsafe fn collections_entries(&self, context: Local<Context>, collection: Local<Value>) -> MaybeLocal<Array> {
        let isolate = Isolate::get_current();
        let mut entries = Local::<Array>::new();
        let mut is_key_value = false;
        if !collection.is_object() || !collection.as_().preview_entries(is_key_value.p()).to_local(entries.p()) {
            return MaybeLocal::new();
        }
        let wrapped_entries = Array::make(isolate, 0);
        check!(!is_key_value || wrapped_entries.length() % 2 == 0, c"!isKeyValue || wrappedEntries->Length() % 2 == 0");
        if !wrapped_entries
            .set_prototype(context, Local::from_local_primitive(null(isolate)))
            .from_maybe(Ptr::to(&mut false))
        {
            return MaybeLocal::new();
        }
        let mut i: u32 = 0;
        while i < entries.length() {
            'next: {
                let mut item = Local::<Value>::new();
                if !entries.get_u32(context, i).to_local(item.p()) {
                    break 'next;
                }
                let mut value = Local::<Value>::new();
                if is_key_value && !entries.get_u32(context, i + 1).to_local(value.p()) {
                    break 'next;
                }
                let wrapper = Object::make(isolate);
                if !wrapper
                    .set_prototype(context, Local::from_local_primitive(null(isolate)))
                    .from_maybe(Ptr::to(&mut false))
                {
                    break 'next;
                }
                create_data_property(
                    context,
                    wrapper,
                    Local::from_local(to_v8_string_internalized_str(
                        isolate,
                        if is_key_value { c"key".p() } else { c"value".p() },
                    )),
                    item,
                );
                if is_key_value {
                    create_data_property(
                        context,
                        wrapper,
                        Local::from_local(to_v8_string_internalized_str(isolate, c"value".p())),
                        value,
                    );
                }
                if !self.add_internal_object(context, wrapper, V8InternalValueType::Entry) {
                    break 'next;
                }
                create_data_property_array(
                    context,
                    wrapped_entries,
                    wrapped_entries.length() as i32,
                    Local::from_local_object(wrapper),
                );
            }
            i = i.wrapping_add(if is_key_value { 2i32 } else { 1i32 } as u32);
        }
        MaybeLocal::from_local(wrapped_entries)
    }

    pub unsafe fn private_methods(&self, context: Local<Context>, receiver: Local<Value>) -> MaybeLocal<Array> {
        if !receiver.is_object() {
            return MaybeLocal::new();
        }
        let isolate = Isolate::get_current();
        rt::scoped!(LocalVector<Value>, names = LocalVector::<Value>::new(isolate));
        rt::scoped!(LocalVector<Value>, values = LocalVector::<Value>::new(isolate));
        let filter = private_member_filter::PRIVATE_METHODS;
        if !get_private_members(context, receiver.as_(), filter, names.p(), values.p()) || names.empty() {
            return MaybeLocal::new();
        }
        let result = Array::make(isolate, 0);
        if !result.set_prototype(context, Local::from_local_primitive(null(isolate))).from_maybe(Ptr::to(&mut false)) {
            return MaybeLocal::new();
        }
        let mut i: u32 = 0;
        while (i as usize) < names.size() {
            'next: {
                let name = *names.index(i as usize);
                let value = *values.index(i as usize);
                // DCHECK(value->is_function());
                let wrapper = Object::make(isolate);
                if !wrapper
                    .set_prototype(context, Local::from_local_primitive(null(isolate)))
                    .from_maybe(Ptr::to(&mut false))
                {
                    break 'next;
                }
                create_data_property(
                    context,
                    wrapper,
                    Local::from_local(to_v8_string_internalized_str(isolate, c"name".p())),
                    name,
                );
                create_data_property(
                    context,
                    wrapper,
                    Local::from_local(to_v8_string_internalized_str(isolate, c"value".p())),
                    value,
                );
                if !self.add_internal_object(context, wrapper, V8InternalValueType::PrivateMethod) {
                    break 'next;
                }
                create_data_property_array(context, result, result.length() as i32, Local::from_local_object(wrapper));
            }
            i = i.wrapping_add(1);
        }
        if !self.add_internal_object(context, Local::from_local_array(result), V8InternalValueType::PrivateMethodList) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(result)
    }

    pub unsafe fn internal_properties(&self, context: Local<Context>, value: Local<Value>) -> MaybeLocal<Array> {
        let mut properties = Local::<Array>::new();
        if !get_internal_properties(self.m_isolate, value).to_local(properties.p()) {
            return MaybeLocal::new();
        }
        let mut entries = Local::<Array>::new();
        if self.collections_entries(context, value).to_local(entries.p()) {
            create_data_property_array(
                context,
                properties,
                properties.length() as i32,
                Local::from_local(to_v8_string_internalized_str(self.m_isolate, c"[[Entries]]".p())),
            );
            create_data_property_array(
                context,
                properties,
                properties.length() as i32,
                Local::from_local_array(entries),
            );
        }
        if value.is_generator_object() {
            let mut scopes = Local::<Value>::new();
            if self.generator_scopes(context, value).to_local(scopes.p()) {
                create_data_property_array(
                    context,
                    properties,
                    properties.length() as i32,
                    Local::from_local(to_v8_string_internalized_str(self.m_isolate, c"[[Scopes]]".p())),
                );
                create_data_property_array(context, properties, properties.length() as i32, scopes);
            }
        }
        if value.is_function() {
            let function = value.as_function();
            let mut scopes = Local::<Value>::new();
            if self.function_scopes(context, function).to_local(scopes.p()) {
                create_data_property_array(
                    context,
                    properties,
                    properties.length() as i32,
                    Local::from_local(to_v8_string_internalized_str(self.m_isolate, c"[[Scopes]]".p())),
                );
                create_data_property_array(context, properties, properties.length() as i32, scopes);
            }
        }
        let mut private_methods = Local::<Array>::new();
        if self.private_methods(context, value).to_local(private_methods.p()) {
            create_data_property_array(
                context,
                properties,
                properties.length() as i32,
                Local::from_local(to_v8_string_internalized_str(self.m_isolate, c"[[PrivateMethods]]".p())),
            );
            create_data_property_array(
                context,
                properties,
                properties.length() as i32,
                Local::from_local_array(private_methods),
            );
        }
        MaybeLocal::from_local(properties)
    }

    pub unsafe fn query_objects(&self, context: Local<Context>, prototype: Local<Object>) -> Local<Array> {
        let isolate = Isolate::get_current();
        rt::scoped!(VectorObjectGlobal, v8_objects = VectorObjectGlobal::new());
        let mut predicate = MatchPrototypePredicate::new(self.m_inspector, context, prototype);
        isolate.get_heap_profiler().query_objects(context, predicate.p().cast(), v8_objects.p());
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let result_array = Array::make(self.m_inspector.isolate(), v8_objects.size() as i32);
        let mut i: usize = 0;
        while i < v8_objects.size() {
            create_data_property_array(
                context,
                result_array,
                i as i32,
                Local::from_local_object(v8_objects.index_mut(i).get(isolate)),
            );
            i += 1;
        }
        result_array
    }

    pub unsafe fn create_stack_trace(
        &self,
        v8_stack_trace: Local<StackTrace>,
    ) -> unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>> {
        V8StackTraceImpl::create(self.p(), v8_stack_trace, V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE)
    }

    #[cfg(not(feature = "libv8.so"))]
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
        self.m_inspector.client().dyn_max_async_call_stack_depth_changed(self.m_max_async_call_stack_depth);
        if max_async_call_stack_depth == 0 {
            self.all_async_tasks_canceled();
        }
        set_async_event_delegate(self.m_isolate, {
            let p_ = if max_async_call_stack_depth != 0 { self.p() } else { Ptr::<Self>::null() };
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<DebugDelegate>()).cast() }
        });
    }

    pub unsafe fn set_max_call_stack_size_to_capture(&self, agent: Ptr<V8RuntimeAgentImpl>, size: i32) {
        if size < 0 {
            self.m_max_call_stack_size_to_capture_map.erase_value(agent.p());
        } else {
            *self.m_max_call_stack_size_to_capture_map.index_copy_2(agent.p()).m() = size;
        }
        // The following logic is a bit complicated to decipher because we
        // want to retain backwards compatible semantics:
        //
        // (a) When no `Runtime` domain is enabled, we stick to the default
        //     maximum call stack size, but don't let V8 collect stack traces
        //     for uncaught exceptions.
        // (b) When `Runtime` is enabled for at least one front-end, we compute
        //     the maximum of the requested maximum call stack sizes of all the
        //     front-ends whose `Runtime` domains are enabled (which might be 0),
        //     and ask V8 to collect stack traces for uncaught exceptions.
        //
        // The latter allows performance test automation infrastructure to drive
        // browser via `Runtime` domain while still minimizing the performance
        // overhead of having the inspector attached - see the relevant design
        // document https://bit.ly/v8-cheaper-inspector-stack-traces for more
        if self.m_max_call_stack_size_to_capture_map.empty() {
            self.m().m_max_call_stack_size_to_capture = V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE;
            self.m_isolate.set_capture_stack_trace_for_uncaught_exceptions(false, 10, StackTrace::OVERVIEW);
        } else {
            self.m().m_max_call_stack_size_to_capture = 0;
            let begin = self.m_max_call_stack_size_to_capture_map.begin_mut();
            let end = self.m_max_call_stack_size_to_capture_map.end_mut();
            while !eq(begin, end) {
                let pair = begin.deref();
                if self.m_max_call_stack_size_to_capture < pair.second {
                    self.m().m_max_call_stack_size_to_capture = pair.second;
                }
                begin.inc();
            }
            self.m_isolate.set_capture_stack_trace_for_uncaught_exceptions(
                self.m_max_call_stack_size_to_capture > 0,
                self.m_max_call_stack_size_to_capture,
                StackTrace::OVERVIEW,
            );
        }
    }

    pub unsafe fn async_parent_for(
        &self,
        stack_trace_id: i32,
        async_parent: Ptr<shared_ptr<AsyncStackTrace>>,
        external_parent: Ptr<V8StackTraceId>,
    ) {
        let it = self.m_async_parents.find_2(stack_trace_id.p());
        if !eq_hash_const_iterator(it, self.m_async_parents.end()) {
            async_parent.assign_move(Ptr::to(&mut rt::scoped(it.second.lock()).0));
            if async_parent.to_bool() && async_parent.is_empty() {
                async_parent.assign_move(Ptr::to(&mut rt::scoped(rt::scoped(async_parent.parent()).0.lock()).0));
            }
        } else {
            let external_it = find_if_i32(
                self.m_external_parents.begin::<12>(),
                self.m_external_parents.end::<12>(),
                AsyncParentForClosure { stack_trace_id },
            );
            if !crate::lib::deque::eq(external_it, self.m_external_parents.end::<12>()) {
                external_parent.assign(external_it.second.p());
            }
        }
        // DCHECK_IMPLIES(!externalParent->is_invalid(), !*asyncParent);
        // DCHECK_IMPLIES(*asyncParent, externalParent->is_invalid());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncParentForClosure {
    pub stack_trace_id: i32,
}

impl AsyncParentForClosure {
    #[inline]
    pub unsafe fn call(&self, p: Ptr<pair<i32, V8StackTraceId>>) -> bool { p.first == self.stack_trace_id }
}

impl V8Debugger {
    pub unsafe fn stack_trace_for(
        &self,
        context_group_id: i32,
        id: Ptr<V8StackTraceId>,
    ) -> shared_ptr<AsyncStackTrace> {
        if !eq_isize_isize(self.debugger_id_for(context_group_id).pair(), id.debugger_id) {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let it = self.m_stored_stack_traces.find_mut_3(id.id.p());
        if eq(it, self.m_stored_stack_traces.end_mut()) {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        it.second.lock()
    }

    pub unsafe fn store_current_stack_trace(&self, description: Ptr<StringView>) -> V8StackTraceId {
        if self.m_max_async_call_stack_depth == 0 {
            rt::local!(v = V8StackTraceId::construct());
            return *v;
        }
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        let context_group_id = self.current_context_group_id();
        if context_group_id == 0 {
            rt::local!(v = V8StackTraceId::construct());
            return *v;
        }
        let dont_skip_frames: i32 = 0;
        rt::scoped!(
            shared_ptr<AsyncStackTrace>,
            async_stack = {
                rt::object!(String16, t = to_string16(description));
                AsyncStackTrace::capture(self.p(), t, dont_skip_frames)
            }
        );
        if !async_stack.to_bool() {
            rt::local!(v = V8StackTraceId::construct());
            return *v;
        }
        let id = AsyncStackTrace::store(self.p(), shared_ptr::new_copy(async_stack));
        self.m_all_async_stacks.push_back(async_stack.p());
        self.collect_old_async_stacks_if_needed();
        let should_pause = self.m_pause_on_async_call && context_group_id == self.m_target_context_group_id;
        if should_pause {
            self.m().m_pause_on_async_call = false;
            clear_stepping(self.m_isolate); // Cancel step into.
        }
        rt::local!(
            v = V8StackTraceId::construct_with_id_and_should_pause(
                id,
                self.debugger_id_for(context_group_id).pair(),
                should_pause
            )
        );
        *v
    }

    pub unsafe fn store_stack_trace(&self, mut async_stack: shared_ptr<AsyncStackTrace>) -> usize {
        let _async_stack = rt::guard(async_stack.p());
        self.m().m_last_stack_trace_id = self.m_last_stack_trace_id.wrapping_add(1);
        let id = self.m_last_stack_trace_id;
        self.m_stored_stack_traces.index_copy(id.p()).assign(async_stack);
        id
    }

    pub unsafe fn external_async_task_started(&self, parent: Ptr<V8StackTraceId>) {
        if self.m_max_async_call_stack_depth == 0 || parent.is_invalid() {
            return;
        }
        self.m_current_external_parent.push_back_copy_v8_stack_trace_id(parent);
        self.m_current_async_parent.emplace_back();
        self.m_current_tasks.push_back_move(Ptr::new(parent.id as *mut rt::c_void));
        if !parent.should_pause {
            return;
        }
        let did_have_break = self.has_scheduled_break_on_next_function_call();
        self.m().m_external_async_task_pause_requested = true;
        if did_have_break {
            return;
        }
        self.m().m_target_context_group_id = self.current_context_group_id();
        set_break_on_next_function_call(self.m_isolate);
    }

    pub unsafe fn external_async_task_finished(&self, parent: Ptr<V8StackTraceId>) {
        if self.m_max_async_call_stack_depth == 0 || self.m_current_external_parent.empty() {
            return;
        }
        self.m_current_external_parent.pop_back();
        self.m_current_async_parent.pop_back_2();
        // DCHECK(m_currentTasks.back() == reinterpret_cast<void*>(parent.id));
        self.m_current_tasks.pop_back();
        if !parent.should_pause {
            return;
        }
        self.m().m_external_async_task_pause_requested = false;
        if self.has_scheduled_break_on_next_function_call() {
            return;
        }
        clear_break_on_next_function_call(self.m_isolate);
    }

    pub unsafe fn async_task_scheduled(&self, task_name: Ptr<StringView>, task: Ptr<rt::c_void>, recurring: bool) {
        let dont_skip_frames: i32 = 0;
        self.async_task_scheduled_for_stack(task_name, task, recurring, dont_skip_frames);
        self.async_task_candidate_for_stepping(task);
    }

    pub unsafe fn async_task_canceled(&self, task: Ptr<rt::c_void>) {
        self.async_task_canceled_for_stack(task);
        self.async_task_canceled_for_stepping(task);
    }

    pub unsafe fn async_task_started(&self, task: Ptr<rt::c_void>) {
        self.async_task_started_for_stack(task);
        self.async_task_started_for_stepping(task);
    }

    pub unsafe fn async_task_finished(&self, task: Ptr<rt::c_void>) {
        self.async_task_finished_for_stepping(task);
        self.async_task_finished_for_stack(task);
    }

    pub unsafe fn async_task_scheduled_for_stack(
        &self,
        task_name: Ptr<StringView>,
        task: Ptr<rt::c_void>,
        recurring: bool,
        skip_frame_count: i32,
    ) {
        if self.m_max_async_call_stack_depth == 0 {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        rt::scoped!(
            shared_ptr<AsyncStackTrace>,
            async_stack = {
                rt::object!(String16, t = to_string16(task_name));
                AsyncStackTrace::capture(self.p(), t, skip_frame_count)
            }
        );
        if async_stack.to_bool() {
            self.m_async_task_stacks.index_copy(task.p()).assign(async_stack);
            if recurring {
                self.m_recurring_tasks.insert_copy(task.p());
            }
            self.m_all_async_stacks.push_back(async_stack.p());
            self.collect_old_async_stacks_if_needed();
        }
    }

    pub unsafe fn async_task_canceled_for_stack(&self, task: Ptr<rt::c_void>) {
        if self.m_max_async_call_stack_depth == 0 {
            return;
        }
        self.m_async_task_stacks.erase_value_2(task.p());
        self.m_recurring_tasks.erase_value(task.p());
    }

    pub unsafe fn async_task_started_for_stack(&self, task: Ptr<rt::c_void>) {
        if self.m_max_async_call_stack_depth == 0 {
            return;
        }
        // Needs to support following order of events:
        // - asyncTaskScheduled
        //   <-- attached here -->
        // - asyncTaskStarted
        // - asyncTaskCanceled <-- canceled before finished
        //   <-- async stack requested here -->
        // - asyncTaskFinished
        self.m_current_tasks.push_back_copy(task);
        let stack_it = self.m_async_task_stacks.find_mut_3(task.p());
        if !eq(stack_it, self.m_async_task_stacks.end_mut()) && !stack_it.second.expired() {
            rt::scoped!(shared_ptr<AsyncStackTrace>, stack = shared_ptr::with_weak_ptr(stack_it.second));
            self.m_current_async_parent.push_back_copy_7(stack.p());
        } else {
            self.m_current_async_parent.emplace_back();
        }
        self.m_current_external_parent.emplace_back_3();
    }

    pub unsafe fn async_task_finished_for_stack(&self, task: Ptr<rt::c_void>) {
        if self.m_max_async_call_stack_depth == 0 {
            return;
        }
        // We could start instrumenting half way and the stack is empty.
        if self.m_current_tasks.empty() {
            return;
        }
        // DCHECK(m_currentTasks.back() == task);
        self.m_current_tasks.pop_back();
        self.m_current_async_parent.pop_back_2();
        self.m_current_external_parent.pop_back();
        if hash_table::eq_hash_const_iterator(
            self.m_recurring_tasks.find_mut(task.p()),
            self.m_recurring_tasks.end_mut(),
        ) {
            self.async_task_canceled_for_stack(task);
        }
    }

    pub unsafe fn async_task_candidate_for_stepping(&self, task: Ptr<rt::c_void>) {
        if !self.m_pause_on_async_call {
            return;
        }
        let context_group_id = self.current_context_group_id();
        if context_group_id != self.m_target_context_group_id {
            return;
        }
        self.m().m_task_with_scheduled_break = task;
        self.m().m_pause_on_async_call = false;
        clear_stepping(self.m_isolate); // Cancel step into.
    }

    pub unsafe fn async_task_started_for_stepping(&self, task: Ptr<rt::c_void>) {
        // TODO(kozyatinskiy): we should search task in async chain to support
        // blackboxing.
        if task != self.m_task_with_scheduled_break {
            return;
        }
        let did_have_break = self.has_scheduled_break_on_next_function_call();
        self.m().m_task_with_scheduled_break_pause_requested = true;
        if did_have_break {
            return;
        }
        self.m().m_target_context_group_id = self.current_context_group_id();
        set_break_on_next_function_call(self.m_isolate);
    }

    pub unsafe fn async_task_finished_for_stepping(&self, task: Ptr<rt::c_void>) {
        if task != self.m_task_with_scheduled_break {
            return;
        }
        self.m().m_task_with_scheduled_break = Ptr::null();
        self.m().m_task_with_scheduled_break_pause_requested = false;
        if self.has_scheduled_break_on_next_function_call() {
            return;
        }
        clear_break_on_next_function_call(self.m_isolate);
    }

    pub unsafe fn async_task_canceled_for_stepping(&self, task: Ptr<rt::c_void>) {
        self.async_task_finished_for_stepping(task);
    }

    pub unsafe fn async_stack_trace_captured(&self, mut id: i32) {
        rt::scoped!(shared_ptr<AsyncStackTrace>, async_stack = self.current_async_parent());
        if async_stack.to_bool() {
            self.m_async_parents.emplace_ref_shared_ptr_ref(id.p(), async_stack.p());
        }
        let mut external_parent = self.current_external_parent();
        if !external_parent.is_invalid() {
            self.m_external_parents.push_back::<12>(Ptr::to(&mut make_pair::<
                Ptr<i32>,
                Ptr<V8StackTraceId>,
                _,
                _,
                i32,
                V8StackTraceId,
            >(id, external_parent.p())));
        }
    }

    pub unsafe fn all_async_tasks_canceled(&self) {
        self.m_async_task_stacks.clear();
        self.m_recurring_tasks.clear();
        self.m_current_async_parent.clear_2();
        self.m_current_external_parent.clear();
        self.m_current_tasks.clear();
        self.m_current_async_parent.clear_2();
        self.m_external_parents.clear_2::<12, 12>();
        self.m_all_async_stacks.clear();
    }

    pub unsafe fn mute_script_parsed_events(&self) {
        self.m().m_ignore_script_parsed_events_counter = self.m_ignore_script_parsed_events_counter.wrapping_add(1);
    }

    pub unsafe fn unmute_script_parsed_events(&self) {
        self.m().m_ignore_script_parsed_events_counter = self.m_ignore_script_parsed_events_counter.wrapping_sub(1);
        rt::dcheck!(self.m_ignore_script_parsed_events_counter >= 0);
    }

    pub unsafe fn capture_stack_trace(
        &self,
        full_stack: bool,
    ) -> unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>> {
        let context_group_id = self.current_context_group_id();
        if context_group_id == 0 {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let mut stack_size: i32 = 1;
        if full_stack {
            stack_size = V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE;
        } else {
            self.m_inspector.for_each_session(
                context_group_id,
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                        let stack_size = stack_size.p();
                        move |session: Ptr<V8InspectorSessionImpl>| {
                            if session.runtime_agent().enabled() {
                                *stack_size.m() = self.max_call_stack_size_to_capture();
                            }
                        }
                    }))
                    .0,
                ),
            );
        }
        V8StackTraceImpl::capture(self.p(), stack_size)
    }

    pub unsafe fn current_context_group_id(&self) -> i32 {
        if !self.m_isolate.in_context() {
            return 0;
        }
        let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
        self.m_inspector.context_group_id(self.m_isolate.get_current_context())
    }

    pub unsafe fn collect_old_async_stacks_if_needed(&self) {
        if self.m_all_async_stacks.size() <= self.m_max_async_call_stacks {
            return;
        }
        let half_of_limit_rounded_up = self.m_max_async_call_stacks / 2 + self.m_max_async_call_stacks % 2;
        while self.m_all_async_stacks.size() > half_of_limit_rounded_up {
            self.m_all_async_stacks.pop_front();
        }
        cleanup_expired_weak_pointers(self.m_async_task_stacks.p());
        cleanup_expired_weak_pointers(self.m_cached_stack_frames.p());
        cleanup_expired_weak_pointers(self.m_async_parents.p());
        cleanup_expired_weak_pointers(self.m_stored_stack_traces.p());
        let mut it = self.m_recurring_tasks.begin_mut();
        while ne_hash_const_iterator(it, self.m_recurring_tasks.end_mut()) {
            if eq(self.m_async_task_stacks.find_mut_3(it.deref()), self.m_async_task_stacks.end_mut()) {
                it = self.m_recurring_tasks.erase(it);
            } else {
                it.inc();
            }
        }
        if self.m_external_parents.size() > MAX_EXTERNAL_PARENTS {
            let half_of_external_parents = self.m_external_parents.size().wrapping_add(1) / 2;
            while self.m_external_parents.size() > half_of_external_parents {
                self.m_external_parents.pop_front_2::<12>();
            }
        }
    }

    pub unsafe fn symbolize(&self, v8_frame: Local<StackFrame>) -> shared_ptr<v8_stack_trace_impl::StackFrame> {
        let script_id = v8_frame.get_script_id();
        let location = v8_frame.get_location();
        let line_number = location.get_line_number();
        let column_number = location.get_column_number();
        let mut key = CachedStackFrameKey { script_id, line_number, column_number };
        rt::object!(String16, function_name = to_protocol_string(self.isolate(), v8_frame.get_function_name()));
        let it = self.m_cached_stack_frames.find_mut_3(key.p());
        let mut stack_frame = <shared_ptr<v8_stack_trace_impl::StackFrame>>::new();
        let _stack_frame = rt::guard(stack_frame.p());
        if !eq(it, self.m_cached_stack_frames.end_mut())
            && stack_frame.assign_move(Ptr::to(&mut rt::scoped(it.second.lock()).0)).to_bool()
        {
            if (*stack_frame.function_name()).eq(function_name) {
                // DCHECK_EQ(stackFrame->sourceURL(), toProtocolString(isolate(), v8Frame->get_script_name_or_source_url()));
                core::mem::forget(_stack_frame);
                return stack_frame;
            }
        }
        rt::object!(
            String16,
            source_url = to_protocol_string(self.isolate(), v8_frame.get_script_name_or_source_url())
        );
        let has_source_url_comment =
            v8_frame.get_script_name().ne(Ptr::to(&mut v8_frame.get_script_name_or_source_url()));
        stack_frame.assign_move(Ptr::to(
            &mut rt::scoped({
                let function_name_2 = function_name;
                let source_url_2 = source_url;
                let a = v8_frame.is_script_opaque();
                make_shared_stack_frame(
                    function_name_2,
                    script_id,
                    source_url_2,
                    line_number,
                    column_number,
                    has_source_url_comment,
                    a,
                )
            })
            .0,
        ));
        self.m_cached_stack_frames.emplace_ref_shared_ptr_ref(key.p(), stack_frame.p());
        core::mem::forget(_stack_frame);
        stack_frame
    }

    pub unsafe fn set_max_async_task_stacks_for_test(&self, limit: i32) {
        self.m().m_max_async_call_stacks = 0;
        self.collect_old_async_stacks_if_needed();
        self.m().m_max_async_call_stacks = limit as usize;
    }

    pub unsafe fn debugger_id_for(&self, context_group_id: i32) -> V8DebuggerId {
        let it = self.m_context_group_id_to_debugger_id.find_mut_3(context_group_id.p());
        if !eq(it, self.m_context_group_id_to_debugger_id.end_mut()) {
            return it.second;
        }
        let debugger_id = V8DebuggerId::generate(self.m_inspector);
        self.m_context_group_id_to_debugger_id.insert_hash_value_type(
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            Ptr::to(&mut make_pair::<Ptr<i32>, Ptr<V8DebuggerId>, _, _, i32, V8DebuggerId>(
                context_group_id,
                debugger_id,
            )),
        );
        debugger_id
    }

    pub unsafe fn add_internal_object(
        &self,
        context: Local<Context>,
        object: Local<Object>,
        type_: V8InternalValueType,
    ) -> bool {
        let context_id = InspectedContext::context_id_with_context(context);
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = self.m_inspector.get_context(context_id));
        if inspected_context.to_bool() { inspected_context.add_internal_object(object, type_) } else { false }
    }

    pub unsafe fn dump_async_task_stacks_state_for_test(&self) {
        rt::fprintf(*stdout.p(), c"Async stacks count: %zu\n".p(), rt::va!(self.m_all_async_stacks.size()));
        rt::fprintf(*stdout.p(), c"Scheduled async tasks: %zu\n".p(), rt::va!(self.m_async_task_stacks.size()));
        rt::fprintf(*stdout.p(), c"Recurring async tasks: %zu\n".p(), rt::va!(self.m_recurring_tasks.size()));
        rt::fprintf(*stdout.p(), c"\n".p(), rt::va!());
    }

    pub unsafe fn has_scheduled_break_on_next_function_call(&self) -> bool {
        self.m_pause_on_next_call_requested
            || self.m_task_with_scheduled_break_pause_requested
            || self.m_external_async_task_pause_requested
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_debugger.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
