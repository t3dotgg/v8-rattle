// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger.cc, src/inspector/v8-debugger.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::gen_::src::inspector::protocol::Debugger;
use crate::gen_::src::inspector::protocol::Debugger::{ANY, CURRENT};
use crate::gen_::src::inspector::protocol::Runtime::TerminateExecutionCallbackImpl;
use crate::imports::stdout;
use crate::include::{v8_debug, v8_script};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_function::Function;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_inspector::{StringView, V8InspectorClient, V8InspectorClientVtable, V8StackTraceId};
use crate::include::v8_isolate::{AllowJavascriptExecutionScope, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Name, String, null};
use crate::include::v8_profiler::{HeapProfiler, QueryObjectPredicate};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::hash_table;
use crate::lib::algorithm::find_if;
use crate::lib::deque::{DequeI32PairAllocator, DequeIteratorI32Pair, eq_2};
use crate::lib::functional::{HashPtr, __policy_storage, equal_to, function, hash};
use crate::lib::hash_table::{
    HashConstIteratorVoidPtrHashNodePtr, HashNodeI32V8DebuggerAgentImpl, HashNodeI32V8RuntimeAgentImpl,
    HashNodeV8DebuggerId, __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_destructor,
    ne_hash_const_iterator,
};
use crate::lib::list::ListAsyncStackTrace;
use crate::lib::map::{MapI32UnorderedSet, __map_iterator, ne};
use crate::lib::memory::{
    UniquePtrLocation, UniquePtrScopeIterator, UniquePtrTerminateExecutionCallback, UniquePtrV8StackTrace,
    UniquePtrV8StackTraceImpl, allocator, shared_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_153_VALUE, source_location};
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeIteratorI32UnorderedSet, TreeNodeI32UnorderedSet};
use crate::lib::unordered_map::{
    UnorderedMapAsyncStackTraceI32, UnorderedMapAsyncStackTraceUsize, UnorderedMapAsyncStackTraceVoid,
    UnorderedMapI32V8DebuggerAgentImpl, UnorderedMapI32V8RuntimeAgentImpl, UnorderedMapStackFrame,
    UnorderedMapV8DebuggerId, __hash_map_const_iterator, __hash_map_iterator, eq, eq_hash_const_iterator,
    unordered_map,
};
use crate::lib::unordered_set::{UnorderedSetI32EqualTo, UnorderedSetVoid};
use crate::lib::utility::{make_pair, make_pair_4, pair};
use crate::lib::vector::{
    VectorAsyncStackTrace, VectorI32Allocator, VectorObjectGlobalAllocator, VectorScriptGlobalAllocator,
    VectorV8DebuggerScriptUniquePtrAllocator, VectorV8StackTraceId, VectorVoidPtrAllocator_2,
};
use crate::opaque::__hash_value_type;
use crate::src::base::container_utils;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, unreachable};
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::copies::lib::memory::{make_shared_stack_frame, make_unique_v8_debugger_script};
use crate::src::copies::lib::utility::eq_isize_isize;
use crate::src::debug::debug_interface::{
    ActionAfterInstrumentation, AsyncEventDelegate, AsyncEventDelegateVtable, BreakReason, DebugDelegate,
    ExceptionBreakState, ExceptionType, GeneratorObject, ScopeIterator, ScopeIteratorScopeType,
    ScopeIteratorVariableInfo, ScopeIteratorVtable, Script, StepAction, break_right_now, can_break_program,
    change_break_on_exception, clear_break_on_next_function_call, clear_stepping, create_message_from_exception,
    enter_debugging_for_isolate, get_context_scripts, get_creation_context, get_inspector, get_internal_properties,
    get_loaded_scripts, get_private_members, leave_debugging_for_isolate, prepare_restart_frame, prepare_step,
    private_member_filter, remove_breakpoint, set_async_event_delegate, set_break_on_next_function_call,
    set_break_points_active, set_debug_delegate, set_terminate_on_resume,
};
use crate::src::debug::interface_types::{DebugAsyncActionType, Location};
use crate::src::execution::microtask_queue;
use crate::src::heap::cppgc_internal::stats_collector::ConstructCopy;
use crate::src::inspector::inspected_context::{InspectedContext, V8InternalValueType};
use crate::src::inspector::string_16::{String16, add};
use crate::src::inspector::string_util::{
    to_protocol_string, to_protocol_string_with_type_check, to_string16, to_string_view, to_v8_string,
    to_v8_string_internalized_str,
};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame, V8StackTraceImpl};
use crate::src::inspector::v8_value_utils::{create_data_property, create_data_property_array};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use rt::offset_of;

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
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).max_depth = (*p1).max_depth;
        Global::<Object>::construct_move(&raw mut (*this).additional_parameters, &raw mut (*p1).additional_parameters);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).max_depth = (*p1).max_depth;
        Global::<Object>::assign(&raw mut (*this).additional_parameters, &raw mut (*p1).additional_parameters);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Global::<Object>::destroy(&raw mut (*this).additional_parameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapOptions {
    pub mode: WrapMode,
    pub serialization_options: WrapSerializationOptions,
}

impl WrapOptions {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).mode = (*p1).mode;
        WrapSerializationOptions::construct_move(
            &raw mut (*this).serialization_options,
            &raw mut (*p1).serialization_options,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).mode = (*p1).mode;
        WrapSerializationOptions::assign_move(
            &raw mut (*this).serialization_options,
            &raw mut (*p1).serialization_options,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WrapSerializationOptions::destroy(&raw mut (*this).serialization_options);
    }
}

impl ConstructCopy<*mut WrapOptions> for WrapOptions {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { WrapOptions::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for WrapOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WrapOptions::destroy(this) }
}

impl rt::Destroy for WrapOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut WrapOptions) { WrapOptions::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger {
    pub base_debug_delegate: DebugDelegate,
    pub base_async_event_delegate: AsyncEventDelegate,
    pub m_isolate: *mut Isolate,
    pub m_inspector: *mut V8InspectorImpl,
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
    pub m_continue_to_location_stack: UniquePtrV8StackTraceImpl,
    pub m_cached_stack_frames: UnorderedMapStackFrame,
    pub m_async_task_stacks: UnorderedMapAsyncStackTraceVoid,
    pub m_recurring_tasks: UnorderedSetVoid,
    pub m_max_async_call_stacks: usize,
    pub m_max_async_call_stack_depth: i32,
    pub m_max_call_stack_size_to_capture: i32,
    pub m_current_tasks: VectorVoidPtrAllocator_2,
    pub m_current_async_parent: VectorAsyncStackTrace,
    pub m_current_external_parent: VectorV8StackTraceId,
    pub m_async_parents: UnorderedMapAsyncStackTraceI32,
    pub m_external_parents: DequeI32PairAllocator,
    /// V8Debugger owns all the async stacks, while most of the other references
    /// are weak, which allows to collect some stacks when there are too many.
    pub m_all_async_stacks: ListAsyncStackTrace,
    pub m_max_async_call_stack_depth_map: UnorderedMapI32V8DebuggerAgentImpl,
    pub m_max_call_stack_size_to_capture_map: UnorderedMapI32V8RuntimeAgentImpl,
    pub m_task_with_scheduled_break: *mut rt::c_void,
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
    pub m_terminate_execution_callback: UniquePtrTerminateExecutionCallback,
    pub m_terminate_execution_callback_context: Global<Context>,
    pub m_terminate_execution_callback_microtask_queue: BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    pub m_terminate_execution_reported: bool,
}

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
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).m_isolate }

    #[inline]
    pub unsafe fn is_paused(this: *const Self) -> bool { (*this).m_paused_context_group_id != 0 }

    #[inline]
    pub unsafe fn max_async_call_chain_depth(this: *mut Self) -> i32 { (*this).m_max_async_call_stack_depth }

    #[inline]
    pub unsafe fn max_call_stack_size_to_capture(this: *const Self) -> i32 { (*this).m_max_call_stack_size_to_capture }

    #[inline]
    pub unsafe fn inspector(this: *mut Self) -> *mut V8InspectorImpl { (*this).m_inspector }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerVtable {
    pub destroy: unsafe fn(*mut V8Debugger),
    pub delete: unsafe fn(*mut V8Debugger),
    pub script_compiled: unsafe fn(*mut V8Debugger, usize, bool),
    pub break_program_requested: unsafe fn(*mut V8Debugger, usize, *const VectorI32Allocator, u32),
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
            type_info: std::ptr::null(),
            slots: V8DebuggerVtable {
                destroy: V8Debugger::destroy,
                delete: |p0| unsafe {
                    V8Debugger::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                script_compiled: |p0, p1, p2| unsafe { V8Debugger::script_compiled(p0, rt::same_bytes(p1), p2) },
                break_program_requested: |p0, p1, p2, p3| unsafe {
                    V8Debugger::break_program_requested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
                },
                break_on_instrumentation: |p0, p1, p2| unsafe {
                    V8Debugger::break_on_instrumentation(p0, rt::same_bytes(p1), p2) as i32
                },
                exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
                    V8Debugger::exception_thrown(
                        p0,
                        rt::same_bytes(p1),
                        rt::same_bytes(p2),
                        rt::same_bytes(p3),
                        p4,
                        ExceptionType::exception_type(p5),
                    )
                },
                is_function_blackboxed: |p0, p1, p2, p3| unsafe {
                    V8Debugger::is_function_blackboxed(p0, rt::same_bytes(p1), p2, p3)
                },
                should_be_skipped: |p0, p1, p2, p3| unsafe {
                    V8Debugger::should_be_skipped(p0, rt::same_bytes(p1), p2, p3)
                },
                should_enter_function: |p0, p1, p2, p3| unsafe {
                    V8Debugger::should_enter_function(p0, rt::same_bytes(p1), p2, p3)
                },
                breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
                    V8Debugger::breakpoint_condition_evaluated(p0, rt::same_bytes(p1), p2, p3, rt::same_bytes(p4))
                },
                async_event_occurred: |p0, p1, p2, p3, p4| unsafe {
                    V8Debugger::async_event_occurred(p0, DebugAsyncActionType::debug_async_action_type(p1), p2, p3, p4)
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(V8Debugger, base_async_event_delegate) as isize),
            type_info: std::ptr::null(),
            slots: AsyncEventDelegateVtable {
                destroy: |p0| unsafe {
                    V8Debugger::destroy(
                        (p0 as *mut u8).sub(offset_of!(V8Debugger, base_async_event_delegate)) as *mut V8Debugger
                    )
                },
                delete: |p0| unsafe {
                    V8Debugger::destroy(
                        (p0 as *mut u8).sub(offset_of!(V8Debugger, base_async_event_delegate)) as *mut V8Debugger
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(V8Debugger, base_async_event_delegate)) as *mut rt::c_void
                    );
                },
                async_event_occurred: |p0, p1, p2, p3, p4| unsafe {
                    V8Debugger::async_event_occurred(
                        (p0 as *mut u8).sub(offset_of!(V8Debugger, base_async_event_delegate)) as *mut V8Debugger,
                        DebugAsyncActionType::debug_async_action_type(p1),
                        p2,
                        p3,
                        p4,
                    )
                },
            },
        },
    ));

pub const MAX_ASYNC_TASK_STACKS: usize = 8 * 1024;

pub const MAX_EXTERNAL_PARENTS: usize = 1 * 1024;

pub const NO_BREAKPOINT_ID: i32 = 0;

pub unsafe fn cleanup_expired_weak_pointers<T: Copy, U: Copy, V: Copy, W: Copy>(
    map: *mut unordered_map<T, weak_ptr<U>, V, W>,
) where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    >: rt::Destroy,
{
    let mut it = unordered_map::<T, weak_ptr<U>, V, W>::begin(map);
    while !eq::<T, weak_ptr<U>>(it, unordered_map::<T, weak_ptr<U>, V, W>::end(map)) {
        if (*it.arrow()).second.expired() {
            it = unordered_map::<T, weak_ptr<U>, V, W>::erase(map, it);
        } else {
            __hash_map_iterator::<
                __hash_iterator<*mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
            >::inc(&raw mut it);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchPrototypePredicate {
    pub base: QueryObjectPredicate,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_context: Local<Context>,
    pub m_prototype: Local<Value>,
}

impl MatchPrototypePredicate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { QueryObjectPredicate::destroy(this as *mut QueryObjectPredicate); }

    #[inline]
    pub unsafe fn new(inspector: *mut V8InspectorImpl, context: Local<Context>, prototype: Local<Object>) -> Self {
        let mut this = Self {
            base: QueryObjectPredicate::new(),
            m_inspector: inspector,
            m_context: context,
            m_prototype: Local::<Value>::from_local_object(prototype),
        };
        this.base.vptr = &raw const MATCH_PROTOTYPE_PREDICATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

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
    pub destroy: unsafe fn(*mut MatchPrototypePredicate),
    pub delete: unsafe fn(*mut MatchPrototypePredicate),
    pub filter: unsafe fn(*mut MatchPrototypePredicate, usize) -> bool,
}

pub static MATCH_PROTOTYPE_PREDICATE_VTABLE: rt::Const<(rt::VTable<MatchPrototypePredicateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatchPrototypePredicateVtable {
            destroy: MatchPrototypePredicate::destroy,
            delete: |p0| unsafe {
                MatchPrototypePredicate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            filter: |p0, p1| unsafe { MatchPrototypePredicate::filter(p0, rt::same_bytes(p1)) },
        },
    },));

impl V8Debugger {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, inspector: *mut V8InspectorImpl) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base_async_event_delegate = AsyncEventDelegate::new();
        (*this).base_debug_delegate.vptr = &raw const V8_DEBUGGER_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_async_event_delegate.vptr = &raw const V8_DEBUGGER_VTABLE.0.1.slots as *const rt::Table;
        (*this).m_isolate = isolate;
        (*this).m_inspector = inspector;
        (*this).m_enable_count = 0;
        (*this).m_breakpoints_active_count = 0;
        (*this).m_ignore_script_parsed_events_counter = 0;
        (*this).m_original_heap_limit = 0;
        (*this).m_scheduled_oom_break = false;
        (*this).m_target_context_group_id = 0;
        (*this).m_paused_context_group_id = 0;
        (*this).m_instrumentation_pause = false;
        (*this).m_requested_pause_after_instrumentation = false;
        (*this).m_continue_to_location_breakpoint_id = NO_BREAKPOINT_ID;
        String16::construct(&raw mut (*this).m_continue_to_location_target_call_frames);
        (*this).m_continue_to_location_stack = UniquePtrV8StackTraceImpl::new();
        (*this).m_cached_stack_frames = UnorderedMapStackFrame::new();
        (*this).m_async_task_stacks = UnorderedMapAsyncStackTraceVoid::new();
        (*this).m_recurring_tasks = UnorderedSetVoid::new();
        (*this).m_max_async_call_stacks = MAX_ASYNC_TASK_STACKS;
        (*this).m_max_async_call_stack_depth = 0;
        (*this).m_max_call_stack_size_to_capture = V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE;
        (*this).m_current_tasks = VectorVoidPtrAllocator_2::new();
        (*this).m_current_async_parent = VectorAsyncStackTrace::new();
        (*this).m_current_external_parent = VectorV8StackTraceId::new();
        (*this).m_async_parents = UnorderedMapAsyncStackTraceI32::new();
        (*this).m_external_parents = DequeI32PairAllocator::new();
        ListAsyncStackTrace::construct(&raw mut (*this).m_all_async_stacks);
        (*this).m_max_async_call_stack_depth_map = UnorderedMapI32V8DebuggerAgentImpl::new();
        (*this).m_max_call_stack_size_to_capture_map = UnorderedMapI32V8RuntimeAgentImpl::new();
        (*this).m_task_with_scheduled_break = std::ptr::null_mut::<rt::c_void>();
        (*this).m_external_async_task_pause_requested = false;
        (*this).m_task_with_scheduled_break_pause_requested = false;
        (*this).m_pause_on_next_call_requested = false;
        (*this).m_pause_on_exceptions_state = ExceptionBreakState::NoBreakOnException;
        (*this).m_pause_on_async_call = false;
        (*this).m_stored_stack_traces = UnorderedMapAsyncStackTraceUsize::new();
        (*this).m_last_stack_trace_id = 0;
        (*this).m_context_group_id_to_debugger_id = UnorderedMapV8DebuggerId::new();
        (*this).m_terminate_execution_callback = UniquePtrTerminateExecutionCallback::new();
        (*this).m_terminate_execution_callback_context = Global::<Context>::new();
        (*this).m_terminate_execution_callback_microtask_queue =
            BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_153_VALUE.p(),
            }));
        (*this).m_terminate_execution_reported = true;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_debug_delegate.vptr = &raw const V8_DEBUGGER_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_async_event_delegate.vptr = &raw const V8_DEBUGGER_VTABLE.0.1.slots as *const rt::Table;
        Isolate::remove_call_completed_callback((*this).m_isolate, Some(Self::terminate_execution_completed_callback));
        let microtask_queue = BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::get(
            &raw const (*this).m_terminate_execution_callback_microtask_queue,
        );
        if !microtask_queue.is_null() {
            microtask_queue::MicrotaskQueue::remove_microtasks_completed_callback(
                microtask_queue as *mut microtask_queue::MicrotaskQueue,
                Some(Self::terminate_execution_completed_callback_ignoring_data),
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
        UniquePtrTerminateExecutionCallback::destroy::<(), (), ()>(&raw mut (*this).m_terminate_execution_callback);
        UnorderedMapV8DebuggerId::destroy(&raw mut (*this).m_context_group_id_to_debugger_id);
        UnorderedMapAsyncStackTraceUsize::destroy_2(&raw mut (*this).m_stored_stack_traces);
        UnorderedMapI32V8RuntimeAgentImpl::destroy(&raw mut (*this).m_max_call_stack_size_to_capture_map);
        UnorderedMapI32V8DebuggerAgentImpl::destroy(&raw mut (*this).m_max_async_call_stack_depth_map);
        ListAsyncStackTrace::destroy_2(&raw mut (*this).m_all_async_stacks);
        DequeI32PairAllocator::destroy::<12, 12>(&raw mut (*this).m_external_parents);
        UnorderedMapAsyncStackTraceI32::destroy_2(&raw mut (*this).m_async_parents);
        VectorV8StackTraceId::destroy(&raw mut (*this).m_current_external_parent);
        VectorAsyncStackTrace::destroy_2(&raw mut (*this).m_current_async_parent);
        VectorVoidPtrAllocator_2::destroy(&raw mut (*this).m_current_tasks);
        UnorderedSetVoid::destroy(&raw mut (*this).m_recurring_tasks);
        UnorderedMapAsyncStackTraceVoid::destroy_2(&raw mut (*this).m_async_task_stacks);
        UnorderedMapStackFrame::destroy_2(&raw mut (*this).m_cached_stack_frames);
        UniquePtrV8StackTraceImpl::destroy::<(), (), ()>(&raw mut (*this).m_continue_to_location_stack);
        String16::destroy(&raw mut (*this).m_continue_to_location_target_call_frames);
        AsyncEventDelegate::destroy(&raw mut (*this).base_async_event_delegate);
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
            Some(Self::near_heap_limit_callback),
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
            Some(Self::near_heap_limit_callback),
            (*this).m_original_heap_limit,
        );
        (*this).m_original_heap_limit = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableClosure {
    pub scheduled_oom_break: *mut bool,
    pub has_agent_accepts_pause: *mut bool,
}

impl DisableClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::accepts_pause(
            V8InspectorSessionImpl::debugger_agent(session),
            *(*this).scheduled_oom_break,
        ) {
            *(*this).has_agent_accepts_pause = true;
        }
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for DisableClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) { DisableClosure::call(this, session) }
}

impl V8Debugger {
    pub unsafe fn is_paused_in_context_group(this: *const Self, context_group_id: i32) -> bool {
        Self::is_paused(this) && (*this).m_paused_context_group_id == context_group_id
    }

    pub unsafe fn enabled(this: *const Self) -> bool { (*this).m_enable_count > 0 }

    /// Each script inherits debug data from v8::Context where it has been
    /// compiled.
    /// Only scripts whose debug data matches |contextGroupId| will be reported.
    /// Passing 0 will result in reporting all scripts.
    pub unsafe fn get_compiled_scripts(
        ret: *mut VectorV8DebuggerScriptUniquePtrAllocator,
        this: *mut Self,
        context_group_id: i32,
        agent: *mut V8DebuggerAgentImpl,
    ) {
        *ret = VectorV8DebuggerScriptUniquePtrAllocator::new();
        let _result = rt::guard(ret);
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(VectorScriptGlobalAllocator, scripts = VectorScriptGlobalAllocator::new());
        get_loaded_scripts((*this).m_isolate, &raw mut scripts);
        rt::object!(context_scripts = MapI32UnorderedSet::construct());
        get_context_scripts((*this).m_isolate, context_scripts);
        let mut i: usize = 0;
        while i < VectorScriptGlobalAllocator::size(&raw const scripts) {
            'next: {
                let script = PersistentBase::<Script>::get(
                    VectorScriptGlobalAllocator::index(&raw mut scripts, i) as *const PersistentBase<Script>,
                    (*this).m_isolate,
                );
                if !Script::was_compiled(Local::<Script>::arrow(&raw const script)) {
                    break 'next;
                }
                let mut context_id: i32 = 0;
                if !Script::is_embedded(Local::<Script>::arrow(&raw const script)) {
                    let script_id = Script::id(Local::<Script>::arrow(&raw const script));
                    let mut begin = MapI32UnorderedSet::begin(context_scripts);
                    let end = MapI32UnorderedSet::end(context_scripts);
                    'outer: while ne::<i32, UnorderedSetI32EqualTo, TreeNodeI32UnorderedSet>(begin, end) {
                        'next2: {
                            let parts = __map_iterator::<TreeIteratorI32UnorderedSet>::deref(&raw const begin)
                                as *const pair<i32, UnorderedSetI32EqualTo>;
                            let candidate_context_id = &raw const (*parts).first;
                            let script_ids = &raw const (*parts).second;
                            if V8InspectorImpl::context_group_id_i32((*this).m_inspector, *candidate_context_id)
                                != context_group_id
                            {
                                break 'next2;
                            }
                            rt::scoped!(
                                shared_ptr<InspectedContext>,
                                context = V8InspectorImpl::get_context((*this).m_inspector, *candidate_context_id)
                            );
                            if !context.to_bool() || InspectedContext::context(context.arrow()).base.base.is_empty() {
                                break 'next2;
                            }
                            if ne_hash_const_iterator::<i32, i32>(
                                UnorderedSetI32EqualTo::find_const(script_ids, &raw const script_id),
                                UnorderedSetI32EqualTo::end_const(script_ids),
                            ) {
                                context_id = *candidate_context_id;
                                break 'outer;
                            }
                        }
                        __map_iterator::<TreeIteratorI32UnorderedSet>::inc(&raw mut begin);
                    }
                    if context_id == 0 {
                        break 'next;
                    }
                }
                VectorV8DebuggerScriptUniquePtrAllocator::push_back_move(
                    ret,
                    &mut rt::scoped(make_unique_v8_debugger_script(
                        (*this).m_isolate,
                        script,
                        false,
                        context_id,
                        agent,
                        V8InspectorImpl::client((*this).m_inspector),
                    ))
                    .0,
                );
            }
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn set_breakpoints_active(this: *mut Self, active: bool) {
        if !Self::enabled(this) {
            unreachable!();
        }
        (*this).m_breakpoints_active_count =
            (*this).m_breakpoints_active_count.wrapping_add(if active { 1 } else { -1 });
        set_break_points_active((*this).m_isolate, (*this).m_breakpoints_active_count != 0);
    }

    pub unsafe fn remove_breakpoint(this: *mut Self, id: i32) { remove_breakpoint((*this).m_isolate, id); }

    pub unsafe fn get_pause_on_exceptions_state(this: *mut Self) -> ExceptionBreakState {
        (*this).m_pause_on_exceptions_state
    }

    pub unsafe fn set_pause_on_exceptions_state(this: *mut Self, pause_on_exceptions_state: ExceptionBreakState) {
        if (*this).m_pause_on_exceptions_state == pause_on_exceptions_state {
            return;
        }
        change_break_on_exception((*this).m_isolate, pause_on_exceptions_state);
        (*this).m_pause_on_exceptions_state = pause_on_exceptions_state;
    }

    pub unsafe fn set_pause_on_next_call(this: *mut Self, pause: bool, target_context_group_id: i32) {
        if Self::is_paused(this) {
            return;
        }
        if !pause
            && (*this).m_target_context_group_id != 0
            && (*this).m_target_context_group_id != target_context_group_id
        {
            return;
        }
        if pause {
            let did_have_break = Self::has_scheduled_break_on_next_function_call(this);
            (*this).m_pause_on_next_call_requested = true;
            if !did_have_break {
                (*this).m_target_context_group_id = target_context_group_id;
                set_break_on_next_function_call((*this).m_isolate);
            }
        } else {
            (*this).m_pause_on_next_call_requested = false;
            if !Self::has_scheduled_break_on_next_function_call(this) {
                clear_break_on_next_function_call((*this).m_isolate);
            }
        }
    }

    pub unsafe fn can_break_program(this: *mut Self) -> bool { can_break_program((*this).m_isolate) }

    pub unsafe fn is_in_instrumentation_pause(this: *const Self) -> bool { (*this).m_instrumentation_pause }

    pub unsafe fn break_program(this: *mut Self, target_context_group_id: i32) {
        // Don't allow nested breaks.
        if Self::is_paused(this) {
            return;
        }
        (*this).m_target_context_group_id = target_context_group_id;
        break_right_now((*this).m_isolate, <EnumSet<BreakReason>>::new());
    }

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

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Isolate, *mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: *mut rt::c_void) {
        break_right_now(isolate, EnumSet::<BreakReason, i32> { bits: 128, _of: std::marker::PhantomData });
    }
}

impl V8Debugger {
    pub unsafe fn request_pause_after_instrumentation(this: *mut Self) {
        (*this).m_requested_pause_after_instrumentation = true;
    }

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuitMessageLoopIfAgentsFinishedInstrumentationClosure {
    pub all_agents_finished_instrumentation: *mut bool,
}

impl QuitMessageLoopIfAgentsFinishedInstrumentationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !V8DebuggerAgentImpl::instrumentation_finished(V8InspectorSessionImpl::debugger_agent(session)) {
            *(*this).all_agents_finished_instrumentation = false;
        }
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for QuitMessageLoopIfAgentsFinishedInstrumentationClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        QuitMessageLoopIfAgentsFinishedInstrumentationClosure::call(this, session)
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
                    let context: Local<Context> = ((**(object as *const *const V8InspectorClientVtable))
                        .ensure_default_context_in_group)(
                        object, target_context_group_id
                    );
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

    pub unsafe fn break_program_on_assert(this: *mut Self, target_context_group_id: i32) {
        if !Self::enabled(this) {
            return;
        }
        if matches!((*this).m_pause_on_exceptions_state, ExceptionBreakState::NoBreakOnException) {
            return;
        }
        if Isolate::is_execution_terminating((*this).m_isolate) {
            return;
        }
        // Don't allow nested breaks.
        if Self::is_paused(this) {
            return;
        }
        if !Self::can_break_program(this) {
            return;
        }
        (*this).m_target_context_group_id = target_context_group_id;
        break_right_now((*this).m_isolate, EnumSet::<BreakReason, i32> { bits: 16, _of: std::marker::PhantomData });
    }

    pub unsafe fn step_into_statement(this: *mut Self, target_context_group_id: i32, break_on_async_call: bool) {
        (*this).m_target_context_group_id = target_context_group_id;
        (*this).m_pause_on_async_call = break_on_async_call;
        prepare_step((*this).m_isolate, StepAction::StepInto, false);
        Self::continue_program(this, target_context_group_id, false);
    }

    pub unsafe fn step_over_statement(this: *mut Self, target_context_group_id: i32, enter_functions: bool) {
        (*this).m_target_context_group_id = target_context_group_id;
        prepare_step((*this).m_isolate, StepAction::StepOver, enter_functions);
        Self::continue_program(this, target_context_group_id, false);
    }

    pub unsafe fn step_out_of_function(this: *mut Self, target_context_group_id: i32) {
        (*this).m_target_context_group_id = target_context_group_id;
        prepare_step((*this).m_isolate, StepAction::StepOut, false);
        Self::continue_program(this, target_context_group_id, false);
    }

    pub unsafe fn terminate_execution(
        this: *mut Self,
        context: Local<Context>,
        mut callback: UniquePtrTerminateExecutionCallback,
    ) {
        let _callback = rt::guard(&raw mut callback);
        if !(*this).m_terminate_execution_reported {
            if callback.to_bool() {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, DispatchResponse);
                    let object = callback.arrow();
                    TerminateExecutionCallbackImpl::send_failure(object as *mut TerminateExecutionCallbackImpl, {
                        DispatchResponse::server_error(t_2.p(), {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"There is current termination request in progress".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    });
                }
            }
            return;
        }
        UniquePtrTerminateExecutionCallback::assign_move::<(), ()>(
            &raw mut (*this).m_terminate_execution_callback,
            &raw mut callback,
        );
        Self::install_terminate_execution_callbacks(this, context);
        Isolate::terminate_execution((*this).m_isolate);
    }

    pub unsafe fn install_terminate_execution_callbacks(this: *mut Self, context: Local<Context>) {
        Isolate::add_call_completed_callback((*this).m_isolate, Some(Self::terminate_execution_completed_callback));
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
                microtask_queue::MicrotaskQueue::add_microtasks_completed_callback(
                    microtask_queue as *mut microtask_queue::MicrotaskQueue,
                    Some(Self::terminate_execution_completed_callback_ignoring_data),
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
        Isolate::remove_call_completed_callback((*this).m_isolate, Some(Self::terminate_execution_completed_callback));
        let microtask_queue = BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::get(
            &raw const (*this).m_terminate_execution_callback_microtask_queue,
        );
        if !microtask_queue.is_null() {
            microtask_queue::MicrotaskQueue::remove_microtasks_completed_callback(
                microtask_queue as *mut microtask_queue::MicrotaskQueue,
                Some(Self::terminate_execution_completed_callback_ignoring_data),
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
            rt::scoped!(
                UniquePtrTerminateExecutionCallback,
                callback =
                    UniquePtrTerminateExecutionCallback::new_move(&raw mut (*this).m_terminate_execution_callback)
            );
            if callback.to_bool() {
                let object = callback.arrow();
                TerminateExecutionCallbackImpl::send_success(object as *mut TerminateExecutionCallbackImpl);
            }
        }
    }

    pub unsafe fn terminate_execution_completed_callback(isolate: *mut Isolate) {
        let inspector = get_inspector(isolate) as *mut V8InspectorImpl;
        if inspector.is_null() {
            return;
        }
        let debugger = V8InspectorImpl::debugger(inspector);
        Self::report_termination(debugger);
    }

    pub unsafe fn terminate_execution_completed_callback_ignoring_data(isolate: *mut Isolate, data: *mut rt::c_void) {
        // Ensure that after every microtask completed callback we remove the
        // callback regardless of how `terminateExecutionCompletedCallback` behaves.
        microtask_queue::MicrotaskQueue::remove_microtasks_completed_callback(
            data as *mut microtask_queue::MicrotaskQueue,
            Some(Self::terminate_execution_completed_callback_ignoring_data),
            data,
        );
        Self::terminate_execution_completed_callback(isolate);
    }

    pub unsafe fn continue_to_location(
        ret: *mut DispatchResponse,
        this: *mut Self,
        target_context_group_id: i32,
        script: *mut V8DebuggerScript,
        mut location: UniquePtrLocation,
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
        if {
            rt::temp!(t, String16);
            String16::construct(t.p());
            V8DebuggerScript::set_breakpoint(
                script,
                t.live(),
                v8_location,
                &raw mut (*this).m_continue_to_location_breakpoint_id,
            )
        } {
            String16::assign(&raw mut (*this).m_continue_to_location_target_call_frames, target_call_frames);
            if {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), *ANY.p());
                String16::ne(&raw const (*this).m_continue_to_location_target_call_frames, t.live())
            } {
                UniquePtrV8StackTraceImpl::assign_move::<(), ()>(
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
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Cannot continue to specified location".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
        }
    }

    pub unsafe fn restart_frame(this: *mut Self, target_context_group_id: i32, call_frame_ordinal: i32) -> bool {
        (*this).m_target_context_group_id = target_context_group_id;
        prepare_restart_frame((*this).m_isolate, call_frame_ordinal)
    }

    pub unsafe fn should_continue_to_current_location(this: *mut Self) -> bool {
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), *ANY.p());
            String16::eq(&raw const (*this).m_continue_to_location_target_call_frames, t.live())
        } {
            return true;
        }
        rt::scoped!(
            UniquePtrV8StackTraceImpl,
            current_stack = V8StackTraceImpl::capture(this, V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE)
        );
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), *CURRENT.p());
            String16::eq(&raw const (*this).m_continue_to_location_target_call_frames, t.live())
        } {
            return V8StackTraceImpl::is_equal_ignoring_top_frame(
                (*this).m_continue_to_location_stack.arrow(),
                current_stack.get(),
            );
        }
        true
    }

    pub unsafe fn clear_continue_to_location(this: *mut Self) {
        if (*this).m_continue_to_location_breakpoint_id == NO_BREAKPOINT_ID {
            return;
        }
        remove_breakpoint((*this).m_isolate, (*this).m_continue_to_location_breakpoint_id);
        (*this).m_continue_to_location_breakpoint_id = NO_BREAKPOINT_ID;
        {
            rt::temp!(t, String16);
            String16::construct(t.p());
            String16::assign_move(&raw mut (*this).m_continue_to_location_target_call_frames, t.live());
        }
        UniquePtrV8StackTraceImpl::reset_v8_stack_trace_impl(
            &raw mut (*this).m_continue_to_location_stack,
            std::ptr::null_mut::<V8StackTraceImpl>(),
        );
    }

    pub unsafe fn handle_program_break(
        this: *mut Self,
        mut paused_context: Local<Context>,
        mut exception: Local<Value>,
        breakpoint_ids: *const VectorI32Allocator,
        mut break_reasons: EnumSet<BreakReason>,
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
            <EnumSet<BreakReason>>::add(&raw mut break_reasons, BreakReason::AsyncStep);
        }
        if (*this).m_pause_on_next_call_requested {
            <EnumSet<BreakReason>>::add(&raw mut break_reasons, BreakReason::Agent);
        }
        (*this).m_target_context_group_id = 0;
        (*this).m_pause_on_next_call_requested = false;
        (*this).m_pause_on_async_call = false;
        (*this).m_task_with_scheduled_break = std::ptr::null_mut::<rt::c_void>();
        (*this).m_external_async_task_pause_requested = false;
        (*this).m_task_with_scheduled_break_pause_requested = false;
        let is_oom_break = break_reasons.contains_2(BreakReason::OOM);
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
        if VectorI32Allocator::size(breakpoint_ids) == 1
            && *VectorI32Allocator::index_const(breakpoint_ids, 0) == (*this).m_continue_to_location_breakpoint_id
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerHandleProgramBreakClosure_2 {
    pub is_oom_break: bool,
    pub has_agents: *mut bool,
}

impl V8DebuggerHandleProgramBreakClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::accepts_pause(V8InspectorSessionImpl::debugger_agent(session), (*this).is_oom_break) {
            *(*this).has_agents = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerHandleProgramBreakClosure {
    pub paused_context: *mut Local<Context>,
    pub exception: *mut Local<Value>,
    pub breakpoint_ids: *const VectorI32Allocator,
    pub exception_type: *mut ExceptionType,
    pub is_uncaught: *mut bool,
    pub is_oom_break: bool,
    pub break_reasons: *mut EnumSet<BreakReason>,
}

impl V8DebuggerHandleProgramBreakClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::accepts_pause(V8InspectorSessionImpl::debugger_agent(session), (*this).is_oom_break) {
            V8DebuggerAgentImpl::did_pause(
                V8InspectorSessionImpl::debugger_agent(session),
                InspectedContext::context_id_with_context(*(*this).paused_context),
                *(*this).exception,
                (*this).breakpoint_ids,
                *(*this).exception_type,
                *(*this).is_uncaught,
                *(*this).break_reasons,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerHandleProgramBreakClosure_3 {
    pub _empty: u8,
}

impl V8DebuggerHandleProgramBreakClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !V8InspectorSessionImpl::heap_profiler_agent(session).is_null() {
            V8HeapProfilerAgentImpl::take_pending_heap_snapshots(V8InspectorSessionImpl::heap_profiler_agent(session));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerHandleProgramBreakClosure_4 {
    pub _empty: u8,
}

impl V8DebuggerHandleProgramBreakClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::enabled(V8InspectorSessionImpl::debugger_agent(session)) {
            V8DebuggerAgentImpl::clear_break_details(V8InspectorSessionImpl::debugger_agent(session));
            V8DebuggerAgentImpl::did_continue(V8InspectorSessionImpl::debugger_agent(session));
        }
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for V8DebuggerHandleProgramBreakClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8DebuggerHandleProgramBreakClosure_2::call(this, session)
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for V8DebuggerHandleProgramBreakClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8DebuggerHandleProgramBreakClosure::call(this, session)
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for V8DebuggerHandleProgramBreakClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8DebuggerHandleProgramBreakClosure_3::call(this, session)
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for V8DebuggerHandleProgramBreakClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8DebuggerHandleProgramBreakClosure_4::call(this, session)
    }
}

pub unsafe fn heap_limit_for_debugging(initial_heap_limit: usize) -> usize {
    let debug_heap_size_factor: usize = 4;
    let max_limit: usize = usize::MAX / 4;
    max_limit.min(initial_heap_limit.wrapping_mul(debug_heap_size_factor))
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

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Isolate, *mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: *mut rt::c_void) {
        // There's a redundancy between setting `m_scheduledOOMBreak` and
        // passing the reason along in `break_right_now`. The
        // `m_scheduledOOMBreak` is used elsewhere, so we cannot remove it. And
        // for being explicit, we still pass the break reason along.
        let delivered =
            break_right_now(isolate, EnumSet::<BreakReason, i32> { bits: 64, _of: std::marker::PhantomData });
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
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session(
                (*this).m_inspector,
                V8InspectorImpl::context_group_id_i32((*this).m_inspector, context_id),
                {
                    function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<ScriptCompiledClosure>(
                        t.p(),
                        ScriptCompiledClosure {
                            isolate,
                            script: &raw mut script,
                            has_compile_error,
                            context_id,
                            client,
                        },
                    );
                    t.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCompiledClosure {
    pub isolate: *mut Isolate,
    pub script: *mut Local<Script>,
    pub has_compile_error: bool,
    pub context_id: i32,
    pub client: *mut V8InspectorClient,
}

impl ScriptCompiledClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        let agent = V8InspectorSessionImpl::debugger_agent(session);
        if !V8DebuggerAgentImpl::enabled(agent) {
            return;
        }
        V8DebuggerAgentImpl::did_parse_source(
            agent,
            make_unique_v8_debugger_script(
                (*this).isolate,
                *(*this).script,
                (*this).has_compile_error,
                (*this).context_id,
                agent,
                (*this).client,
            ),
        );
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for ScriptCompiledClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        ScriptCompiledClosure::call(this, session)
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerBreakOnInstrumentationClosure {
    pub has_agents: *mut bool,
}

impl V8DebuggerBreakOnInstrumentationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        // isOOMBreak
        if V8DebuggerAgentImpl::accepts_pause(V8InspectorSessionImpl::debugger_agent(session), false) {
            *(*this).has_agents = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerBreakOnInstrumentationClosure_2 {
    pub instrumentation_id: i32,
}

impl V8DebuggerBreakOnInstrumentationClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        // isOOMBreak
        if V8DebuggerAgentImpl::accepts_pause(V8InspectorSessionImpl::debugger_agent(session), false) {
            V8DebuggerAgentImpl::did_pause_on_instrumentation(
                V8InspectorSessionImpl::debugger_agent(session),
                (*this).instrumentation_id,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerBreakOnInstrumentationClosure_3 {
    pub has_agents: *mut bool,
}

impl V8DebuggerBreakOnInstrumentationClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::enabled(V8InspectorSessionImpl::debugger_agent(session)) {
            V8DebuggerAgentImpl::did_continue(V8InspectorSessionImpl::debugger_agent(session));
        }
        // isOOMBreak
        if V8DebuggerAgentImpl::accepts_pause(V8InspectorSessionImpl::debugger_agent(session), false) {
            *(*this).has_agents = true;
        }
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for V8DebuggerBreakOnInstrumentationClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8DebuggerBreakOnInstrumentationClosure::call(this, session)
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for V8DebuggerBreakOnInstrumentationClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8DebuggerBreakOnInstrumentationClosure_2::call(this, session)
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for V8DebuggerBreakOnInstrumentationClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8DebuggerBreakOnInstrumentationClosure_3::call(this, session)
    }
}

impl V8Debugger {
    pub unsafe fn break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        break_points_hit: *const VectorI32Allocator,
        reasons: EnumSet<BreakReason>,
    ) {
        Self::handle_program_break(
            this,
            paused_context,
            Local::<Value>::new(),
            break_points_hit,
            reasons,
            ExceptionType::Exception,
            false,
        );
    }

    pub unsafe fn exception_thrown(
        this: *mut Self,
        paused_context: Local<Context>,
        exception: Local<Value>,
        promise: Local<Value>,
        is_uncaught: bool,
        exception_type: ExceptionType,
    ) {
        rt::scoped!(VectorI32Allocator, break_points_hit = VectorI32Allocator::new());
        Self::handle_program_break(
            this,
            paused_context,
            exception,
            &raw const break_points_hit,
            EnumSet::<BreakReason, i32> { bits: 8, _of: std::marker::PhantomData },
            exception_type,
            is_uncaught,
        );
    }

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
        rt::object!(script_id = String16::from_integer(Script::id(Local::<Script>::arrow(&raw const script))));
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                    IsFunctionBlackboxedClosure,
                >(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFunctionBlackboxedClosure {
    pub has_agents: *mut bool,
    pub all_blackboxed: *mut bool,
    pub script_id: *mut String16,
    pub start: *const Location,
    pub end: *const Location,
}

impl IsFunctionBlackboxedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        let agent = V8InspectorSessionImpl::debugger_agent(session);
        if !V8DebuggerAgentImpl::enabled(agent) {
            return;
        }
        *(*this).has_agents = true;
        *(*this).all_blackboxed &=
            V8DebuggerAgentImpl::is_function_blackboxed(agent, (*this).script_id, (*this).start, (*this).end);
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for IsFunctionBlackboxedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        IsFunctionBlackboxedClosure::call(this, session)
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
        rt::object!(script_id = String16::from_integer(Script::id(Local::<Script>::arrow(&raw const script))));
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<ShouldBeSkippedClosure>(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShouldBeSkippedClosure {
    pub has_agents: *mut bool,
    pub all_should_be_skipped: *mut bool,
    pub script_id: *mut String16,
    pub line: i32,
    pub column: i32,
}

impl ShouldBeSkippedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        let agent = V8InspectorSessionImpl::debugger_agent(session);
        if !V8DebuggerAgentImpl::enabled(agent) {
            return;
        }
        *(*this).has_agents = true;
        let skip = V8DebuggerAgentImpl::should_be_skipped(agent, (*this).script_id, (*this).line, (*this).column);
        *(*this).all_should_be_skipped &= skip;
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for ShouldBeSkippedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        ShouldBeSkippedClosure::call(this, session)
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
        rt::object!(script_id = String16::from_integer(Script::id(Local::<Script>::arrow(&raw const script))));
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<ShouldEnterFunctionClosure>(
                    t.p(),
                    ShouldEnterFunctionClosure { should_enter: &raw mut should_enter, script_id, start, end },
                );
                t.live()
            });
        }
        should_enter
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShouldEnterFunctionClosure {
    pub should_enter: *mut bool,
    pub script_id: *mut String16,
    pub start: *const Location,
    pub end: *const Location,
}

impl ShouldEnterFunctionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        let agent = V8InspectorSessionImpl::debugger_agent(session);
        if !V8DebuggerAgentImpl::enabled(agent) {
            return;
        }
        *(*this).should_enter |=
            V8DebuggerAgentImpl::should_enter_function(agent, (*this).script_id, (*this).start, (*this).end);
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for ShouldEnterFunctionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        ShouldEnterFunctionClosure::call(this, session)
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
        rt::object!(url = String16::construct());
        if Value::is_string(Local::<Value>::arrow(&ScriptOrigin::resource_name(&raw const origin))) {
            {
                rt::temp!(t, String16);
                to_protocol_string(
                    t.p(),
                    Self::isolate(this),
                    ScriptOrigin::resource_name(&raw const origin).as_string(),
                );
                String16::assign_move(url, t.live());
            }
        }
        // The message text is prepended to the exception text itself so we don't
        // need to get it from the v8::Message.
        let message_text = StringView::new();
        let detailed_message = StringView::new();
        V8InspectorImpl::exception_thrown(
            (*this).m_inspector,
            context,
            message_text,
            exception,
            detailed_message,
            to_string_view(url),
            Message::get_line_number(Local::<Message>::arrow(&raw const message), context).from_maybe(&0) as u32,
            Message::get_start_column(Local::<Message>::arrow(&raw const message)).wrapping_add(1) as u32,
            UniquePtrV8StackTrace::from_unique_ptr::<UniquePtrV8StackTraceImpl, V8StackTraceImpl>(
                &mut rt::scoped(Self::create_stack_trace(
                    this,
                    Message::get_stack_trace(Local::<Message>::arrow(&raw const message)),
                ))
                .0,
            ),
            ScriptOrigin::script_id(&raw const origin),
        );
    }

    /// v8::debug::DebugEventListener implementation.
    pub unsafe fn async_event_occurred(
        this: *mut Self,
        type_: DebugAsyncActionType,
        id: i32,
        is_blackboxed: bool,
        skip_frame_count: i32,
    ) {
        let dont_skip_frames: i32 = 0;
        // Async task events from Promises are given misaligned pointers to prevent
        // from overlapping with other Blink task identifiers.
        let task = id.wrapping_mul(2).wrapping_add(1) as usize as *mut rt::c_void;
        match type_ {
            DebugAsyncActionType::DebugPromiseThen => {
                {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"Promise.then".as_ptr());
                    Self::async_task_scheduled_for_stack(
                        this,
                        &to_string_view(t.live()),
                        task,
                        false,
                        dont_skip_frames,
                    );
                }
                if !is_blackboxed {
                    Self::async_task_candidate_for_stepping(this, task);
                }
            }
            DebugAsyncActionType::DebugPromiseCatch => {
                {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"Promise.catch".as_ptr());
                    Self::async_task_scheduled_for_stack(
                        this,
                        &to_string_view(t.live()),
                        task,
                        false,
                        dont_skip_frames,
                    );
                }
                if !is_blackboxed {
                    Self::async_task_candidate_for_stepping(this, task);
                }
            }
            DebugAsyncActionType::DebugPromiseFinally => {
                {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"Promise.finally".as_ptr());
                    Self::async_task_scheduled_for_stack(
                        this,
                        &to_string_view(t.live()),
                        task,
                        false,
                        dont_skip_frames,
                    );
                }
                if !is_blackboxed {
                    Self::async_task_candidate_for_stepping(this, task);
                }
            }
            DebugAsyncActionType::DebugWillHandle => {
                Self::async_task_started_for_stack(this, task);
                Self::async_task_started_for_stepping(this, task);
            }
            DebugAsyncActionType::DebugDidHandle => {
                Self::async_task_finished_for_stack(this, task);
                Self::async_task_finished_for_stepping(this, task);
            }
            DebugAsyncActionType::DebugAwait => {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"await".as_ptr());
                Self::async_task_scheduled_for_stack(this, &to_string_view(t.live()), task, false, skip_frame_count);
            }
            DebugAsyncActionType::DebugStackTraceCaptured => {
                Self::async_stack_trace_captured(this, id);
            }
        }
    }

    pub unsafe fn current_async_parent(this: *mut Self) -> shared_ptr<AsyncStackTrace> {
        if VectorAsyncStackTrace::empty(&raw const (*this).m_current_async_parent) {
            <shared_ptr<AsyncStackTrace>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        } else {
            <shared_ptr<AsyncStackTrace>>::new_copy(*VectorAsyncStackTrace::back(
                &raw mut (*this).m_current_async_parent,
            ))
        }
    }

    pub unsafe fn current_external_parent(this: *mut Self) -> V8StackTraceId {
        if VectorV8StackTraceId::empty(&raw const (*this).m_current_external_parent) {
            rt::local!(v = V8StackTraceId::construct());
            *v
        } else {
            *VectorV8StackTraceId::back(&raw mut (*this).m_current_external_parent)
        }
    }

    pub unsafe fn get_target_scopes(
        this: *mut Self,
        context: Local<Context>,
        value: Local<Value>,
        kind: ScopeTargetKind,
    ) -> MaybeLocal<Value> {
        rt::scoped!(UniquePtrScopeIterator, iterator = UniquePtrScopeIterator::new());
        let mut generator_function = Local::<Function>::new();
        match kind {
            ScopeTargetKind::FUNCTION => {
                UniquePtrScopeIterator::assign_move::<(), ()>(
                    &raw mut iterator,
                    &mut rt::scoped(ScopeIterator::create_for_function((*this).m_isolate, value.as_function())).0,
                );
            }
            ScopeTargetKind::GENERATOR => {
                let generator_object = GeneratorObject::cast(value);
                if !GeneratorObject::is_suspended(Local::<GeneratorObject>::arrow(&raw const generator_object)) {
                    return MaybeLocal::new();
                }
                generator_function =
                    GeneratorObject::function(Local::<GeneratorObject>::arrow(&raw const generator_object));
                UniquePtrScopeIterator::assign_move::<(), ()>(
                    &raw mut iterator,
                    &mut rt::scoped(ScopeIterator::create_for_generator_object((*this).m_isolate, value.as_())).0,
                );
            }
        }
        if !iterator.to_bool() {
            return MaybeLocal::new();
        }
        let result = Array::make((*this).m_isolate, 0);
        if !Object::set_prototype(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_primitive(null((*this).m_isolate)),
        )
        .from_maybe(&false)
        {
            return MaybeLocal::new();
        }
        // [[Scopes]] reflects the runtime context chain: For generators, list the
        // generator's own scopes up to its function scope, then continue with the
        // closure's context chain like for functions (instead of the lexical outer
        // scopes). Empty scopes are omitted, except for a generator's own scope.
        let advance = GetTargetScopesClosure {
            generator_function: &raw mut generator_function,
            iterator: &raw mut iterator,
            this_: this,
        };
        while iterator.to_bool()
            && !{
                let object = iterator.arrow();
                ((**(object as *const *const ScopeIteratorVtable)).done)(object)
            }
        {
            'next: {
                let object_2 = iterator.arrow();
                if !matches!(
                    ScopeIteratorScopeType::scope_type(((**(object_2 as *const *const ScopeIteratorVtable)).get_type)(
                        object_2
                    )),
                    ScopeIteratorScopeType::ScopeTypeLocal
                ) && matches!(
                    {
                        let object = iterator.arrow();
                        ScopeIteratorVariableInfo::variable_info(
                            ((**(object as *const *const ScopeIteratorVtable)).get_variable_info)(object)
                        )
                    },
                    ScopeIteratorVariableInfo::Empty
                ) {
                    break 'next;
                }
                let scope = Object::make((*this).m_isolate);
                if !Self::add_internal_object(this, context, scope, V8InternalValueType::Scope) {
                    return MaybeLocal::new();
                }
                rt::object!(
                    String16,
                    name_suffix = to_protocol_string_with_type_check((*this).m_isolate, {
                        let object = iterator.arrow();
                        ((**(object as *const *const ScopeIteratorVtable)).get_function_debug_name)(object)
                    })
                );
                rt::object!(description = String16::construct());
                if String16::length(name_suffix) != 0 {
                    {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, String16);
                        rt::temp!(t_3, String16);
                        String16::add(
                            t_3.p(),
                            {
                                add(t.p(), c" (".as_ptr(), name_suffix);
                                t.live()
                            },
                            {
                                String16::construct_from_str(t_2.p(), c")".as_ptr());
                                t_2.live()
                            },
                        );
                        String16::assign_move(name_suffix, t_3.live());
                    }
                }
                let object_3 = iterator.arrow();
                match ScopeIteratorScopeType::scope_type(
                    ((**(object_3 as *const *const ScopeIteratorVtable)).get_type)(object_3),
                ) {
                    ScopeIteratorScopeType::ScopeTypeGlobal => {
                        rt::temp!(t, String16);
                        add(t.p(), c"Global".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                    ScopeIteratorScopeType::ScopeTypeLocal => {
                        rt::temp!(t, String16);
                        add(t.p(), c"Local".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                    ScopeIteratorScopeType::ScopeTypeWith => {
                        rt::temp!(t, String16);
                        add(t.p(), c"With Block".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                    ScopeIteratorScopeType::ScopeTypeClosure => {
                        rt::temp!(t, String16);
                        add(t.p(), c"Closure".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                    ScopeIteratorScopeType::ScopeTypeCatch => {
                        rt::temp!(t, String16);
                        add(t.p(), c"Catch".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                    ScopeIteratorScopeType::ScopeTypeBlock => {
                        rt::temp!(t, String16);
                        add(t.p(), c"Block".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                    ScopeIteratorScopeType::ScopeTypeScript => {
                        rt::temp!(t, String16);
                        add(t.p(), c"Script".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                    ScopeIteratorScopeType::ScopeTypeEval => {
                        rt::temp!(t, String16);
                        add(t.p(), c"Eval".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                    ScopeIteratorScopeType::ScopeTypeModule => {
                        rt::temp!(t, String16);
                        add(t.p(), c"Module".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                    ScopeIteratorScopeType::ScopeTypeWasmExpressionStack => {
                        rt::temp!(t, String16);
                        add(t.p(), c"Wasm Expression Stack".as_ptr(), name_suffix);
                        String16::assign_move(description, t.live());
                    }
                }
                let object_4 = iterator.arrow();
                let object: Local<Object> = ((**(object_4 as *const *const ScopeIteratorVtable)).get_object)(object_4);
                create_data_property(
                    context,
                    scope,
                    Local::<Name>::from_local(to_v8_string_internalized_str(
                        (*this).m_isolate,
                        c"description".as_ptr(),
                    )),
                    Local::<Value>::from_local(to_v8_string((*this).m_isolate, description)),
                );
                create_data_property(
                    context,
                    scope,
                    Local::<Name>::from_local(to_v8_string_internalized_str((*this).m_isolate, c"object".as_ptr())),
                    Local::<Value>::from_local_object(object),
                );
                create_data_property_array(
                    context,
                    result,
                    Array::length(Local::<Array>::arrow(&raw const result)) as i32,
                    Local::<Value>::from_local_object(scope),
                );
            }
            GetTargetScopesClosure::call(&raw const advance);
        }
        if !Self::add_internal_object(
            this,
            context,
            Local::<Object>::from_local_array(result),
            V8InternalValueType::ScopeList,
        ) {
            return MaybeLocal::new();
        }
        MaybeLocal::<Value>::from_local_2::<Array>(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTargetScopesClosure {
    pub generator_function: *mut Local<Function>,
    pub iterator: *mut UniquePtrScopeIterator,
    pub this_: *mut V8Debugger,
}

impl GetTargetScopesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !(*(*this).generator_function).base.base.is_empty()
            && matches!(
                {
                    let object = (*(*this).iterator).arrow();
                    ScopeIteratorScopeType::scope_type(((**(object as *const *const ScopeIteratorVtable)).get_type)(
                        object,
                    ))
                },
                ScopeIteratorScopeType::ScopeTypeLocal
            )
        {
            UniquePtrScopeIterator::assign_move::<(), ()>(
                (*this).iterator,
                &mut rt::scoped(ScopeIterator::create_for_function(
                    (*(*this).this_).m_isolate,
                    *(*this).generator_function,
                ))
                .0,
            );
            IndirectHandleBase::clear(&raw mut (*(*this).generator_function).base.base);
        } else {
            let object = (*(*this).iterator).arrow();
            ((**(object as *const *const ScopeIteratorVtable)).advance)(object);
        }
    }
}

impl V8Debugger {
    pub unsafe fn function_scopes(
        this: *mut Self,
        context: Local<Context>,
        function: Local<Function>,
    ) -> MaybeLocal<Value> {
        Self::get_target_scopes(this, context, Local::<Value>::from_local_function(function), ScopeTargetKind::FUNCTION)
    }

    pub unsafe fn generator_scopes(
        this: *mut Self,
        context: Local<Context>,
        generator: Local<Value>,
    ) -> MaybeLocal<Value> {
        Self::get_target_scopes(this, context, generator, ScopeTargetKind::GENERATOR)
    }

    pub unsafe fn collections_entries(
        this: *mut Self,
        context: Local<Context>,
        collection: Local<Value>,
    ) -> MaybeLocal<Array> {
        let isolate = Isolate::get_current();
        let mut entries = Local::<Array>::new();
        let mut is_key_value = false;
        if !Value::is_object(Local::<Value>::arrow(&raw const collection))
            || !MaybeLocal::<Array>::to_local(
                &Object::preview_entries(Local::<Object>::arrow(&collection.as_()), &raw mut is_key_value),
                &raw mut entries,
            )
        {
            return MaybeLocal::new();
        }
        let wrapped_entries = Array::make(isolate, 0);
        check!(
            !is_key_value || Array::length(Local::<Array>::arrow(&raw const wrapped_entries)) % 2 == 0,
            c"!isKeyValue || wrappedEntries->Length() % 2 == 0"
        );
        if !Object::set_prototype(
            Local::<Array>::arrow(&raw const wrapped_entries) as *mut Object,
            context,
            Local::<Value>::from_local_primitive(null(isolate)),
        )
        .from_maybe(&false)
        {
            return MaybeLocal::new();
        }
        let mut i: u32 = 0;
        while i < Array::length(Local::<Array>::arrow(&raw const entries)) {
            'next: {
                let mut item = Local::<Value>::new();
                if !MaybeLocal::<Value>::to_local(
                    &Object::get_u32(Local::<Array>::arrow(&raw const entries) as *mut Object, context, i),
                    &raw mut item,
                ) {
                    break 'next;
                }
                let mut value = Local::<Value>::new();
                if is_key_value
                    && !MaybeLocal::<Value>::to_local(
                        &Object::get_u32(Local::<Array>::arrow(&raw const entries) as *mut Object, context, i + 1),
                        &raw mut value,
                    )
                {
                    break 'next;
                }
                let wrapper = Object::make(isolate);
                if !Object::set_prototype(
                    Local::<Object>::arrow(&raw const wrapper),
                    context,
                    Local::<Value>::from_local_primitive(null(isolate)),
                )
                .from_maybe(&false)
                {
                    break 'next;
                }
                create_data_property(
                    context,
                    wrapper,
                    Local::<Name>::from_local(to_v8_string_internalized_str(
                        isolate,
                        if is_key_value { c"key".as_ptr() } else { c"value".as_ptr() },
                    )),
                    item,
                );
                if is_key_value {
                    create_data_property(
                        context,
                        wrapper,
                        Local::<Name>::from_local(to_v8_string_internalized_str(isolate, c"value".as_ptr())),
                        value,
                    );
                }
                if !Self::add_internal_object(this, context, wrapper, V8InternalValueType::Entry) {
                    break 'next;
                }
                create_data_property_array(
                    context,
                    wrapped_entries,
                    Array::length(Local::<Array>::arrow(&raw const wrapped_entries)) as i32,
                    Local::<Value>::from_local_object(wrapper),
                );
            }
            i = i.wrapping_add(if is_key_value { 2i32 } else { 1i32 } as u32);
        }
        MaybeLocal::from_local(wrapped_entries)
    }

    pub unsafe fn private_methods(
        this: *mut Self,
        context: Local<Context>,
        receiver: Local<Value>,
    ) -> MaybeLocal<Array> {
        if !Value::is_object(Local::<Value>::arrow(&raw const receiver)) {
            return MaybeLocal::new();
        }
        let isolate = Isolate::get_current();
        rt::scoped!(LocalVector<Value>, names = LocalVector::<Value>::new(isolate));
        rt::scoped!(LocalVector<Value>, values = LocalVector::<Value>::new(isolate));
        let filter = private_member_filter::PRIVATE_METHODS;
        if !get_private_members(context, receiver.as_(), filter, &raw mut names, &raw mut values)
            || LocalVector::<Value>::empty(&raw const names)
        {
            return MaybeLocal::new();
        }
        let result = Array::make(isolate, 0);
        if !Object::set_prototype(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_primitive(null(isolate)),
        )
        .from_maybe(&false)
        {
            return MaybeLocal::new();
        }
        let mut i: u32 = 0;
        while (i as usize) < LocalVector::<Value>::size(&raw const names) {
            'next: {
                let name = *LocalVector::<Value>::index(&raw mut names, i as usize);
                let value = *LocalVector::<Value>::index(&raw mut values, i as usize);
                let wrapper = Object::make(isolate);
                if !Object::set_prototype(
                    Local::<Object>::arrow(&raw const wrapper),
                    context,
                    Local::<Value>::from_local_primitive(null(isolate)),
                )
                .from_maybe(&false)
                {
                    break 'next;
                }
                create_data_property(
                    context,
                    wrapper,
                    Local::<Name>::from_local(to_v8_string_internalized_str(isolate, c"name".as_ptr())),
                    name,
                );
                create_data_property(
                    context,
                    wrapper,
                    Local::<Name>::from_local(to_v8_string_internalized_str(isolate, c"value".as_ptr())),
                    value,
                );
                if !Self::add_internal_object(this, context, wrapper, V8InternalValueType::PrivateMethod) {
                    break 'next;
                }
                create_data_property_array(
                    context,
                    result,
                    Array::length(Local::<Array>::arrow(&raw const result)) as i32,
                    Local::<Value>::from_local_object(wrapper),
                );
            }
            i = i.wrapping_add(1);
        }
        if !Self::add_internal_object(
            this,
            context,
            Local::<Object>::from_local_array(result),
            V8InternalValueType::PrivateMethodList,
        ) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(result)
    }

    pub unsafe fn internal_properties(
        this: *mut Self,
        context: Local<Context>,
        value: Local<Value>,
    ) -> MaybeLocal<Array> {
        let mut properties = Local::<Array>::new();
        if !MaybeLocal::<Array>::to_local(&get_internal_properties((*this).m_isolate, value), &raw mut properties) {
            return MaybeLocal::new();
        }
        let mut entries = Local::<Array>::new();
        if MaybeLocal::<Array>::to_local(&Self::collections_entries(this, context, value), &raw mut entries) {
            create_data_property_array(
                context,
                properties,
                Array::length(Local::<Array>::arrow(&raw const properties)) as i32,
                Local::<Value>::from_local(to_v8_string_internalized_str((*this).m_isolate, c"[[Entries]]".as_ptr())),
            );
            create_data_property_array(
                context,
                properties,
                Array::length(Local::<Array>::arrow(&raw const properties)) as i32,
                Local::<Value>::from_local_array(entries),
            );
        }
        if Value::is_generator_object(Local::<Value>::arrow(&raw const value)) {
            let mut scopes = Local::<Value>::new();
            if MaybeLocal::<Value>::to_local(&Self::generator_scopes(this, context, value), &raw mut scopes) {
                create_data_property_array(
                    context,
                    properties,
                    Array::length(Local::<Array>::arrow(&raw const properties)) as i32,
                    Local::<Value>::from_local(to_v8_string_internalized_str(
                        (*this).m_isolate,
                        c"[[Scopes]]".as_ptr(),
                    )),
                );
                create_data_property_array(
                    context,
                    properties,
                    Array::length(Local::<Array>::arrow(&raw const properties)) as i32,
                    scopes,
                );
            }
        }
        if Value::is_function(Local::<Value>::arrow(&raw const value)) {
            let function = value.as_function();
            let mut scopes = Local::<Value>::new();
            if MaybeLocal::<Value>::to_local(&Self::function_scopes(this, context, function), &raw mut scopes) {
                create_data_property_array(
                    context,
                    properties,
                    Array::length(Local::<Array>::arrow(&raw const properties)) as i32,
                    Local::<Value>::from_local(to_v8_string_internalized_str(
                        (*this).m_isolate,
                        c"[[Scopes]]".as_ptr(),
                    )),
                );
                create_data_property_array(
                    context,
                    properties,
                    Array::length(Local::<Array>::arrow(&raw const properties)) as i32,
                    scopes,
                );
            }
        }
        let mut private_methods = Local::<Array>::new();
        if MaybeLocal::<Array>::to_local(&Self::private_methods(this, context, value), &raw mut private_methods) {
            create_data_property_array(
                context,
                properties,
                Array::length(Local::<Array>::arrow(&raw const properties)) as i32,
                Local::<Value>::from_local(to_v8_string_internalized_str(
                    (*this).m_isolate,
                    c"[[PrivateMethods]]".as_ptr(),
                )),
            );
            create_data_property_array(
                context,
                properties,
                Array::length(Local::<Array>::arrow(&raw const properties)) as i32,
                Local::<Value>::from_local_array(private_methods),
            );
        }
        MaybeLocal::from_local(properties)
    }

    pub unsafe fn query_objects(this: *mut Self, context: Local<Context>, prototype: Local<Object>) -> Local<Array> {
        let isolate = Isolate::get_current();
        rt::scoped!(VectorObjectGlobalAllocator, v8_objects = VectorObjectGlobalAllocator::new());
        let mut predicate = MatchPrototypePredicate::new((*this).m_inspector, context, prototype);
        HeapProfiler::query_objects(
            Isolate::get_heap_profiler(isolate),
            context,
            &raw mut predicate as *mut QueryObjectPredicate,
            &raw mut v8_objects,
        );
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let result_array = Array::make(
            V8InspectorImpl::isolate((*this).m_inspector),
            VectorObjectGlobalAllocator::size(&raw const v8_objects) as i32,
        );
        let mut i: usize = 0;
        while i < VectorObjectGlobalAllocator::size(&raw const v8_objects) {
            create_data_property_array(
                context,
                result_array,
                i as i32,
                Local::<Value>::from_local_object(PersistentBase::<Object>::get(
                    VectorObjectGlobalAllocator::index(&raw mut v8_objects, i) as *const PersistentBase<Object>,
                    isolate,
                )),
            );
            i += 1;
        }
        result_array
    }

    pub unsafe fn create_stack_trace(this: *mut Self, v8_stack_trace: Local<StackTrace>) -> UniquePtrV8StackTraceImpl {
        V8StackTraceImpl::create(this, v8_stack_trace, V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE)
    }

    pub unsafe fn set_async_call_stack_depth(this: *mut Self, agent: *mut V8DebuggerAgentImpl, depth: i32) {
        if depth <= 0 {
            UnorderedMapI32V8DebuggerAgentImpl::erase_k(
                &raw mut (*this).m_max_async_call_stack_depth_map,
                &raw const agent,
            );
        } else {
            *UnorderedMapI32V8DebuggerAgentImpl::index_ptr_3(
                &raw mut (*this).m_max_async_call_stack_depth_map,
                &raw const agent,
            ) = depth;
        }
        let mut max_async_call_stack_depth: i32 = 0;
        let mut begin = UnorderedMapI32V8DebuggerAgentImpl::begin(&raw mut (*this).m_max_async_call_stack_depth_map);
        let end = UnorderedMapI32V8DebuggerAgentImpl::end(&raw mut (*this).m_max_async_call_stack_depth_map);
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
                &raw mut (*p_).base_async_event_delegate
            }
        });
    }

    pub unsafe fn set_max_call_stack_size_to_capture(this: *mut Self, agent: *mut V8RuntimeAgentImpl, size: i32) {
        if size < 0 {
            UnorderedMapI32V8RuntimeAgentImpl::erase_k(
                &raw mut (*this).m_max_call_stack_size_to_capture_map,
                &raw const agent,
            );
        } else {
            *UnorderedMapI32V8RuntimeAgentImpl::index_ptr_3(
                &raw mut (*this).m_max_call_stack_size_to_capture_map,
                &raw const agent,
            ) = size;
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
        if UnorderedMapI32V8RuntimeAgentImpl::empty(&raw const (*this).m_max_call_stack_size_to_capture_map) {
            (*this).m_max_call_stack_size_to_capture = V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE;
            Isolate::set_capture_stack_trace_for_uncaught_exceptions(
                (*this).m_isolate,
                false,
                10,
                StackTrace::OVERVIEW,
            );
        } else {
            (*this).m_max_call_stack_size_to_capture = 0;
            let mut begin =
                UnorderedMapI32V8RuntimeAgentImpl::begin(&raw mut (*this).m_max_call_stack_size_to_capture_map);
            let end = UnorderedMapI32V8RuntimeAgentImpl::end(&raw mut (*this).m_max_call_stack_size_to_capture_map);
            while !eq::<*mut V8RuntimeAgentImpl, i32>(begin, end) {
                let pair = begin.deref() as *const pair<*mut V8RuntimeAgentImpl, i32>;
                if (*this).m_max_call_stack_size_to_capture < (*pair).second {
                    (*this).m_max_call_stack_size_to_capture = (*pair).second;
                }
                __hash_map_iterator::<__hash_iterator<*mut HashNodeI32V8RuntimeAgentImpl>>::inc(&raw mut begin);
            }
            Isolate::set_capture_stack_trace_for_uncaught_exceptions(
                (*this).m_isolate,
                (*this).m_max_call_stack_size_to_capture > 0,
                (*this).m_max_call_stack_size_to_capture,
                StackTrace::OVERVIEW,
            );
        }
    }

    pub unsafe fn async_parent_for(
        this: *const Self,
        stack_trace_id: i32,
        async_parent: *mut shared_ptr<AsyncStackTrace>,
        external_parent: *mut V8StackTraceId,
    ) {
        let it =
            UnorderedMapAsyncStackTraceI32::find_const(&raw const (*this).m_async_parents, &raw const stack_trace_id);
        if !eq_hash_const_iterator::<i32, weak_ptr<AsyncStackTrace>>(
            it,
            UnorderedMapAsyncStackTraceI32::end_const(&raw const (*this).m_async_parents),
        ) {
            <shared_ptr<AsyncStackTrace>>::assign_move(
                async_parent,
                &mut rt::scoped(weak_ptr::<AsyncStackTrace>::lock(&raw const (*it.arrow()).second)).0,
            );
            if (*async_parent).to_bool() && AsyncStackTrace::is_empty((*async_parent).arrow()) {
                <shared_ptr<AsyncStackTrace>>::assign_move(
                    async_parent,
                    &mut rt::scoped(weak_ptr::<AsyncStackTrace>::lock(
                        &rt::scoped(AsyncStackTrace::parent((*async_parent).arrow())).0,
                    ))
                    .0,
                );
            }
        } else {
            let external_it = find_if::<DequeIteratorI32Pair, AsyncParentForClosure, 0>(
                DequeI32PairAllocator::begin_const::<12>(&raw const (*this).m_external_parents),
                DequeI32PairAllocator::end_const::<12>(&raw const (*this).m_external_parents),
                AsyncParentForClosure { stack_trace_id },
            );
            if !eq_2::<pair<i32, V8StackTraceId>>(
                external_it,
                DequeI32PairAllocator::end_const::<12>(&raw const (*this).m_external_parents),
            ) {
                V8StackTraceId::assign(external_parent, &raw const (*external_it.arrow()).second);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncParentForClosure {
    pub stack_trace_id: i32,
}

impl AsyncParentForClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const pair<i32, V8StackTraceId>) -> bool {
        (*p).first == (*this).stack_trace_id
    }
}

impl container_utils::Call<*const pair<i32, V8StackTraceId>, bool, pair<i32, V8StackTraceId>, 0, 0, 0>
    for AsyncParentForClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const pair<i32, V8StackTraceId>) -> bool {
        AsyncParentForClosure::call(this, p)
    }
}

impl V8Debugger {
    pub unsafe fn stack_trace_for(
        this: *mut Self,
        context_group_id: i32,
        id: *const V8StackTraceId,
    ) -> shared_ptr<AsyncStackTrace> {
        if !eq_isize_isize(V8DebuggerId::pair(&Self::debugger_id_for(this, context_group_id)), (*id).debugger_id) {
            return <shared_ptr<AsyncStackTrace>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let it =
            UnorderedMapAsyncStackTraceUsize::find_usize(&raw mut (*this).m_stored_stack_traces, &raw const (*id).id);
        if eq::<usize, weak_ptr<AsyncStackTrace>>(
            it,
            UnorderedMapAsyncStackTraceUsize::end(&raw mut (*this).m_stored_stack_traces),
        ) {
            return <shared_ptr<AsyncStackTrace>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        weak_ptr::<AsyncStackTrace>::lock(&raw const (*it.arrow()).second)
    }

    pub unsafe fn store_current_stack_trace(this: *mut Self, description: *const StringView) -> V8StackTraceId {
        if (*this).m_max_async_call_stack_depth == 0 {
            return {
                rt::local!(v = V8StackTraceId::construct());
                *v
            };
        }
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let context_group_id = Self::current_context_group_id(this);
        if context_group_id == 0 {
            return {
                rt::local!(v = V8StackTraceId::construct());
                *v
            };
        }
        let dont_skip_frames: i32 = 0;
        rt::scoped!(
            shared_ptr<AsyncStackTrace>,
            async_stack = {
                rt::temp!(t, String16);
                to_string16(t.p(), description);
                AsyncStackTrace::capture(this, t.live(), dont_skip_frames)
            }
        );
        if !async_stack.to_bool() {
            return {
                rt::local!(v = V8StackTraceId::construct());
                *v
            };
        }
        let id = AsyncStackTrace::store(this, <shared_ptr<AsyncStackTrace>>::new_copy(async_stack));
        ListAsyncStackTrace::push_back_move(&raw mut (*this).m_all_async_stacks, &raw mut async_stack);
        Self::collect_old_async_stacks_if_needed(this);
        let should_pause = (*this).m_pause_on_async_call && context_group_id == (*this).m_target_context_group_id;
        if should_pause {
            (*this).m_pause_on_async_call = false;
            clear_stepping((*this).m_isolate); // Cancel step into.
        }
        {
            let mut t = rt::room!(V8DebuggerId);
            {
                rt::local!(v, V8StackTraceId);
                t = Self::debugger_id_for(this, context_group_id);
                V8StackTraceId::construct_with_id_and_should_pause(
                    v,
                    id,
                    V8DebuggerId::pair(&raw const t),
                    should_pause,
                );
                *v
            }
        }
    }

    pub unsafe fn store_stack_trace(this: *mut Self, mut async_stack: shared_ptr<AsyncStackTrace>) -> usize {
        let _async_stack = rt::guard(&raw mut async_stack);
        (*this).m_last_stack_trace_id = (*this).m_last_stack_trace_id.wrapping_add(1);
        let id = (*this).m_last_stack_trace_id;
        weak_ptr::<AsyncStackTrace>::assign(
            UnorderedMapAsyncStackTraceUsize::index_usize(&raw mut (*this).m_stored_stack_traces, &raw const id),
            async_stack,
        );
        id
    }

    pub unsafe fn external_async_task_started(this: *mut Self, parent: *const V8StackTraceId) {
        if (*this).m_max_async_call_stack_depth == 0 || V8StackTraceId::is_invalid(parent) {
            return;
        }
        VectorV8StackTraceId::push_back_v8_stack_trace_id(&raw mut (*this).m_current_external_parent, parent);
        VectorAsyncStackTrace::emplace_back_3(&raw mut (*this).m_current_async_parent);
        VectorVoidPtrAllocator_2::push_back_move_move(
            &raw mut (*this).m_current_tasks,
            (*parent).id as *mut rt::c_void,
        );
        if !(*parent).should_pause {
            return;
        }
        let did_have_break = Self::has_scheduled_break_on_next_function_call(this);
        (*this).m_external_async_task_pause_requested = true;
        if did_have_break {
            return;
        }
        (*this).m_target_context_group_id = Self::current_context_group_id(this);
        set_break_on_next_function_call((*this).m_isolate);
    }

    pub unsafe fn external_async_task_finished(this: *mut Self, parent: *const V8StackTraceId) {
        if (*this).m_max_async_call_stack_depth == 0
            || VectorV8StackTraceId::empty(&raw const (*this).m_current_external_parent)
        {
            return;
        }
        VectorV8StackTraceId::pop_back(&raw mut (*this).m_current_external_parent);
        VectorAsyncStackTrace::pop_back_2(&raw mut (*this).m_current_async_parent);
        VectorVoidPtrAllocator_2::pop_back(&raw mut (*this).m_current_tasks);
        if !(*parent).should_pause {
            return;
        }
        (*this).m_external_async_task_pause_requested = false;
        if Self::has_scheduled_break_on_next_function_call(this) {
            return;
        }
        clear_break_on_next_function_call((*this).m_isolate);
    }

    pub unsafe fn async_task_scheduled(
        this: *mut Self,
        task_name: *const StringView,
        task: *mut rt::c_void,
        recurring: bool,
    ) {
        let dont_skip_frames: i32 = 0;
        Self::async_task_scheduled_for_stack(this, task_name, task, recurring, dont_skip_frames);
        Self::async_task_candidate_for_stepping(this, task);
    }

    pub unsafe fn async_task_canceled(this: *mut Self, task: *mut rt::c_void) {
        Self::async_task_canceled_for_stack(this, task);
        Self::async_task_canceled_for_stepping(this, task);
    }

    pub unsafe fn async_task_started(this: *mut Self, task: *mut rt::c_void) {
        Self::async_task_started_for_stack(this, task);
        Self::async_task_started_for_stepping(this, task);
    }

    pub unsafe fn async_task_finished(this: *mut Self, task: *mut rt::c_void) {
        Self::async_task_finished_for_stepping(this, task);
        Self::async_task_finished_for_stack(this, task);
    }

    pub unsafe fn async_task_scheduled_for_stack(
        this: *mut Self,
        task_name: *const StringView,
        task: *mut rt::c_void,
        recurring: bool,
        skip_frame_count: i32,
    ) {
        if (*this).m_max_async_call_stack_depth == 0 {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(
            shared_ptr<AsyncStackTrace>,
            async_stack = {
                rt::temp!(t, String16);
                to_string16(t.p(), task_name);
                AsyncStackTrace::capture(this, t.live(), skip_frame_count)
            }
        );
        if async_stack.to_bool() {
            weak_ptr::<AsyncStackTrace>::assign(
                UnorderedMapAsyncStackTraceVoid::index(&raw mut (*this).m_async_task_stacks, &raw const task),
                async_stack,
            );
            if recurring {
                UnorderedSetVoid::insert_x(&raw mut (*this).m_recurring_tasks, &raw const task);
            }
            ListAsyncStackTrace::push_back_move(&raw mut (*this).m_all_async_stacks, &raw mut async_stack);
            Self::collect_old_async_stacks_if_needed(this);
        }
    }

    pub unsafe fn async_task_canceled_for_stack(this: *mut Self, task: *mut rt::c_void) {
        if (*this).m_max_async_call_stack_depth == 0 {
            return;
        }
        UnorderedMapAsyncStackTraceVoid::erase_k_ptr(&raw mut (*this).m_async_task_stacks, &raw const task);
        UnorderedSetVoid::erase_k(&raw mut (*this).m_recurring_tasks, &raw const task);
    }

    pub unsafe fn async_task_started_for_stack(this: *mut Self, task: *mut rt::c_void) {
        if (*this).m_max_async_call_stack_depth == 0 {
            return;
        }
        // Needs to support following order of events:
        // - asyncTaskScheduled
        //   <-- attached here -->
        // - asyncTaskStarted
        // - asyncTaskCanceled <-- canceled before finished
        //   <-- async stack requested here -->
        // - asyncTaskFinished
        VectorVoidPtrAllocator_2::push_back(&raw mut (*this).m_current_tasks, task);
        let stack_it =
            UnorderedMapAsyncStackTraceVoid::find_ptr_3(&raw mut (*this).m_async_task_stacks, &raw const task);
        if !eq::<*mut rt::c_void, weak_ptr<AsyncStackTrace>>(
            stack_it,
            UnorderedMapAsyncStackTraceVoid::end(&raw mut (*this).m_async_task_stacks),
        ) && !(*stack_it.arrow()).second.expired()
        {
            rt::scoped!(
                shared_ptr<AsyncStackTrace>,
                stack = <shared_ptr<AsyncStackTrace>>::with_r((*stack_it.arrow()).second)
            );
            VectorAsyncStackTrace::push_back_7(&raw mut (*this).m_current_async_parent, &raw const stack);
        } else {
            VectorAsyncStackTrace::emplace_back_3(&raw mut (*this).m_current_async_parent);
        }
        VectorV8StackTraceId::emplace_back_v8_stack_trace_id_v8_stack_trace_id_allocator(
            &raw mut (*this).m_current_external_parent,
        );
    }

    pub unsafe fn async_task_finished_for_stack(this: *mut Self, task: *mut rt::c_void) {
        if (*this).m_max_async_call_stack_depth == 0 {
            return;
        }
        // We could start instrumenting half way and the stack is empty.
        if VectorVoidPtrAllocator_2::empty(&raw const (*this).m_current_tasks) {
            return;
        }
        VectorVoidPtrAllocator_2::pop_back(&raw mut (*this).m_current_tasks);
        VectorAsyncStackTrace::pop_back_2(&raw mut (*this).m_current_async_parent);
        VectorV8StackTraceId::pop_back(&raw mut (*this).m_current_external_parent);
        if hash_table::eq_hash_const_iterator::<*mut rt::c_void, *mut rt::c_void>(
            UnorderedSetVoid::find(&raw mut (*this).m_recurring_tasks, &raw const task),
            UnorderedSetVoid::end(&raw mut (*this).m_recurring_tasks),
        ) {
            Self::async_task_canceled_for_stack(this, task);
        }
    }

    pub unsafe fn async_task_candidate_for_stepping(this: *mut Self, task: *mut rt::c_void) {
        if !(*this).m_pause_on_async_call {
            return;
        }
        let context_group_id = Self::current_context_group_id(this);
        if context_group_id != (*this).m_target_context_group_id {
            return;
        }
        (*this).m_task_with_scheduled_break = task;
        (*this).m_pause_on_async_call = false;
        clear_stepping((*this).m_isolate); // Cancel step into.
    }

    pub unsafe fn async_task_started_for_stepping(this: *mut Self, task: *mut rt::c_void) {
        // TODO(kozyatinskiy): we should search task in async chain to support
        // blackboxing.
        if task != (*this).m_task_with_scheduled_break {
            return;
        }
        let did_have_break = Self::has_scheduled_break_on_next_function_call(this);
        (*this).m_task_with_scheduled_break_pause_requested = true;
        if did_have_break {
            return;
        }
        (*this).m_target_context_group_id = Self::current_context_group_id(this);
        set_break_on_next_function_call((*this).m_isolate);
    }

    pub unsafe fn async_task_finished_for_stepping(this: *mut Self, task: *mut rt::c_void) {
        if task != (*this).m_task_with_scheduled_break {
            return;
        }
        (*this).m_task_with_scheduled_break = std::ptr::null_mut::<rt::c_void>();
        (*this).m_task_with_scheduled_break_pause_requested = false;
        if Self::has_scheduled_break_on_next_function_call(this) {
            return;
        }
        clear_break_on_next_function_call((*this).m_isolate);
    }

    pub unsafe fn async_task_canceled_for_stepping(this: *mut Self, task: *mut rt::c_void) {
        Self::async_task_finished_for_stepping(this, task);
    }

    pub unsafe fn async_stack_trace_captured(this: *mut Self, mut id: i32) {
        rt::scoped!(shared_ptr<AsyncStackTrace>, async_stack = Self::current_async_parent(this));
        if async_stack.to_bool() {
            UnorderedMapAsyncStackTraceI32::emplace::<
                *mut i32,
                *mut shared_ptr<AsyncStackTrace>,
                *mut i32,
                *mut shared_ptr<AsyncStackTrace>,
            >(&raw mut (*this).m_async_parents, &raw mut id, &raw mut async_stack);
        }
        let mut external_parent = Self::current_external_parent(this);
        if !V8StackTraceId::is_invalid(&raw const external_parent) {
            DequeI32PairAllocator::push_back_move_move_2::<12>(
                &raw mut (*this).m_external_parents,
                &mut make_pair_4::<i32, V8StackTraceId>(id, &raw mut external_parent),
            );
        }
    }

    pub unsafe fn all_async_tasks_canceled(this: *mut Self) {
        UnorderedMapAsyncStackTraceVoid::clear(&raw mut (*this).m_async_task_stacks);
        UnorderedSetVoid::clear_2(&raw mut (*this).m_recurring_tasks);
        VectorAsyncStackTrace::clear_2(&raw mut (*this).m_current_async_parent);
        VectorV8StackTraceId::clear(&raw mut (*this).m_current_external_parent);
        VectorVoidPtrAllocator_2::clear(&raw mut (*this).m_current_tasks);
        VectorAsyncStackTrace::clear_2(&raw mut (*this).m_current_async_parent);
        DequeI32PairAllocator::clear_2::<12, 12>(&raw mut (*this).m_external_parents);
        ListAsyncStackTrace::clear(&raw mut (*this).m_all_async_stacks);
    }

    pub unsafe fn mute_script_parsed_events(this: *mut Self) {
        (*this).m_ignore_script_parsed_events_counter = (*this).m_ignore_script_parsed_events_counter.wrapping_add(1);
    }

    pub unsafe fn unmute_script_parsed_events(this: *mut Self) {
        (*this).m_ignore_script_parsed_events_counter = (*this).m_ignore_script_parsed_events_counter.wrapping_sub(1);
    }

    pub unsafe fn capture_stack_trace(this: *mut Self, full_stack: bool) -> UniquePtrV8StackTraceImpl {
        let context_group_id = Self::current_context_group_id(this);
        if context_group_id == 0 {
            return UniquePtrV8StackTraceImpl::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut stack_size: i32 = 1;
        if full_stack {
            stack_size = V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE;
        } else {
            {
                rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
                V8InspectorImpl::for_each_session((*this).m_inspector, context_group_id, {
                    function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                        CaptureStackTraceClosure,
                    >(
                        t.p(), CaptureStackTraceClosure { this_: this, stack_size: &raw mut stack_size }
                    );
                    t.live()
                });
            }
        }
        V8StackTraceImpl::capture(this, stack_size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureStackTraceClosure {
    pub this_: *mut V8Debugger,
    pub stack_size: *mut i32,
}

impl CaptureStackTraceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8RuntimeAgentImpl::enabled(V8InspectorSessionImpl::runtime_agent(session)) {
            *(*this).stack_size = V8Debugger::max_call_stack_size_to_capture((*this).this_);
        }
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for CaptureStackTraceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        CaptureStackTraceClosure::call(this, session)
    }
}

impl V8Debugger {
    pub unsafe fn current_context_group_id(this: *mut Self) -> i32 {
        if !Isolate::in_context((*this).m_isolate) {
            return 0;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        V8InspectorImpl::context_group_id((*this).m_inspector, Isolate::get_current_context((*this).m_isolate))
    }

    pub unsafe fn collect_old_async_stacks_if_needed(this: *mut Self) {
        if ListAsyncStackTrace::size(&raw const (*this).m_all_async_stacks) <= (*this).m_max_async_call_stacks {
            return;
        }
        let half_of_limit_rounded_up = (*this).m_max_async_call_stacks / 2 + (*this).m_max_async_call_stacks % 2;
        while ListAsyncStackTrace::size(&raw const (*this).m_all_async_stacks) > half_of_limit_rounded_up {
            ListAsyncStackTrace::pop_front(&raw mut (*this).m_all_async_stacks);
        }
        cleanup_expired_weak_pointers::<
            *mut rt::c_void,
            AsyncStackTrace,
            HashPtr<*mut rt::c_void>,
            equal_to<*mut rt::c_void>,
        >(&raw mut (*this).m_async_task_stacks);
        cleanup_expired_weak_pointers::<
            CachedStackFrameKey,
            StackFrame,
            CachedStackFrameKeyHash,
            CachedStackFrameKeyEqual,
        >(&raw mut (*this).m_cached_stack_frames);
        cleanup_expired_weak_pointers::<i32, AsyncStackTrace, hash<i32>, equal_to<i32>>(
            &raw mut (*this).m_async_parents,
        );
        cleanup_expired_weak_pointers::<usize, AsyncStackTrace, hash<usize>, equal_to<usize>>(
            &raw mut (*this).m_stored_stack_traces,
        );
        let mut it = UnorderedSetVoid::begin(&raw mut (*this).m_recurring_tasks);
        while ne_hash_const_iterator::<*mut rt::c_void, *mut rt::c_void>(
            it,
            UnorderedSetVoid::end(&raw mut (*this).m_recurring_tasks),
        ) {
            if eq::<*mut rt::c_void, weak_ptr<AsyncStackTrace>>(
                UnorderedMapAsyncStackTraceVoid::find_ptr_3(&raw mut (*this).m_async_task_stacks, it.deref()),
                UnorderedMapAsyncStackTraceVoid::end(&raw mut (*this).m_async_task_stacks),
            ) {
                it = UnorderedSetVoid::erase(&raw mut (*this).m_recurring_tasks, it);
            } else {
                HashConstIteratorVoidPtrHashNodePtr::inc(&raw mut it);
            }
        }
        if DequeI32PairAllocator::size(&raw const (*this).m_external_parents) > MAX_EXTERNAL_PARENTS {
            let half_of_external_parents =
                DequeI32PairAllocator::size(&raw const (*this).m_external_parents).wrapping_add(1) / 2;
            while DequeI32PairAllocator::size(&raw const (*this).m_external_parents) > half_of_external_parents {
                DequeI32PairAllocator::pop_front::<12>(&raw mut (*this).m_external_parents);
            }
        }
    }

    pub unsafe fn symbolize(this: *mut Self, v8_frame: Local<v8_debug::StackFrame>) -> shared_ptr<StackFrame> {
        let script_id = v8_debug::StackFrame::get_script_id(Local::<v8_debug::StackFrame>::arrow(&raw const v8_frame));
        let mut location =
            v8_debug::StackFrame::get_location(Local::<v8_debug::StackFrame>::arrow(&raw const v8_frame));
        let line_number = v8_script::Location::get_line_number(&raw mut location);
        let column_number = v8_script::Location::get_column_number(&raw mut location);
        let mut key = CachedStackFrameKey { script_id, line_number, column_number };
        rt::object!(
            String16,
            function_name = to_protocol_string(
                Self::isolate(this),
                v8_debug::StackFrame::get_function_name(Local::<v8_debug::StackFrame>::arrow(&raw const v8_frame))
            )
        );
        let it = UnorderedMapStackFrame::find(&raw mut (*this).m_cached_stack_frames, &raw const key);
        let mut stack_frame = <shared_ptr<StackFrame>>::new();
        let _stack_frame = rt::guard(&raw mut stack_frame);
        if !eq::<CachedStackFrameKey, weak_ptr<StackFrame>>(
            it,
            UnorderedMapStackFrame::end(&raw mut (*this).m_cached_stack_frames),
        ) && (*<shared_ptr<StackFrame>>::assign_move(
            &raw mut stack_frame,
            &mut rt::scoped(weak_ptr::<StackFrame>::lock(&raw const (*it.arrow()).second)).0,
        ))
        .to_bool()
        {
            if String16::eq(StackFrame::function_name(stack_frame.arrow()), function_name) {
                core::mem::forget(_stack_frame);
                return stack_frame;
            }
        }
        rt::object!(
            String16,
            source_url = to_protocol_string(
                Self::isolate(this),
                v8_debug::StackFrame::get_script_name_or_source_url(Local::<v8_debug::StackFrame>::arrow(
                    &raw const v8_frame
                ))
            )
        );
        let has_source_url_comment = Local::<String>::ne(
            &v8_debug::StackFrame::get_script_name(Local::<v8_debug::StackFrame>::arrow(&raw const v8_frame)),
            &v8_debug::StackFrame::get_script_name_or_source_url(Local::<v8_debug::StackFrame>::arrow(
                &raw const v8_frame,
            )),
        );
        let a = v8_debug::StackFrame::is_script_opaque(Local::<v8_debug::StackFrame>::arrow(&raw const v8_frame));
        <shared_ptr<StackFrame>>::assign_move(
            &raw mut stack_frame,
            &mut rt::scoped(make_shared_stack_frame(
                function_name,
                script_id,
                source_url,
                line_number,
                column_number,
                has_source_url_comment,
                a,
            ))
            .0,
        );
        UnorderedMapStackFrame::emplace::<
            *mut CachedStackFrameKey,
            *mut shared_ptr<StackFrame>,
            *mut CachedStackFrameKey,
            *mut shared_ptr<StackFrame>,
        >(&raw mut (*this).m_cached_stack_frames, &raw mut key, &raw mut stack_frame);
        core::mem::forget(_stack_frame);
        stack_frame
    }

    pub unsafe fn set_max_async_task_stacks_for_test(this: *mut Self, limit: i32) {
        (*this).m_max_async_call_stacks = 0;
        Self::collect_old_async_stacks_if_needed(this);
        (*this).m_max_async_call_stacks = limit as usize;
    }

    pub unsafe fn debugger_id_for(this: *mut Self, context_group_id: i32) -> V8DebuggerId {
        let it = UnorderedMapV8DebuggerId::find(
            &raw mut (*this).m_context_group_id_to_debugger_id,
            &raw const context_group_id,
        );
        if !eq::<i32, V8DebuggerId>(
            it,
            UnorderedMapV8DebuggerId::end(&raw mut (*this).m_context_group_id_to_debugger_id),
        ) {
            return (*it.arrow()).second;
        }
        let debugger_id = V8DebuggerId::generate((*this).m_inspector);
        UnorderedMapV8DebuggerId::insert_hash_value_type_2(&raw mut (*this).m_context_group_id_to_debugger_id, __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeV8DebuggerId>>::from___hash_value_type_hash_iterator(it), &mut make_pair::<i32, V8DebuggerId>(context_group_id, debugger_id));
        debugger_id
    }

    pub unsafe fn add_internal_object(
        this: *mut Self,
        context: Local<Context>,
        object: Local<Object>,
        type_: V8InternalValueType,
    ) -> bool {
        let context_id = InspectedContext::context_id_with_context(context);
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context = V8InspectorImpl::get_context((*this).m_inspector, context_id)
        );
        if inspected_context.to_bool() {
            InspectedContext::add_internal_object(inspected_context.arrow(), object, type_)
        } else {
            false
        }
    }

    pub unsafe fn dump_async_task_stacks_state_for_test(this: *mut Self) {
        rt::fprintf(
            *stdout.p(),
            c"Async stacks count: %zu\n".as_ptr(),
            rt::va!(ListAsyncStackTrace::size(&raw const (*this).m_all_async_stacks)),
        );
        rt::fprintf(
            *stdout.p(),
            c"Scheduled async tasks: %zu\n".as_ptr(),
            rt::va!(UnorderedMapAsyncStackTraceVoid::size(&raw const (*this).m_async_task_stacks)),
        );
        rt::fprintf(
            *stdout.p(),
            c"Recurring async tasks: %zu\n".as_ptr(),
            rt::va!(UnorderedSetVoid::size(&raw const (*this).m_recurring_tasks)),
        );
        rt::fprintf(*stdout.p(), c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn has_scheduled_break_on_next_function_call(this: *const Self) -> bool {
        (*this).m_pause_on_next_call_requested
            || (*this).m_task_with_scheduled_break_pause_requested
            || (*this).m_external_async_task_pause_requested
    }
}
