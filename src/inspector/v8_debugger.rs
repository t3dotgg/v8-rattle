// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger.cc, src/inspector/v8-debugger.h

use crate::gen_::src::inspector::protocol::Debugger::{Any, Current};
use crate::gen_::src::inspector::protocol::Runtime::TerminateExecutionCallbackImpl;
use crate::imports::stdout;
use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_46a3;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_inspector::{StringView, V8InspectorClient, V8InspectorClient_vtable, V8StackTraceId};
use crate::include::v8_isolate::{Isolate, Isolate_AllowJavascriptExecutionScope};
use crate::include::v8_local_handle::{
    HandleScope, LocalVector_Value, Local_Array, Local_Context, Local_Function, Local_GeneratorObject, Local_Message,
    Local_Name, Local_Object, Local_StackFrame, Local_StackTrace, Local_String_, Local_Value, MaybeLocal_Array,
    MaybeLocal_Context, MaybeLocal_Value, v8_Local_Script_dacc5,
};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{
    Global_Context, Global_Object, PersistentBase_Context, PersistentBase_Object, v8_PersistentBase_Script_92194,
};
use crate::include::v8_primitive::Null;
use crate::include::v8_profiler::{HeapProfiler, QueryObjectPredicate};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{
    make_shared_StackFrame_3693, shared_ptr_AsyncStackTrace, shared_ptr_StackFrame, weak_ptr_AsyncStackTrace,
    weak_ptr_StackFrame,
};
use crate::lib::source_location::{__Cr_source_location___impl_value_e822c, source_location};
use crate::lib::string::string;
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__algorithm::find_if::find_if_b064;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_313fc;
use crate::src::copies::lib::__hash_table::{
    __hash_const_iterator_a477, op_eq___hash_const_iterator_a477_ref,
    op_ne___hash_const_iterator___hash_node_i32_void_ptr_ptr_ref, op_ne___hash_const_iterator_a477_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_V8DebuggerScript_1a60, make_unique_V8DebuggerScript_3ff3, unique_ptr_Location,
    unique_ptr_ScopeIterator, unique_ptr_TerminateExecutionCallback, unique_ptr_V8StackTrace,
    unique_ptr_V8StackTraceImpl,
};
use crate::src::copies::lib::__utility::pair::{
    get_0_const_i32_unordered_set_i32, get_1_const_i32_unordered_set_i32, make_pair_i32_ref_V8DebuggerId_ref,
    make_pair_i32_ref_V8StackTraceId_ref, op_eq_isize_isize_isize_isize, pair_a4c2,
    pair_const_V8RuntimeAgentImpl_ptr_i32, pair_const_i32_unordered_set_i32, pair_i32_V8StackTraceId,
};
use crate::src::copies::lib::__vector::vector::{
    vector_Global_Object, vector_Global_Script, vector_V8StackTraceId, vector_i32, vector_shared_ptr_AsyncStackTrace,
    vector_unique_ptr_V8DebuggerScript, vector_void_ptr,
};
use crate::src::copies::lib::deque::{deque_pair_i32_V8StackTraceId, op_eq___deque_iterator_437e_ref};
use crate::src::copies::lib::list::list_shared_ptr_AsyncStackTrace;
use crate::src::copies::lib::map::{__map_iterator_dd60, map_i32_unordered_set_i32, op_ne___map_iterator_dd60_ref};
use crate::src::copies::lib::unordered_map::{
    __hash_map_const_iterator_5a17, __hash_map_iterator_4519, __hash_map_iterator_544d, __hash_map_iterator_864f,
    __hash_map_iterator_b99c, __hash_map_iterator_cabf, __hash_map_iterator_fc4e,
    op_eq___hash_map_const_iterator_fb8c_ref, op_eq___hash_map_iterator_3996_ref, op_eq___hash_map_iterator_4519_ref,
    op_eq___hash_map_iterator_544d_ref, op_eq___hash_map_iterator_864f_ref, op_eq___hash_map_iterator_b99c_ref,
    op_eq___hash_map_iterator_cabf_ref, op_eq___hash_map_iterator_fc4e_ref, unordered_map_V8DebuggerAgentImpl_ptr_i32,
    unordered_map_V8RuntimeAgentImpl_ptr_i32, unordered_map_b4ef, unordered_map_i32_V8DebuggerId,
    unordered_map_i32_weak_ptr_AsyncStackTrace, unordered_map_usize_weak_ptr_AsyncStackTrace,
    unordered_map_void_ptr_c863,
};
use crate::src::copies::lib::unordered_set::{unordered_set_i32, unordered_set_void_ptr};
use crate::src::debug::debug_interface::{
    AsyncEventDelegate, AsyncEventDelegate_vtable, BreakRightNow, CanBreakProgram, ChangeBreakOnException,
    ClearBreakOnNextFunctionCall, ClearStepping, CreateMessageFromException, DebugDelegate,
    DebugDelegate_ActionAfterInstrumentation, EnterDebuggingForIsolate, ExceptionBreakState, ExceptionType,
    GeneratorObject, GetContextScripts, GetCreationContext, GetInspector, GetInternalProperties, GetLoadedScripts,
    GetPrivateMembers, LeaveDebuggingForIsolate, NoBreakOnException, PrepareRestartFrame, PrepareStep,
    RemoveBreakpoint, ScopeIterator, ScopeIterator_vtable, Script, SetAsyncEventDelegate, SetBreakOnNextFunctionCall,
    SetBreakPointsActive, SetDebugDelegate, SetTerminateOnResume, StepInto, StepOut, StepOver, break_reason,
    debug_delegate_action_after_instrumentation, kException, private_member_filter, scope_iterator_variable_info,
};
use crate::src::debug::interface_types::{
    DebugAsyncActionType, Location, kDebugAwait, kDebugDidHandle, kDebugPromiseCatch, kDebugPromiseFinally,
    kDebugPromiseThen, kDebugStackTraceCaptured, kDebugWillHandle,
};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::inspected_context::{InspectedContext, V8InternalValueType, v8_internal_value_type};
use crate::src::inspector::string_16::{String16, op_add};
use crate::src::inspector::string_util::{
    toProtocolString, toProtocolStringWithTypeCheck, toString16, toStringView, toV8String, toV8StringInternalized,
};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, V8StackTraceImpl};
use crate::src::inspector::v8_value_utils::{createDataProperty, createDataProperty_Local_Object};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;

pub const kMaxAsyncTaskStacks: usize = 8 * 1024;

pub const kMaxExternalParents: usize = 1 * 1024;

pub const kNoBreakpointId: i32 = 0;

pub unsafe fn cleanupExpiredWeakPointers_18f3(map: *mut unordered_map_i32_weak_ptr_AsyncStackTrace) {
    let mut it = unordered_map_i32_weak_ptr_AsyncStackTrace::begin(map);
    while !op_eq___hash_map_iterator_b99c_ref(it, unordered_map_i32_weak_ptr_AsyncStackTrace::end(map)) {
        if (*it.op_arrow()).second.expired() {
            it = unordered_map_i32_weak_ptr_AsyncStackTrace::erase(map, it);
        } else {
            __hash_map_iterator_b99c::op_inc(&raw mut it);
        }
    }
}

pub unsafe fn cleanupExpiredWeakPointers_6f6c(map: *mut unordered_map_usize_weak_ptr_AsyncStackTrace) {
    let mut it = unordered_map_usize_weak_ptr_AsyncStackTrace::begin(map);
    while !op_eq___hash_map_iterator_4519_ref(it, unordered_map_usize_weak_ptr_AsyncStackTrace::end(map)) {
        if (*it.op_arrow()).second.expired() {
            it = unordered_map_usize_weak_ptr_AsyncStackTrace::erase(map, it);
        } else {
            __hash_map_iterator_4519::op_inc(&raw mut it);
        }
    }
}

pub unsafe fn cleanupExpiredWeakPointers_095d(map: *mut unordered_map_b4ef) {
    let mut it = unordered_map_b4ef::begin(map);
    while !op_eq___hash_map_iterator_864f_ref(it, unordered_map_b4ef::end(map)) {
        if (*it.op_arrow()).second.expired() {
            it = unordered_map_b4ef::erase(map, it);
        } else {
            __hash_map_iterator_864f::op_inc(&raw mut it);
        }
    }
}

pub unsafe fn cleanupExpiredWeakPointers_3e15(map: *mut unordered_map_void_ptr_c863) {
    let mut it = unordered_map_void_ptr_c863::begin(map);
    while !op_eq___hash_map_iterator_cabf_ref(it, unordered_map_void_ptr_c863::end(map)) {
        if (*it.op_arrow()).second.expired() {
            it = unordered_map_void_ptr_c863::erase___hash_map_iterator_cabf(map, it);
        } else {
            __hash_map_iterator_cabf::op_inc(&raw mut it);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchPrototypePredicate {
    pub base: QueryObjectPredicate,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_context: Local_Context,
    pub m_prototype: Local_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchPrototypePredicate_vtable {
    pub destroy: unsafe fn(*mut MatchPrototypePredicate),
    pub delete: unsafe fn(*mut MatchPrototypePredicate),
    pub Filter: unsafe fn(*mut MatchPrototypePredicate, usize) -> bool,
}

pub static MatchPrototypePredicate_VTABLE: rt::Const<(rt::VTable<MatchPrototypePredicate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatchPrototypePredicate_vtable {
            destroy: MatchPrototypePredicate::dtor,
            delete: |p0| unsafe {
                MatchPrototypePredicate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Filter: |p0, p1| unsafe { MatchPrototypePredicate::Filter(p0, rt::same_bytes(p1)) },
        },
    },));

impl MatchPrototypePredicate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { QueryObjectPredicate::dtor(this as *mut QueryObjectPredicate); }

    #[inline]
    pub unsafe fn new(inspector: *mut V8InspectorImpl, context: Local_Context, prototype: Local_Object) -> Self {
        let mut this = Self {
            base: QueryObjectPredicate::new(),
            m_inspector: inspector,
            m_context: context,
            m_prototype: Local_Value::new_Object(prototype),
        };
        this.base.vptr = &raw const MatchPrototypePredicate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Filter(this: *mut Self, object: Local_Object) -> bool {
        if Value::IsModuleNamespaceObject(Local_Object::op_arrow(&raw const object) as *const Value) {
            return false;
        }
        let mut objectContext = Local_Context::new();
        if !MaybeLocal_Context::ToLocal_Context(&GetCreationContext(object), &raw mut objectContext) {
            return false;
        }
        if Local_Context::op_ne_Context(&raw const objectContext, &raw const (*this).m_context) {
            return false;
        }
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        if !((**(this_1 as *const *const V8InspectorClient_vtable)).isInspectableHeapObject)(
            this_1,
            rt::same_bytes(object),
        ) {
            return false;
        }
        // Get prototype chain for current object until first visited prototype.
        let mut prototype = Object::GetPrototype(Local_Object::op_arrow(&raw const object));
        while Value::IsObject(Local_Value::op_arrow(&raw const prototype)) {
            if Local_Value::op_eq_Value(&raw const (*this).m_prototype, &raw const prototype) {
                return true;
            }
            prototype = Object::GetPrototype(Local_Object::op_arrow(&prototype.As_Object()));
        }
        false
    }
}

impl V8Debugger {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, inspector: *mut V8InspectorImpl) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base_AsyncEventDelegate = AsyncEventDelegate::new();
        (*this).base_DebugDelegate.vptr = &raw const V8Debugger_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_AsyncEventDelegate.vptr = &raw const V8Debugger_VTABLE.0.1.slots as *const rt::Table;
        (*this).m_isolate = isolate;
        (*this).m_inspector = inspector;
        (*this).m_enableCount = 0;
        (*this).m_breakpointsActiveCount = 0;
        (*this).m_ignoreScriptParsedEventsCounter = 0;
        (*this).m_originalHeapLimit = 0;
        (*this).m_scheduledOOMBreak = false;
        (*this).m_targetContextGroupId = 0;
        (*this).m_pausedContextGroupId = 0;
        (*this).m_instrumentationPause = false;
        (*this).m_requestedPauseAfterInstrumentation = false;
        (*this).m_continueToLocationBreakpointId = kNoBreakpointId;
        String16::ctor(&raw mut (*this).m_continueToLocationTargetCallFrames);
        (*this).m_continueToLocationStack = unique_ptr_V8StackTraceImpl::new_8f04();
        (*this).m_cachedStackFrames = unordered_map_b4ef::new();
        (*this).m_asyncTaskStacks = unordered_map_void_ptr_c863::new();
        (*this).m_recurringTasks = unordered_set_void_ptr::new();
        (*this).m_maxAsyncCallStacks = kMaxAsyncTaskStacks;
        (*this).m_maxAsyncCallStackDepth = 0;
        (*this).m_maxCallStackSizeToCapture = V8StackTraceImpl::kDefaultMaxCallStackSizeToCapture;
        (*this).m_currentTasks = vector_void_ptr::new();
        (*this).m_currentAsyncParent = vector_shared_ptr_AsyncStackTrace::new();
        (*this).m_currentExternalParent = vector_V8StackTraceId::new();
        (*this).m_asyncParents = unordered_map_i32_weak_ptr_AsyncStackTrace::new();
        (*this).m_externalParents = deque_pair_i32_V8StackTraceId::new();
        list_shared_ptr_AsyncStackTrace::ctor(&raw mut (*this).m_allAsyncStacks);
        (*this).m_maxAsyncCallStackDepthMap = unordered_map_V8DebuggerAgentImpl_ptr_i32::new();
        (*this).m_maxCallStackSizeToCaptureMap = unordered_map_V8RuntimeAgentImpl_ptr_i32::new();
        (*this).m_taskWithScheduledBreak = std::ptr::null_mut::<rt::c_void>();
        (*this).m_externalAsyncTaskPauseRequested = false;
        (*this).m_taskWithScheduledBreakPauseRequested = false;
        (*this).m_pauseOnNextCallRequested = false;
        (*this).m_pauseOnExceptionsState = NoBreakOnException;
        (*this).m_pauseOnAsyncCall = false;
        (*this).m_storedStackTraces = unordered_map_usize_weak_ptr_AsyncStackTrace::new();
        (*this).m_lastStackTraceId = 0;
        (*this).m_contextGroupIdToDebuggerId = unordered_map_i32_V8DebuggerId::new();
        (*this).m_terminateExecutionCallback = unique_ptr_TerminateExecutionCallback::new_b3bf();
        (*this).m_terminateExecutionCallbackContext = Global_Context::new();
        (*this).m_terminateExecutionCallbackMicrotaskQueue =
            BasicPersistent_MicrotaskQueue_46a3::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_e822c.p(),
            }));
        (*this).m_terminateExecutionReported = true;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_DebugDelegate.vptr = &raw const V8Debugger_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_AsyncEventDelegate.vptr = &raw const V8Debugger_VTABLE.0.1.slots as *const rt::Table;
        Isolate::RemoveCallCompletedCallback((*this).m_isolate, Some(Self::terminateExecutionCompletedCallback));
        let microtask_queue =
            BasicPersistent_MicrotaskQueue_46a3::Get(&raw const (*this).m_terminateExecutionCallbackMicrotaskQueue);
        if !microtask_queue.is_null() {
            MicrotaskQueue::RemoveMicrotasksCompletedCallback(
                microtask_queue as *mut MicrotaskQueue,
                Some(Self::terminateExecutionCompletedCallbackIgnoringData),
                microtask_queue as *mut rt::c_void,
            );
        }
        BasicPersistent_MicrotaskQueue_46a3::Clear(&raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue);
        PersistentBase_Context::Reset(&raw mut (*this).m_terminateExecutionCallbackContext.base);
        BasicPersistent_MicrotaskQueue_46a3::dtor(&raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue);
        Global_Context::dtor(&raw mut (*this).m_terminateExecutionCallbackContext);
        unique_ptr_TerminateExecutionCallback::dtor(&raw mut (*this).m_terminateExecutionCallback);
        unordered_map_i32_V8DebuggerId::dtor(&raw mut (*this).m_contextGroupIdToDebuggerId);
        unordered_map_usize_weak_ptr_AsyncStackTrace::dtor(&raw mut (*this).m_storedStackTraces);
        unordered_map_V8RuntimeAgentImpl_ptr_i32::dtor(&raw mut (*this).m_maxCallStackSizeToCaptureMap);
        unordered_map_V8DebuggerAgentImpl_ptr_i32::dtor(&raw mut (*this).m_maxAsyncCallStackDepthMap);
        list_shared_ptr_AsyncStackTrace::dtor(&raw mut (*this).m_allAsyncStacks);
        deque_pair_i32_V8StackTraceId::dtor(&raw mut (*this).m_externalParents);
        unordered_map_i32_weak_ptr_AsyncStackTrace::dtor(&raw mut (*this).m_asyncParents);
        vector_V8StackTraceId::dtor(&raw mut (*this).m_currentExternalParent);
        vector_shared_ptr_AsyncStackTrace::dtor(&raw mut (*this).m_currentAsyncParent);
        vector_void_ptr::dtor(&raw mut (*this).m_currentTasks);
        unordered_set_void_ptr::dtor(&raw mut (*this).m_recurringTasks);
        unordered_map_void_ptr_c863::dtor(&raw mut (*this).m_asyncTaskStacks);
        unordered_map_b4ef::dtor(&raw mut (*this).m_cachedStackFrames);
        unique_ptr_V8StackTraceImpl::dtor(&raw mut (*this).m_continueToLocationStack);
        String16::dtor(&raw mut (*this).m_continueToLocationTargetCallFrames);
        AsyncEventDelegate::dtor(&raw mut (*this).base_AsyncEventDelegate);
        DebugDelegate::dtor(this as *mut DebugDelegate);
    }

    pub unsafe fn enable(this: *mut Self) {
        let v_1 = (*this).m_enableCount;
        (*this).m_enableCount = v_1.wrapping_add(1);
        if v_1 != 0 {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        SetDebugDelegate((*this).m_isolate, this as *mut DebugDelegate);
        Isolate::AddNearHeapLimitCallback(
            (*this).m_isolate,
            Some(Self::nearHeapLimitCallback),
            this as *mut rt::c_void,
        );
        ChangeBreakOnException((*this).m_isolate, NoBreakOnException);
        (*this).m_pauseOnExceptionsState = NoBreakOnException;
        EnterDebuggingForIsolate((*this).m_isolate);
    }

    pub unsafe fn disable(this: *mut Self) {
        if Self::isPaused(this) {
            let mut scheduledOOMBreak = (*this).m_scheduledOOMBreak;
            let mut hasAgentAcceptsPause: bool = false;
            if (*this).m_instrumentationPause {
                Self::quitMessageLoopIfAgentsFinishedInstrumentation(this);
            } else {
                {
                    rt::large_temp!(t_1, __Cr_function_fn_313fc);
                    V8InspectorImpl::forEachSession((*this).m_inspector, (*this).m_pausedContextGroupId, {
                        __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_03b0f(
                            t_1.p(),
                            V8Debugger_disable_Lambda {
                                scheduledOOMBreak: &raw mut scheduledOOMBreak,
                                hasAgentAcceptsPause: &raw mut hasAgentAcceptsPause,
                            },
                        );
                        t_1.live()
                    });
                }
                if !hasAgentAcceptsPause {
                    let this_2 = V8InspectorImpl::client((*this).m_inspector);
                    ((**(this_2 as *const *const V8InspectorClient_vtable)).quitMessageLoopOnPause)(this_2);
                }
            }
        }
        (*this).m_enableCount = (*this).m_enableCount.wrapping_sub(1);
        if (*this).m_enableCount != 0 {
            return;
        }
        Self::clearContinueToLocation(this);
        (*this).m_taskWithScheduledBreak = std::ptr::null_mut::<rt::c_void>();
        (*this).m_externalAsyncTaskPauseRequested = false;
        (*this).m_taskWithScheduledBreakPauseRequested = false;
        (*this).m_pauseOnNextCallRequested = false;
        (*this).m_pauseOnAsyncCall = false;
        LeaveDebuggingForIsolate((*this).m_isolate);
        SetDebugDelegate((*this).m_isolate, std::ptr::null_mut::<DebugDelegate>());
        Isolate::RemoveNearHeapLimitCallback(
            (*this).m_isolate,
            Some(Self::nearHeapLimitCallback),
            (*this).m_originalHeapLimit,
        );
        (*this).m_originalHeapLimit = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_disable_Lambda {
    pub scheduledOOMBreak: *mut bool,
    pub hasAgentAcceptsPause: *mut bool,
}

impl V8Debugger_disable_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::acceptsPause(V8InspectorSessionImpl::debuggerAgent(session), *(*this).scheduledOOMBreak)
        {
            *(*this).hasAgentAcceptsPause = true;
        }
    }
}

impl V8Debugger {
    pub unsafe fn isPausedInContextGroup(this: *const Self, contextGroupId: i32) -> bool {
        Self::isPaused(this) && (*this).m_pausedContextGroupId == contextGroupId
    }

    pub unsafe fn enabled(this: *const Self) -> bool { (*this).m_enableCount > 0 }

    pub unsafe fn getCompiledScripts(
        ret: *mut vector_unique_ptr_V8DebuggerScript,
        this: *mut Self,
        contextGroupId: i32,
        agent: *mut V8DebuggerAgentImpl,
    ) {
        *ret = vector_unique_ptr_V8DebuggerScript::new();
        let _result = rt::guard(ret);
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut scripts = vector_Global_Script::new();
        let _scripts = rt::guard(&raw mut scripts);
        GetLoadedScripts((*this).m_isolate, &raw mut scripts);
        let mut contextScripts = rt::room!(map_i32_unordered_set_i32);
        map_i32_unordered_set_i32::ctor(&raw mut contextScripts);
        let _contextScripts = rt::guard(&raw mut contextScripts);
        GetContextScripts((*this).m_isolate, &raw mut contextScripts);
        let mut i: usize = 0;
        while i < vector_Global_Script::size(&raw const scripts) {
            'next: {
                let script = v8_PersistentBase_Script_92194::Get(
                    vector_Global_Script::op_index(&raw mut scripts, i) as *const v8_PersistentBase_Script_92194,
                    (*this).m_isolate,
                );
                if !Script::WasCompiled(v8_Local_Script_dacc5::op_arrow(&raw const script)) {
                    break 'next;
                }
                let mut contextId: i32 = 0;
                if !Script::IsEmbedded(v8_Local_Script_dacc5::op_arrow(&raw const script)) {
                    let scriptId = Script::Id(v8_Local_Script_dacc5::op_arrow(&raw const script));
                    let mut begin_1 = map_i32_unordered_set_i32::begin(&raw mut contextScripts);
                    let end_1 = map_i32_unordered_set_i32::end(&raw mut contextScripts);
                    'outer: while op_ne___map_iterator_dd60_ref(begin_1, end_1) {
                        'next2: {
                            let parts: *const pair_const_i32_unordered_set_i32 =
                                __map_iterator_dd60::op_deref(&raw const begin_1);
                            let candidateContextId: *const i32 = get_0_const_i32_unordered_set_i32(parts);
                            let scriptIds: *const unordered_set_i32 = get_1_const_i32_unordered_set_i32(parts);
                            if V8InspectorImpl::contextGroupId((*this).m_inspector, *candidateContextId)
                                != contextGroupId
                            {
                                break 'next2;
                            }
                            let mut context = V8InspectorImpl::getContext((*this).m_inspector, *candidateContextId);
                            let _context = rt::guard(&raw mut context);
                            if !context.to_bool() || InspectedContext::context(context.op_arrow()).base.base.IsEmpty() {
                                break 'next2;
                            }
                            if op_ne___hash_const_iterator___hash_node_i32_void_ptr_ptr_ref(
                                unordered_set_i32::find_const(scriptIds, &raw const scriptId),
                                unordered_set_i32::end_const(scriptIds),
                            ) {
                                contextId = *candidateContextId;
                                break 'outer;
                            }
                        }
                        __map_iterator_dd60::op_inc(&raw mut begin_1);
                    }
                    if contextId == 0 {
                        break 'next;
                    }
                }
                vector_unique_ptr_V8DebuggerScript::push_back(
                    ret,
                    &mut rt::scoped(make_unique_V8DebuggerScript_1a60(
                        (*this).m_isolate,
                        script,
                        false,
                        contextId,
                        agent,
                        V8InspectorImpl::client((*this).m_inspector),
                    ))
                    .0,
                );
            }
            i = i.wrapping_add(1);
        }
        _result.forget();
    }

    pub unsafe fn setBreakpointsActive(this: *mut Self, active: bool) {
        if !Self::enabled(this) {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        (*this).m_breakpointsActiveCount = (*this).m_breakpointsActiveCount.wrapping_add(if active { 1 } else { -1 });
        SetBreakPointsActive((*this).m_isolate, (*this).m_breakpointsActiveCount != 0);
    }

    pub unsafe fn removeBreakpoint(this: *mut Self, id: i32) { RemoveBreakpoint((*this).m_isolate, id); }

    pub unsafe fn getPauseOnExceptionsState(this: *mut Self) -> ExceptionBreakState { (*this).m_pauseOnExceptionsState }

    pub unsafe fn setPauseOnExceptionsState(this: *mut Self, pauseOnExceptionsState: ExceptionBreakState) {
        if (*this).m_pauseOnExceptionsState as i32 == pauseOnExceptionsState as i32 {
            return;
        }
        ChangeBreakOnException((*this).m_isolate, pauseOnExceptionsState);
        (*this).m_pauseOnExceptionsState = pauseOnExceptionsState;
    }

    pub unsafe fn setPauseOnNextCall(this: *mut Self, pause: bool, targetContextGroupId: i32) {
        if Self::isPaused(this) {
            return;
        }
        if !pause && (*this).m_targetContextGroupId != 0 && (*this).m_targetContextGroupId != targetContextGroupId {
            return;
        }
        if pause {
            let didHaveBreak = Self::hasScheduledBreakOnNextFunctionCall(this);
            (*this).m_pauseOnNextCallRequested = true;
            if !didHaveBreak {
                (*this).m_targetContextGroupId = targetContextGroupId;
                SetBreakOnNextFunctionCall((*this).m_isolate);
            }
        } else {
            (*this).m_pauseOnNextCallRequested = false;
            if !Self::hasScheduledBreakOnNextFunctionCall(this) {
                ClearBreakOnNextFunctionCall((*this).m_isolate);
            }
        }
    }

    pub unsafe fn canBreakProgram(this: *mut Self) -> bool { CanBreakProgram((*this).m_isolate) }

    pub unsafe fn isInInstrumentationPause(this: *const Self) -> bool { (*this).m_instrumentationPause }

    pub unsafe fn breakProgram(this: *mut Self, targetContextGroupId: i32) {
        // Don't allow nested breaks.
        if Self::isPaused(this) {
            return;
        }
        (*this).m_targetContextGroupId = targetContextGroupId;
        BreakRightNow((*this).m_isolate, BreakReasons::new());
    }

    pub unsafe fn interruptAndBreak(this: *mut Self, targetContextGroupId: i32) {
        // Don't allow nested breaks.
        if Self::isPaused(this) {
            return;
        }
        (*this).m_targetContextGroupId = targetContextGroupId;
        Isolate::RequestInterrupt(
            (*this).m_isolate,
            V8Debugger_interruptAndBreak_Lambda::to_fn(&V8Debugger_interruptAndBreak_Lambda { _empty: 0 }),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_interruptAndBreak_Lambda {
    pub _empty: u8,
}

impl V8Debugger_interruptAndBreak_Lambda {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut Isolate, p2: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, p2);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Isolate, *mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: *mut rt::c_void) {
        BreakRightNow(isolate, BreakReasons { bits_: 128 });
    }
}

impl V8Debugger {
    pub unsafe fn requestPauseAfterInstrumentation(this: *mut Self) {
        (*this).m_requestedPauseAfterInstrumentation = true;
    }

    pub unsafe fn quitMessageLoopIfAgentsFinishedInstrumentation(this: *mut Self) {
        let mut allAgentsFinishedInstrumentation: bool = true;
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, (*this).m_pausedContextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_a5c2d(
                    t_1.p(),
                    V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda {
                        allAgentsFinishedInstrumentation: &raw mut allAgentsFinishedInstrumentation,
                    },
                );
                t_1.live()
            });
        }
        if allAgentsFinishedInstrumentation {
            let this_2 = V8InspectorImpl::client((*this).m_inspector);
            ((**(this_2 as *const *const V8InspectorClient_vtable)).quitMessageLoopOnPause)(this_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda {
    pub allAgentsFinishedInstrumentation: *mut bool,
}

impl V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !V8DebuggerAgentImpl::instrumentationFinished(V8InspectorSessionImpl::debuggerAgent(session)) {
            *(*this).allAgentsFinishedInstrumentation = false;
        }
    }
}

impl V8Debugger {
    pub unsafe fn continueProgram(this: *mut Self, targetContextGroupId: i32, terminateOnResume: bool) {
        if (*this).m_pausedContextGroupId != targetContextGroupId {
            return;
        }
        if Self::isPaused(this) {
            if (*this).m_instrumentationPause {
                Self::quitMessageLoopIfAgentsFinishedInstrumentation(this);
            } else if terminateOnResume {
                SetTerminateOnResume((*this).m_isolate);
                if (*this).m_terminateExecutionReported {
                    let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
                    let this_1 = V8InspectorImpl::client((*this).m_inspector);
                    let context: Local_Context = ((**(this_1 as *const *const V8InspectorClient_vtable))
                        .ensureDefaultContextInGroup)(
                        this_1, targetContextGroupId
                    );
                    Self::installTerminateExecutionCallbacks(this, context);
                }
                let this_2 = V8InspectorImpl::client((*this).m_inspector);
                ((**(this_2 as *const *const V8InspectorClient_vtable)).quitMessageLoopOnPause)(this_2);
            } else {
                let this_3 = V8InspectorImpl::client((*this).m_inspector);
                ((**(this_3 as *const *const V8InspectorClient_vtable)).quitMessageLoopOnPause)(this_3);
            }
        }
    }

    pub unsafe fn breakProgramOnAssert(this: *mut Self, targetContextGroupId: i32) {
        if !Self::enabled(this) {
            return;
        }
        if (*this).m_pauseOnExceptionsState as i32 == NoBreakOnException as i32 {
            return;
        }
        if Isolate::IsExecutionTerminating((*this).m_isolate) {
            return;
        }
        // Don't allow nested breaks.
        if Self::isPaused(this) {
            return;
        }
        if !Self::canBreakProgram(this) {
            return;
        }
        (*this).m_targetContextGroupId = targetContextGroupId;
        BreakRightNow((*this).m_isolate, BreakReasons { bits_: 16 });
    }

    pub unsafe fn stepIntoStatement(this: *mut Self, targetContextGroupId: i32, breakOnAsyncCall: bool) {
        (*this).m_targetContextGroupId = targetContextGroupId;
        (*this).m_pauseOnAsyncCall = breakOnAsyncCall;
        PrepareStep((*this).m_isolate, StepInto, false);
        Self::continueProgram(this, targetContextGroupId, false);
    }

    pub unsafe fn stepOverStatement(this: *mut Self, targetContextGroupId: i32, enterFunctions: bool) {
        (*this).m_targetContextGroupId = targetContextGroupId;
        PrepareStep((*this).m_isolate, StepOver, enterFunctions);
        Self::continueProgram(this, targetContextGroupId, false);
    }

    pub unsafe fn stepOutOfFunction(this: *mut Self, targetContextGroupId: i32) {
        (*this).m_targetContextGroupId = targetContextGroupId;
        PrepareStep((*this).m_isolate, StepOut, false);
        Self::continueProgram(this, targetContextGroupId, false);
    }

    pub unsafe fn terminateExecution(
        this: *mut Self,
        context: Local_Context,
        mut callback: unique_ptr_TerminateExecutionCallback,
    ) {
        let _callback = rt::guard(&raw mut callback);
        if !(*this).m_terminateExecutionReported {
            if callback.to_bool() {
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, DispatchResponse);
                    let this_1 = callback.op_arrow();
                    TerminateExecutionCallbackImpl::sendFailure(this_1 as *mut TerminateExecutionCallbackImpl, {
                        DispatchResponse::ServerError(t_2.p(), {
                            string::ctor_0(
                                t_3.p(),
                                c"There is current termination request in progress".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_3.live()
                        });
                        t_2.live()
                    });
                }
            }
            return;
        }
        unique_ptr_TerminateExecutionCallback::op_assign(
            &raw mut (*this).m_terminateExecutionCallback,
            &raw mut callback,
        );
        Self::installTerminateExecutionCallbacks(this, context);
        Isolate::TerminateExecution((*this).m_isolate);
    }

    pub unsafe fn installTerminateExecutionCallbacks(this: *mut Self, context: Local_Context) {
        Isolate::AddCallCompletedCallback((*this).m_isolate, Some(Self::terminateExecutionCompletedCallback));
        BasicPersistent_MicrotaskQueue_46a3::Clear(&raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue);
        if !context.base.base.IsEmpty() {
            PersistentBase_Context::Reset_Context(
                &raw mut (*this).m_terminateExecutionCallbackContext.base,
                (*this).m_isolate,
                &raw const context,
            );
            PersistentBase_Context::SetWeak(&raw mut (*this).m_terminateExecutionCallbackContext.base);
            let microtask_queue = Context::GetMicrotaskQueue(Local_Context::op_arrow(&raw const context));
            if !microtask_queue.is_null() {
                BasicPersistent_MicrotaskQueue_46a3::op_assign(
                    &raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue,
                    microtask_queue,
                );
                MicrotaskQueue::AddMicrotasksCompletedCallback(
                    microtask_queue as *mut MicrotaskQueue,
                    Some(Self::terminateExecutionCompletedCallbackIgnoringData),
                    microtask_queue as *mut rt::c_void,
                );
            }
        }
        (*this).m_terminateExecutionReported = false;
    }

    pub unsafe fn reportTermination(this: *mut Self) {
        if (*this).m_terminateExecutionReported {
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        Isolate::RemoveCallCompletedCallback((*this).m_isolate, Some(Self::terminateExecutionCompletedCallback));
        let microtask_queue =
            BasicPersistent_MicrotaskQueue_46a3::Get(&raw const (*this).m_terminateExecutionCallbackMicrotaskQueue);
        if !microtask_queue.is_null() {
            MicrotaskQueue::RemoveMicrotasksCompletedCallback(
                microtask_queue as *mut MicrotaskQueue,
                Some(Self::terminateExecutionCompletedCallbackIgnoringData),
                microtask_queue as *mut rt::c_void,
            );
        }
        BasicPersistent_MicrotaskQueue_46a3::Clear(&raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue);
        Isolate::CancelTerminateExecution((*this).m_isolate);
        PersistentBase_Context::Reset(&raw mut (*this).m_terminateExecutionCallbackContext.base);
        (*this).m_terminateExecutionReported = true;
        {
            let mut callback =
                unique_ptr_TerminateExecutionCallback::new(&raw mut (*this).m_terminateExecutionCallback);
            let _callback = rt::guard(&raw mut callback);
            if callback.to_bool() {
                let this_1 = callback.op_arrow();
                TerminateExecutionCallbackImpl::sendSuccess(this_1 as *mut TerminateExecutionCallbackImpl);
            }
        }
    }

    pub unsafe fn terminateExecutionCompletedCallback(isolate: *mut Isolate) {
        let inspector = GetInspector(isolate) as *mut V8InspectorImpl;
        if inspector.is_null() {
            return;
        }
        let debugger = V8InspectorImpl::debugger(inspector);
        Self::reportTermination(debugger);
    }

    pub unsafe fn terminateExecutionCompletedCallbackIgnoringData(isolate: *mut Isolate, data: *mut rt::c_void) {
        // Ensure that after every microtask completed callback we remove the
        // callback regardless of how `terminateExecutionCompletedCallback` behaves.
        MicrotaskQueue::RemoveMicrotasksCompletedCallback(
            data as *mut MicrotaskQueue,
            Some(Self::terminateExecutionCompletedCallbackIgnoringData),
            data,
        );
        Self::terminateExecutionCompletedCallback(isolate);
    }

    pub unsafe fn continueToLocation(
        ret: *mut DispatchResponse,
        this: *mut Self,
        targetContextGroupId: i32,
        script: *mut V8DebuggerScript,
        mut location: unique_ptr_Location,
        targetCallFrames: *const String16,
    ) {
        let _location = rt::guard(&raw mut location);
        (*this).m_targetContextGroupId = targetContextGroupId;
        let mut v8Location = rt::room!(Location);
        Location::ctor_i32(
            &raw mut v8Location,
            crate::gen_::src::inspector::protocol::Debugger::Location::getLineNumber(location.op_arrow()),
            crate::gen_::src::inspector::protocol::Debugger::Location::getColumnNumber(location.op_arrow(), 0),
        );
        if {
            rt::temp!(t_1, String16);
            String16::ctor(t_1.p());
            V8DebuggerScript::setBreakpoint(
                script,
                t_1.live(),
                &raw mut v8Location,
                &raw mut (*this).m_continueToLocationBreakpointId,
            )
        } {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                &raw mut (*this).m_continueToLocationTargetCallFrames,
                targetCallFrames,
            );
            if {
                rt::temp!(t_2, String16);
                String16::ctor_i8_ptr(t_2.p(), *Any.p());
                String16::op_ne(&raw const (*this).m_continueToLocationTargetCallFrames, t_2.live())
            } {
                unique_ptr_V8StackTraceImpl::op_assign(
                    &raw mut (*this).m_continueToLocationStack,
                    &mut rt::scoped(V8StackTraceImpl::capture(
                        this,
                        V8StackTraceImpl::kDefaultMaxCallStackSizeToCapture,
                    ))
                    .0,
                );
            }
            Self::continueProgram(this, targetContextGroupId, false);
            // TODO(kozyatinskiy): Return actual line and column number.
            DispatchResponse::Success(ret);
        } else {
            {
                rt::temp!(t_3, string);
                string::ctor_0(t_3.p(), c"Cannot continue to specified location".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_3.live());
            }
        }
    }

    pub unsafe fn restartFrame(this: *mut Self, targetContextGroupId: i32, callFrameOrdinal: i32) -> bool {
        (*this).m_targetContextGroupId = targetContextGroupId;
        PrepareRestartFrame((*this).m_isolate, callFrameOrdinal)
    }

    pub unsafe fn shouldContinueToCurrentLocation(this: *mut Self) -> bool {
        if {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), *Any.p());
            String16::op_eq(&raw const (*this).m_continueToLocationTargetCallFrames, t_1.live())
        } {
            return true;
        }
        let mut currentStack = V8StackTraceImpl::capture(this, V8StackTraceImpl::kDefaultMaxCallStackSizeToCapture);
        let _currentStack = rt::guard(&raw mut currentStack);
        if {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), *Current.p());
            String16::op_eq(&raw const (*this).m_continueToLocationTargetCallFrames, t_2.live())
        } {
            return V8StackTraceImpl::isEqualIgnoringTopFrame(
                (*this).m_continueToLocationStack.op_arrow(),
                currentStack.get(),
            );
        }
        true
    }

    pub unsafe fn clearContinueToLocation(this: *mut Self) {
        if (*this).m_continueToLocationBreakpointId == kNoBreakpointId {
            return;
        }
        RemoveBreakpoint((*this).m_isolate, (*this).m_continueToLocationBreakpointId);
        (*this).m_continueToLocationBreakpointId = kNoBreakpointId;
        {
            rt::temp!(t_1, String16);
            String16::ctor(t_1.p());
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                &raw mut (*this).m_continueToLocationTargetCallFrames,
                t_1.live(),
            )
        };
        unique_ptr_V8StackTraceImpl::reset(
            &raw mut (*this).m_continueToLocationStack,
            std::ptr::null_mut::<V8StackTraceImpl>(),
        );
    }

    pub unsafe fn handleProgramBreak(
        this: *mut Self,
        mut pausedContext: Local_Context,
        mut exception: Local_Value,
        breakpointIds: *const vector_i32,
        mut breakReasons: BreakReasons,
        mut exceptionType: ExceptionType,
        mut isUncaught: bool,
    ) {
        // Don't allow nested breaks.
        if Self::isPaused(this) {
            return;
        }
        let contextGroupId = V8InspectorImpl::contextGroupId_Local_Context((*this).m_inspector, pausedContext);
        if (*this).m_targetContextGroupId != 0 && contextGroupId != (*this).m_targetContextGroupId {
            PrepareStep((*this).m_isolate, StepOut, false);
            return;
        }
        if (*this).m_taskWithScheduledBreakPauseRequested || (*this).m_externalAsyncTaskPauseRequested {
            BreakReasons::Add(&raw mut breakReasons, break_reason::kAsyncStep);
        }
        if (*this).m_pauseOnNextCallRequested {
            BreakReasons::Add(&raw mut breakReasons, break_reason::kAgent);
        }
        (*this).m_targetContextGroupId = 0;
        (*this).m_pauseOnNextCallRequested = false;
        (*this).m_pauseOnAsyncCall = false;
        (*this).m_taskWithScheduledBreak = std::ptr::null_mut::<rt::c_void>();
        (*this).m_externalAsyncTaskPauseRequested = false;
        (*this).m_taskWithScheduledBreakPauseRequested = false;
        let isOOMBreak: bool = breakReasons.contains(break_reason::kOOM);
        let mut hasAgents: bool = false;
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_f6856(
                    t_1.p(),
                    V8Debugger_handleProgramBreak_Lambda_528 { isOOMBreak, hasAgents: &raw mut hasAgents },
                );
                t_1.live()
            });
        }
        if !hasAgents {
            return;
        }
        if vector_i32::size(breakpointIds) == 1
            && *vector_i32::op_index_const(breakpointIds, 0) == (*this).m_continueToLocationBreakpointId
        {
            let mut contextScope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut contextScope, pausedContext);
            let _contextScope = rt::guard(&raw mut contextScope);
            if !Self::shouldContinueToCurrentLocation(this) {
                return;
            }
        }
        Self::clearContinueToLocation(this);
        (*this).m_pausedContextGroupId = contextGroupId;
        // Breaks scheduled through an API interrupt (Debugger.pause, OOM) arrive
        // here with JavaScript execution disallowed. Like the pause message loop,
        // the paused and resumed notifications can reach an embedder channel that
        // runs JavaScript.
        let mut allow_script = rt::room!(Isolate_AllowJavascriptExecutionScope);
        Isolate_AllowJavascriptExecutionScope::ctor(&raw mut allow_script, (*this).m_isolate);
        let _allow_script = rt::guard(&raw mut allow_script);
        {
            rt::large_temp!(t_2, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_c1e3b(
                    t_2.p(),
                    V8Debugger_handleProgramBreak_Lambda_552 {
                        pausedContext: &raw mut pausedContext,
                        exception: &raw mut exception,
                        breakpointIds,
                        exceptionType: &raw mut exceptionType,
                        isUncaught: &raw mut isUncaught,
                        isOOMBreak,
                        breakReasons: &raw mut breakReasons,
                    },
                );
                t_2.live()
            });
        }
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, pausedContext);
            let _scope = rt::guard(&raw mut scope);
            {
                rt::large_temp!(t_3, __Cr_function_fn_313fc);
                V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                    __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_bd440(
                        t_3.p(),
                        V8Debugger_handleProgramBreak_Lambda_564 { _empty: 0 },
                    );
                    t_3.live()
                });
            }
            let this_4 = V8InspectorImpl::client((*this).m_inspector);
            ((**(this_4 as *const *const V8InspectorClient_vtable)).runMessageLoopOnPause)(this_4, contextGroupId);
            (*this).m_pausedContextGroupId = 0;
        }
        {
            rt::large_temp!(t_5, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_1da66(
                    t_5.p(),
                    V8Debugger_handleProgramBreak_Lambda_574 { _empty: 0 },
                );
                t_5.live()
            });
        }
        if isOOMBreak {
            if (*this).m_scheduledOOMBreak {
                Isolate::RestoreOriginalHeapLimit((*this).m_isolate);
            }
            (*this).m_scheduledOOMBreak = false;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_handleProgramBreak_Lambda_528 {
    pub isOOMBreak: bool,
    pub hasAgents: *mut bool,
}

impl V8Debugger_handleProgramBreak_Lambda_528 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::acceptsPause(V8InspectorSessionImpl::debuggerAgent(session), (*this).isOOMBreak) {
            *(*this).hasAgents = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_handleProgramBreak_Lambda_552 {
    pub pausedContext: *mut Local_Context,
    pub exception: *mut Local_Value,
    pub breakpointIds: *const vector_i32,
    pub exceptionType: *mut ExceptionType,
    pub isUncaught: *mut bool,
    pub isOOMBreak: bool,
    pub breakReasons: *mut BreakReasons,
}

impl V8Debugger_handleProgramBreak_Lambda_552 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::acceptsPause(V8InspectorSessionImpl::debuggerAgent(session), (*this).isOOMBreak) {
            V8DebuggerAgentImpl::didPause(
                V8InspectorSessionImpl::debuggerAgent(session),
                InspectedContext::contextId_Local_Context(*(*this).pausedContext),
                *(*this).exception,
                (*this).breakpointIds,
                *(*this).exceptionType,
                *(*this).isUncaught,
                *(*this).breakReasons,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_handleProgramBreak_Lambda_564 {
    pub _empty: u8,
}

impl V8Debugger_handleProgramBreak_Lambda_564 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !V8InspectorSessionImpl::heapProfilerAgent(session).is_null() {
            V8HeapProfilerAgentImpl::takePendingHeapSnapshots(V8InspectorSessionImpl::heapProfilerAgent(session));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_handleProgramBreak_Lambda_574 {
    pub _empty: u8,
}

impl V8Debugger_handleProgramBreak_Lambda_574 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::enabled(V8InspectorSessionImpl::debuggerAgent(session)) {
            V8DebuggerAgentImpl::clearBreakDetails(V8InspectorSessionImpl::debuggerAgent(session));
            V8DebuggerAgentImpl::didContinue(V8InspectorSessionImpl::debuggerAgent(session));
        }
    }
}

pub unsafe fn HeapLimitForDebugging(initial_heap_limit: usize) -> usize {
    let kDebugHeapSizeFactor: usize = 4;
    let max_limit: usize = usize::MAX / 4;
    max_limit.min(initial_heap_limit.wrapping_mul(kDebugHeapSizeFactor))
}

impl V8Debugger {
    pub unsafe fn nearHeapLimitCallback(
        data: *mut rt::c_void,
        current_heap_limit: usize,
        initial_heap_limit: usize,
    ) -> usize {
        let thisPtr = data as *mut Self;
        if (*thisPtr).m_scheduledOOMBreak {
            // nearHeapLimitCallback can arrive multiple times before the interrupt
            // fires.
            return HeapLimitForDebugging(initial_heap_limit);
        }
        (*thisPtr).m_originalHeapLimit = current_heap_limit;
        (*thisPtr).m_scheduledOOMBreak = true;
        let context = Isolate::GetEnteredOrMicrotaskContext((*thisPtr).m_isolate);
        (*thisPtr).m_targetContextGroupId = if context.base.base.IsEmpty() {
            0
        } else {
            V8InspectorImpl::contextGroupId_Local_Context((*thisPtr).m_inspector, context)
        };
        Isolate::RequestInterrupt(
            (*thisPtr).m_isolate,
            V8Debugger_nearHeapLimitCallback_Lambda::to_fn(&V8Debugger_nearHeapLimitCallback_Lambda { _empty: 0 }),
            std::ptr::null_mut::<rt::c_void>(),
        );
        HeapLimitForDebugging(initial_heap_limit)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_nearHeapLimitCallback_Lambda {
    pub _empty: u8,
}

impl V8Debugger_nearHeapLimitCallback_Lambda {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut Isolate, p2: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), isolate, p2);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Isolate, *mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, p2: *mut rt::c_void) {
        // There's a redundancy between setting `m_scheduledOOMBreak` and
        // passing the reason along in `BreakRightNow`. The
        // `m_scheduledOOMBreak` is used elsewhere, so we cannot remove it. And
        // for being explicit, we still pass the break reason along.
        let delivered = BreakRightNow(isolate, BreakReasons { bits_: 64 });
        // If the break was dropped (e.g. breaks disabled, ignore_events, or
        // stack overflow), clear m_scheduledOOMBreak so a future
        // near-heap-limit callback can schedule another break attempt.
        if !delivered {
            let inspector = GetInspector(isolate) as *mut V8InspectorImpl;
            if inspector.is_null() {
                return;
            }
            let debugger = V8InspectorImpl::debugger(inspector);
            if (*debugger).m_scheduledOOMBreak {
                // RestoreOriginalHeapLimit is a no-op in V8, so the limit stays
                // raised.
                Isolate::RestoreOriginalHeapLimit(isolate);
                (*debugger).m_scheduledOOMBreak = false;
            }
        }
    }
}

impl V8Debugger {
    pub unsafe fn ScriptCompiled(this: *mut Self, mut script: v8_Local_Script_dacc5, has_compile_error: bool) {
        if (*this).m_ignoreScriptParsedEventsCounter != 0 {
            return;
        }
        if !Isolate::InContext((*this).m_isolate) {
            return;
        }
        let contextId = InspectedContext::contextId_Local_Context(Isolate::GetCurrentContext((*this).m_isolate));
        if contextId == 0 {
            return;
        }
        let isolate = (*this).m_isolate;
        let client = V8InspectorImpl::client((*this).m_inspector);
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession(
                (*this).m_inspector,
                V8InspectorImpl::contextGroupId((*this).m_inspector, contextId),
                {
                    __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_ed747(
                        t_1.p(),
                        V8Debugger_ScriptCompiled_Lambda {
                            isolate,
                            script: &raw mut script,
                            has_compile_error,
                            contextId,
                            client,
                        },
                    );
                    t_1.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_ScriptCompiled_Lambda {
    pub isolate: *mut Isolate,
    pub script: *mut v8_Local_Script_dacc5,
    pub has_compile_error: bool,
    pub contextId: i32,
    pub client: *mut V8InspectorClient,
}

impl V8Debugger_ScriptCompiled_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        let agent = V8InspectorSessionImpl::debuggerAgent(session);
        if !V8DebuggerAgentImpl::enabled(agent) {
            return;
        }
        V8DebuggerAgentImpl::didParseSource(
            agent,
            make_unique_V8DebuggerScript_3ff3(
                (*this).isolate,
                *(*this).script,
                (*this).has_compile_error,
                (*this).contextId,
                agent,
                (*this).client,
            ),
        );
    }
}

impl V8Debugger {
    pub unsafe fn BreakOnInstrumentation(
        this: *mut Self,
        pausedContext: Local_Context,
        instrumentationId: i32,
    ) -> DebugDelegate_ActionAfterInstrumentation {
        // Don't allow nested breaks.
        if Self::isPaused(this) {
            return debug_delegate_action_after_instrumentation::kPauseIfBreakpointsHit;
        }
        let contextGroupId = V8InspectorImpl::contextGroupId_Local_Context((*this).m_inspector, pausedContext);
        let mut hasAgents: bool = false;
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_afa06(
                    t_1.p(),
                    V8Debugger_BreakOnInstrumentation_Lambda_670 { hasAgents: &raw mut hasAgents },
                );
                t_1.live()
            });
        }
        if !hasAgents {
            return debug_delegate_action_after_instrumentation::kPauseIfBreakpointsHit;
        }
        (*this).m_pausedContextGroupId = contextGroupId;
        (*this).m_instrumentationPause = true;
        {
            rt::large_temp!(t_2, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_c4b59(
                    t_2.p(),
                    V8Debugger_BreakOnInstrumentation_Lambda_680 { instrumentationId },
                );
                t_2.live()
            });
        }
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, pausedContext);
            let _scope = rt::guard(&raw mut scope);
            let this_3 = V8InspectorImpl::client((*this).m_inspector);
            ((**(this_3 as *const *const V8InspectorClient_vtable)).runMessageLoopOnInstrumentationPause)(
                this_3,
                contextGroupId,
            );
        }
        let requestedPauseAfterInstrumentation = (*this).m_requestedPauseAfterInstrumentation;
        (*this).m_requestedPauseAfterInstrumentation = false;
        (*this).m_pausedContextGroupId = 0;
        (*this).m_instrumentationPause = false;
        hasAgents = false;
        {
            rt::large_temp!(t_4, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_8d546(
                    t_4.p(),
                    V8Debugger_BreakOnInstrumentation_Lambda_699 { hasAgents: &raw mut hasAgents },
                );
                t_4.live()
            });
        }
        if !hasAgents {
            debug_delegate_action_after_instrumentation::kContinue
        } else if requestedPauseAfterInstrumentation {
            debug_delegate_action_after_instrumentation::kPause
        } else {
            debug_delegate_action_after_instrumentation::kPauseIfBreakpointsHit
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_BreakOnInstrumentation_Lambda_670 {
    pub hasAgents: *mut bool,
}

impl V8Debugger_BreakOnInstrumentation_Lambda_670 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::acceptsPause(V8InspectorSessionImpl::debuggerAgent(session), false) {
            *(*this).hasAgents = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_BreakOnInstrumentation_Lambda_680 {
    pub instrumentationId: i32,
}

impl V8Debugger_BreakOnInstrumentation_Lambda_680 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::acceptsPause(V8InspectorSessionImpl::debuggerAgent(session), false) {
            V8DebuggerAgentImpl::didPauseOnInstrumentation(
                V8InspectorSessionImpl::debuggerAgent(session),
                (*this).instrumentationId,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_BreakOnInstrumentation_Lambda_699 {
    pub hasAgents: *mut bool,
}

impl V8Debugger_BreakOnInstrumentation_Lambda_699 {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8DebuggerAgentImpl::enabled(V8InspectorSessionImpl::debuggerAgent(session)) {
            V8DebuggerAgentImpl::didContinue(V8InspectorSessionImpl::debuggerAgent(session));
        }
        if V8DebuggerAgentImpl::acceptsPause(V8InspectorSessionImpl::debuggerAgent(session), false) {
            *(*this).hasAgents = true;
        }
    }
}

impl V8Debugger {
    pub unsafe fn BreakProgramRequested(
        this: *mut Self,
        pausedContext: Local_Context,
        break_points_hit: *const vector_i32,
        reasons: BreakReasons,
    ) {
        Self::handleProgramBreak(this, pausedContext, Local_Value::new(), break_points_hit, reasons, kException, false);
    }

    pub unsafe fn ExceptionThrown(
        this: *mut Self,
        pausedContext: Local_Context,
        exception: Local_Value,
        promise: Local_Value,
        isUncaught: bool,
        exceptionType: ExceptionType,
    ) {
        let mut break_points_hit = vector_i32::new();
        let _break_points_hit = rt::guard(&raw mut break_points_hit);
        Self::handleProgramBreak(
            this,
            pausedContext,
            exception,
            &raw const break_points_hit,
            BreakReasons { bits_: 8 },
            exceptionType,
            isUncaught,
        );
    }

    pub unsafe fn IsFunctionBlackboxed(
        this: *mut Self,
        script: v8_Local_Script_dacc5,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId == 0 {
            return false;
        }
        let mut hasAgents: bool = false;
        let mut allBlackboxed: bool = true;
        let mut scriptId = rt::room!(String16);
        String16::fromInteger(&raw mut scriptId, Script::Id(v8_Local_Script_dacc5::op_arrow(&raw const script)));
        let _scriptId = rt::guard(&raw mut scriptId);
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_4ab85(
                    t_1.p(),
                    V8Debugger_IsFunctionBlackboxed_Lambda {
                        hasAgents: &raw mut hasAgents,
                        allBlackboxed: &raw mut allBlackboxed,
                        scriptId: &raw mut scriptId,
                        start,
                        end,
                    },
                );
                t_1.live()
            });
        }
        hasAgents && allBlackboxed
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_IsFunctionBlackboxed_Lambda {
    pub hasAgents: *mut bool,
    pub allBlackboxed: *mut bool,
    pub scriptId: *mut String16,
    pub start: *const Location,
    pub end: *const Location,
}

impl V8Debugger_IsFunctionBlackboxed_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        let agent = V8InspectorSessionImpl::debuggerAgent(session);
        if !V8DebuggerAgentImpl::enabled(agent) {
            return;
        }
        *(*this).hasAgents = true;
        *(*this).allBlackboxed &=
            V8DebuggerAgentImpl::isFunctionBlackboxed(agent, (*this).scriptId, (*this).start, (*this).end);
    }
}

impl V8Debugger {
    pub unsafe fn ShouldBeSkipped(this: *mut Self, script: v8_Local_Script_dacc5, line: i32, column: i32) -> bool {
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId == 0 {
            return false;
        }
        let mut hasAgents: bool = false;
        let mut allShouldBeSkipped: bool = true;
        let mut scriptId = rt::room!(String16);
        String16::fromInteger(&raw mut scriptId, Script::Id(v8_Local_Script_dacc5::op_arrow(&raw const script)));
        let _scriptId = rt::guard(&raw mut scriptId);
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_2053c(
                    t_1.p(),
                    V8Debugger_ShouldBeSkipped_Lambda {
                        hasAgents: &raw mut hasAgents,
                        allShouldBeSkipped: &raw mut allShouldBeSkipped,
                        scriptId: &raw mut scriptId,
                        line,
                        column,
                    },
                );
                t_1.live()
            });
        }
        hasAgents && allShouldBeSkipped
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_ShouldBeSkipped_Lambda {
    pub hasAgents: *mut bool,
    pub allShouldBeSkipped: *mut bool,
    pub scriptId: *mut String16,
    pub line: i32,
    pub column: i32,
}

impl V8Debugger_ShouldBeSkipped_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        let agent = V8InspectorSessionImpl::debuggerAgent(session);
        if !V8DebuggerAgentImpl::enabled(agent) {
            return;
        }
        *(*this).hasAgents = true;
        let skip = V8DebuggerAgentImpl::shouldBeSkipped(agent, (*this).scriptId, (*this).line, (*this).column);
        *(*this).allShouldBeSkipped &= skip;
    }
}

impl V8Debugger {
    pub unsafe fn ShouldEnterFunction(
        this: *mut Self,
        script: v8_Local_Script_dacc5,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId == 0 {
            return false;
        }
        let mut shouldEnter: bool = false;
        let mut scriptId = rt::room!(String16);
        String16::fromInteger(&raw mut scriptId, Script::Id(v8_Local_Script_dacc5::op_arrow(&raw const script)));
        let _scriptId = rt::guard(&raw mut scriptId);
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_02704(
                    t_1.p(),
                    V8Debugger_ShouldEnterFunction_Lambda {
                        shouldEnter: &raw mut shouldEnter,
                        scriptId: &raw mut scriptId,
                        start,
                        end,
                    },
                );
                t_1.live()
            });
        }
        shouldEnter
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_ShouldEnterFunction_Lambda {
    pub shouldEnter: *mut bool,
    pub scriptId: *mut String16,
    pub start: *const Location,
    pub end: *const Location,
}

impl V8Debugger_ShouldEnterFunction_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        let agent = V8InspectorSessionImpl::debuggerAgent(session);
        if !V8DebuggerAgentImpl::enabled(agent) {
            return;
        }
        *(*this).shouldEnter |=
            V8DebuggerAgentImpl::shouldEnterFunction(agent, (*this).scriptId, (*this).start, (*this).end);
    }
}

impl V8Debugger {
    pub unsafe fn BreakpointConditionEvaluated(
        this: *mut Self,
        context: Local_Context,
        breakpoint_id: i32,
        exception_thrown: bool,
        exception: Local_Value,
    ) {
        if !exception_thrown || exception.base.base.IsEmpty() {
            return;
        }
        let message = CreateMessageFromException(Self::isolate(this), exception);
        let origin = Message::GetScriptOrigin(Local_Message::op_arrow(&raw const message));
        let mut url = rt::room!(String16);
        String16::ctor(&raw mut url);
        let _url = rt::guard(&raw mut url);
        if Value::IsString(Local_Value::op_arrow(&ScriptOrigin::ResourceName(&raw const origin))) {
            {
                rt::temp!(t_1, String16);
                toProtocolString(
                    t_1.p(),
                    Self::isolate(this),
                    ScriptOrigin::ResourceName(&raw const origin).As_String_(),
                );
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut url, t_1.live())
            };
        }
        // The message text is prepended to the exception text itself so we don't
        // need to get it from the v8::Message.
        let messageText = StringView::new();
        let detailedMessage = StringView::new();
        V8InspectorImpl::exceptionThrown(
            (*this).m_inspector,
            context,
            messageText,
            exception,
            detailedMessage,
            toStringView(&raw const url),
            Message::GetLineNumber(Local_Message::op_arrow(&raw const message), context).FromMaybe(&0) as u32,
            Message::GetStartColumn(Local_Message::op_arrow(&raw const message)).wrapping_add(1) as u32,
            unique_ptr_V8StackTrace::new_V8StackTraceImpl_7ff3(
                &mut rt::scoped(Self::createStackTrace(
                    this,
                    Message::GetStackTrace(Local_Message::op_arrow(&raw const message)),
                ))
                .0,
            ),
            ScriptOrigin::ScriptId(&raw const origin),
        );
    }

    pub unsafe fn AsyncEventOccurred(
        this: *mut Self,
        type_: DebugAsyncActionType,
        id: i32,
        isBlackboxed: bool,
        skipFrameCount: i32,
    ) {
        let kDontSkipFrames: i32 = 0;
        // Async task events from Promises are given misaligned pointers to prevent
        // from overlapping with other Blink task identifiers.
        let task = id.wrapping_mul(2).wrapping_add(1) as usize as *mut rt::c_void;
        match type_ {
            kDebugPromiseThen => {
                {
                    rt::temp!(t_1, String16);
                    String16::ctor_i8_ptr(t_1.p(), c"Promise.then".as_ptr());
                    Self::asyncTaskScheduledForStack(this, &toStringView(t_1.live()), task, false, kDontSkipFrames);
                }
                if !isBlackboxed {
                    Self::asyncTaskCandidateForStepping(this, task);
                }
            }
            kDebugPromiseCatch => {
                {
                    rt::temp!(t_2, String16);
                    String16::ctor_i8_ptr(t_2.p(), c"Promise.catch".as_ptr());
                    Self::asyncTaskScheduledForStack(this, &toStringView(t_2.live()), task, false, kDontSkipFrames);
                }
                if !isBlackboxed {
                    Self::asyncTaskCandidateForStepping(this, task);
                }
            }
            kDebugPromiseFinally => {
                {
                    rt::temp!(t_3, String16);
                    String16::ctor_i8_ptr(t_3.p(), c"Promise.finally".as_ptr());
                    Self::asyncTaskScheduledForStack(this, &toStringView(t_3.live()), task, false, kDontSkipFrames);
                }
                if !isBlackboxed {
                    Self::asyncTaskCandidateForStepping(this, task);
                }
            }
            kDebugWillHandle => {
                Self::asyncTaskStartedForStack(this, task);
                Self::asyncTaskStartedForStepping(this, task);
            }
            kDebugDidHandle => {
                Self::asyncTaskFinishedForStack(this, task);
                Self::asyncTaskFinishedForStepping(this, task);
            }
            kDebugAwait => {
                rt::temp!(t_4, String16);
                String16::ctor_i8_ptr(t_4.p(), c"await".as_ptr());
                Self::asyncTaskScheduledForStack(this, &toStringView(t_4.live()), task, false, skipFrameCount);
            }
            kDebugStackTraceCaptured => {
                Self::asyncStackTraceCaptured(this, id);
            }
            _ => {}
        }
    }

    pub unsafe fn currentAsyncParent(this: *mut Self) -> shared_ptr_AsyncStackTrace {
        if vector_shared_ptr_AsyncStackTrace::empty(&raw const (*this).m_currentAsyncParent) {
            shared_ptr_AsyncStackTrace::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        } else {
            shared_ptr_AsyncStackTrace::__Cr_new_shared_ptr_AsyncStackTrace_ref_93f5e(
                *vector_shared_ptr_AsyncStackTrace::back(&raw mut (*this).m_currentAsyncParent),
            )
        }
    }

    pub unsafe fn currentExternalParent(this: *mut Self) -> V8StackTraceId {
        if vector_V8StackTraceId::empty(&raw const (*this).m_currentExternalParent) {
            let mut v_1 = rt::room!(V8StackTraceId);
            V8StackTraceId::ctor(&raw mut v_1);
            v_1
        } else {
            *vector_V8StackTraceId::back(&raw mut (*this).m_currentExternalParent)
        }
    }

    pub unsafe fn getTargetScopes(
        this: *mut Self,
        context: Local_Context,
        value: Local_Value,
        kind: V8Debugger_ScopeTargetKind,
    ) -> MaybeLocal_Value {
        let mut iterator = unique_ptr_ScopeIterator::new_default_delete_ScopeIterator_0();
        let _iterator = rt::guard(&raw mut iterator);
        let mut generator_function = Local_Function::new();
        match kind {
            Self::FUNCTION => {
                unique_ptr_ScopeIterator::op_assign(
                    &raw mut iterator,
                    &mut rt::scoped(ScopeIterator::CreateForFunction((*this).m_isolate, value.As_Function())).0,
                );
            }
            Self::GENERATOR => {
                let generatorObject = GeneratorObject::Cast(value);
                if !GeneratorObject::IsSuspended(Local_GeneratorObject::op_arrow(&raw const generatorObject)) {
                    return MaybeLocal_Value::new();
                }
                generator_function =
                    GeneratorObject::Function(Local_GeneratorObject::op_arrow(&raw const generatorObject));
                unique_ptr_ScopeIterator::op_assign(
                    &raw mut iterator,
                    &mut rt::scoped(ScopeIterator::CreateForGeneratorObject((*this).m_isolate, value.As_Object())).0,
                );
            }
            _ => {}
        }
        if !iterator.to_bool() {
            return MaybeLocal_Value::new();
        }
        let result = Array::New((*this).m_isolate, 0);
        if !Object::SetPrototype(
            Local_Array::op_arrow(&raw const result) as *mut Object,
            context,
            Local_Value::new_Primitive(Null((*this).m_isolate)),
        )
        .FromMaybe(&false)
        {
            return MaybeLocal_Value::new();
        }
        // [[Scopes]] reflects the runtime context chain: For generators, list the
        // generator's own scopes up to its function scope, then continue with the
        // closure's context chain like for functions (instead of the lexical outer
        // scopes). Empty scopes are omitted, except for a generator's own scope.
        let advance = V8Debugger_getTargetScopes_Lambda {
            generator_function: &raw mut generator_function,
            iterator: &raw mut iterator,
            this_: this,
        };
        while iterator.to_bool()
            && !{
                let this_1 = iterator.op_arrow();
                ((**(this_1 as *const *const ScopeIterator_vtable)).Done)(this_1)
            }
        {
            'next: {
                let this_2 = iterator.op_arrow();
                if ((**(this_2 as *const *const ScopeIterator_vtable)).GetType)(this_2) as i32
                    != ScopeIterator::ScopeTypeLocal as i32
                    && {
                        let this_3 = iterator.op_arrow();
                        ((**(this_3 as *const *const ScopeIterator_vtable)).GetVariableInfo)(this_3)
                    } == scope_iterator_variable_info::kEmpty
                {
                    break 'next;
                }
                let scope = Object::New((*this).m_isolate);
                if !Self::addInternalObject(this, context, scope, v8_internal_value_type::kScope) {
                    return MaybeLocal_Value::new();
                }
                let mut nameSuffix = rt::room!(String16);
                toProtocolStringWithTypeCheck(&raw mut nameSuffix, (*this).m_isolate, {
                    let this_4 = iterator.op_arrow();
                    ((**(this_4 as *const *const ScopeIterator_vtable)).GetFunctionDebugName)(this_4)
                });
                let _nameSuffix = rt::guard(&raw mut nameSuffix);
                let mut description = rt::room!(String16);
                String16::ctor(&raw mut description);
                let _description = rt::guard(&raw mut description);
                if String16::length(&raw const nameSuffix) != 0 {
                    {
                        rt::temp!(t_6, String16);
                        rt::temp!(t_7, String16);
                        rt::temp!(t_5, String16);
                        String16::op_add(
                            t_5.p(),
                            {
                                op_add(t_6.p(), c" (".as_ptr(), &raw const nameSuffix);
                                t_6.live()
                            },
                            {
                                String16::ctor_i8_ptr(t_7.p(), c")".as_ptr());
                                t_7.live()
                            },
                        );
                        String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut nameSuffix, t_5.live())
                    };
                }
                let this_8 = iterator.op_arrow();
                match ((**(this_8 as *const *const ScopeIterator_vtable)).GetType)(this_8) {
                    ScopeIterator::ScopeTypeGlobal => {
                        {
                            rt::temp!(t_9, String16);
                            op_add(t_9.p(), c"Global".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_9.live())
                        };
                    }
                    ScopeIterator::ScopeTypeLocal => {
                        {
                            rt::temp!(t_10, String16);
                            op_add(t_10.p(), c"Local".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_10.live())
                        };
                    }
                    ScopeIterator::ScopeTypeWith => {
                        {
                            rt::temp!(t_11, String16);
                            op_add(t_11.p(), c"With Block".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_11.live())
                        };
                    }
                    ScopeIterator::ScopeTypeClosure => {
                        {
                            rt::temp!(t_12, String16);
                            op_add(t_12.p(), c"Closure".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_12.live())
                        };
                    }
                    ScopeIterator::ScopeTypeCatch => {
                        {
                            rt::temp!(t_13, String16);
                            op_add(t_13.p(), c"Catch".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_13.live())
                        };
                    }
                    ScopeIterator::ScopeTypeBlock => {
                        {
                            rt::temp!(t_14, String16);
                            op_add(t_14.p(), c"Block".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_14.live())
                        };
                    }
                    ScopeIterator::ScopeTypeScript => {
                        {
                            rt::temp!(t_15, String16);
                            op_add(t_15.p(), c"Script".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_15.live())
                        };
                    }
                    ScopeIterator::ScopeTypeEval => {
                        {
                            rt::temp!(t_16, String16);
                            op_add(t_16.p(), c"Eval".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_16.live())
                        };
                    }
                    ScopeIterator::ScopeTypeModule => {
                        {
                            rt::temp!(t_17, String16);
                            op_add(t_17.p(), c"Module".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_17.live())
                        };
                    }
                    ScopeIterator::ScopeTypeWasmExpressionStack => {
                        {
                            rt::temp!(t_18, String16);
                            op_add(t_18.p(), c"Wasm Expression Stack".as_ptr(), &raw const nameSuffix);
                            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut description, t_18.live())
                        };
                    }
                    _ => {}
                }
                let this_19 = iterator.op_arrow();
                let object: Local_Object = ((**(this_19 as *const *const ScopeIterator_vtable)).GetObject)(this_19);
                createDataProperty_Local_Object(
                    context,
                    scope,
                    Local_Name::new_String_(toV8StringInternalized((*this).m_isolate, c"description".as_ptr())),
                    Local_Value::new_String_(toV8String((*this).m_isolate, &raw const description)),
                );
                createDataProperty_Local_Object(
                    context,
                    scope,
                    Local_Name::new_String_(toV8StringInternalized((*this).m_isolate, c"object".as_ptr())),
                    Local_Value::new_Object(object),
                );
                createDataProperty(
                    context,
                    result,
                    Array::Length(Local_Array::op_arrow(&raw const result)) as i32,
                    Local_Value::new_Object(scope),
                );
            }
            V8Debugger_getTargetScopes_Lambda::call(&raw const advance);
        }
        if !Self::addInternalObject(this, context, Local_Object::new_Array(result), v8_internal_value_type::kScopeList)
        {
            return MaybeLocal_Value::new();
        }
        MaybeLocal_Value::new_Array(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_getTargetScopes_Lambda {
    pub generator_function: *mut Local_Function,
    pub iterator: *mut unique_ptr_ScopeIterator,
    pub this_: *mut V8Debugger,
}

impl V8Debugger_getTargetScopes_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !(*(*this).generator_function).base.base.IsEmpty() && {
            let this_1 = (*(*this).iterator).op_arrow();
            ((**(this_1 as *const *const ScopeIterator_vtable)).GetType)(this_1)
        } as i32
            == ScopeIterator::ScopeTypeLocal as i32
        {
            unique_ptr_ScopeIterator::op_assign(
                (*this).iterator,
                &mut rt::scoped(ScopeIterator::CreateForFunction(
                    (*(*this).this_).m_isolate,
                    *(*this).generator_function,
                ))
                .0,
            );
            IndirectHandleBase::Clear(&raw mut (*(*this).generator_function).base.base);
        } else {
            let this_2 = (*(*this).iterator).op_arrow();
            ((**(this_2 as *const *const ScopeIterator_vtable)).Advance)(this_2);
        }
    }
}

impl V8Debugger {
    pub unsafe fn functionScopes(
        this: *mut Self,
        context: Local_Context,
        function: Local_Function,
    ) -> MaybeLocal_Value {
        Self::getTargetScopes(this, context, Local_Value::new_Function(function), Self::FUNCTION)
    }

    pub unsafe fn generatorScopes(this: *mut Self, context: Local_Context, generator: Local_Value) -> MaybeLocal_Value {
        Self::getTargetScopes(this, context, generator, Self::GENERATOR)
    }

    pub unsafe fn collectionsEntries(
        this: *mut Self,
        context: Local_Context,
        collection: Local_Value,
    ) -> MaybeLocal_Array {
        let isolate = Isolate::GetCurrent();
        let mut entries = Local_Array::new();
        let mut isKeyValue: bool = false;
        if !Value::IsObject(Local_Value::op_arrow(&raw const collection))
            || !MaybeLocal_Array::ToLocal_Array(
                &Object::PreviewEntries(Local_Object::op_arrow(&collection.As_Object()), &raw mut isKeyValue),
                &raw mut entries,
            )
        {
            return MaybeLocal_Array::new();
        }
        let wrappedEntries = Array::New(isolate, 0);
        rt::check!(
            !isKeyValue || Array::Length(Local_Array::op_arrow(&raw const wrappedEntries)) % 2 == 0,
            V8_Fatal,
            c"!isKeyValue || wrappedEntries->Length() % 2 == 0"
        );
        if !Object::SetPrototype(
            Local_Array::op_arrow(&raw const wrappedEntries) as *mut Object,
            context,
            Local_Value::new_Primitive(Null(isolate)),
        )
        .FromMaybe(&false)
        {
            return MaybeLocal_Array::new();
        }
        let mut i: u32 = 0;
        while i < Array::Length(Local_Array::op_arrow(&raw const entries)) {
            'next: {
                let mut item = Local_Value::new();
                if !MaybeLocal_Value::ToLocal_Value(
                    &Object::Get(Local_Array::op_arrow(&raw const entries) as *mut Object, context, i),
                    &raw mut item,
                ) {
                    break 'next;
                }
                let mut value = Local_Value::new();
                if isKeyValue
                    && !MaybeLocal_Value::ToLocal_Value(
                        &Object::Get(
                            Local_Array::op_arrow(&raw const entries) as *mut Object,
                            context,
                            i.wrapping_add(1),
                        ),
                        &raw mut value,
                    )
                {
                    break 'next;
                }
                let wrapper = Object::New(isolate);
                if !Object::SetPrototype(
                    Local_Object::op_arrow(&raw const wrapper),
                    context,
                    Local_Value::new_Primitive(Null(isolate)),
                )
                .FromMaybe(&false)
                {
                    break 'next;
                }
                createDataProperty_Local_Object(
                    context,
                    wrapper,
                    Local_Name::new_String_(toV8StringInternalized(
                        isolate,
                        if isKeyValue { c"key".as_ptr() } else { c"value".as_ptr() },
                    )),
                    item,
                );
                if isKeyValue {
                    createDataProperty_Local_Object(
                        context,
                        wrapper,
                        Local_Name::new_String_(toV8StringInternalized(isolate, c"value".as_ptr())),
                        value,
                    );
                }
                if !Self::addInternalObject(this, context, wrapper, v8_internal_value_type::kEntry) {
                    break 'next;
                }
                createDataProperty(
                    context,
                    wrappedEntries,
                    Array::Length(Local_Array::op_arrow(&raw const wrappedEntries)) as i32,
                    Local_Value::new_Object(wrapper),
                );
            }
            i = i.wrapping_add(if isKeyValue { 2i32 } else { 1i32 } as u32);
        }
        MaybeLocal_Array::new_Array(wrappedEntries)
    }

    pub unsafe fn privateMethods(this: *mut Self, context: Local_Context, receiver: Local_Value) -> MaybeLocal_Array {
        if !Value::IsObject(Local_Value::op_arrow(&raw const receiver)) {
            return MaybeLocal_Array::new();
        }
        let isolate = Isolate::GetCurrent();
        let mut names = LocalVector_Value::new(isolate);
        let _names = rt::guard(&raw mut names);
        let mut values = LocalVector_Value::new(isolate);
        let _values = rt::guard(&raw mut values);
        let filter: i32 = private_member_filter::kPrivateMethods;
        if !GetPrivateMembers(context, receiver.As_Object(), filter, &raw mut names, &raw mut values)
            || LocalVector_Value::empty(&raw const names)
        {
            return MaybeLocal_Array::new();
        }
        let result = Array::New(isolate, 0);
        if !Object::SetPrototype(
            Local_Array::op_arrow(&raw const result) as *mut Object,
            context,
            Local_Value::new_Primitive(Null(isolate)),
        )
        .FromMaybe(&false)
        {
            return MaybeLocal_Array::new();
        }
        let mut i: u32 = 0;
        while (i as usize) < LocalVector_Value::size(&raw const names) {
            'next: {
                let name = *LocalVector_Value::op_index(&raw mut names, i as usize);
                let value = *LocalVector_Value::op_index(&raw mut values, i as usize);
                let wrapper = Object::New(isolate);
                if !Object::SetPrototype(
                    Local_Object::op_arrow(&raw const wrapper),
                    context,
                    Local_Value::new_Primitive(Null(isolate)),
                )
                .FromMaybe(&false)
                {
                    break 'next;
                }
                createDataProperty_Local_Object(
                    context,
                    wrapper,
                    Local_Name::new_String_(toV8StringInternalized(isolate, c"name".as_ptr())),
                    name,
                );
                createDataProperty_Local_Object(
                    context,
                    wrapper,
                    Local_Name::new_String_(toV8StringInternalized(isolate, c"value".as_ptr())),
                    value,
                );
                if !Self::addInternalObject(this, context, wrapper, v8_internal_value_type::kPrivateMethod) {
                    break 'next;
                }
                createDataProperty(
                    context,
                    result,
                    Array::Length(Local_Array::op_arrow(&raw const result)) as i32,
                    Local_Value::new_Object(wrapper),
                );
            }
            i = i.wrapping_add(1);
        }
        if !Self::addInternalObject(
            this,
            context,
            Local_Object::new_Array(result),
            v8_internal_value_type::kPrivateMethodList,
        ) {
            return MaybeLocal_Array::new();
        }
        MaybeLocal_Array::new_Array(result)
    }

    pub unsafe fn internalProperties(this: *mut Self, context: Local_Context, value: Local_Value) -> MaybeLocal_Array {
        let mut properties = Local_Array::new();
        if !MaybeLocal_Array::ToLocal_Array(&GetInternalProperties((*this).m_isolate, value), &raw mut properties) {
            return MaybeLocal_Array::new();
        }
        let mut entries = Local_Array::new();
        if MaybeLocal_Array::ToLocal_Array(&Self::collectionsEntries(this, context, value), &raw mut entries) {
            createDataProperty(
                context,
                properties,
                Array::Length(Local_Array::op_arrow(&raw const properties)) as i32,
                Local_Value::new_String_(toV8StringInternalized((*this).m_isolate, c"[[Entries]]".as_ptr())),
            );
            createDataProperty(
                context,
                properties,
                Array::Length(Local_Array::op_arrow(&raw const properties)) as i32,
                Local_Value::new_Array(entries),
            );
        }
        if Value::IsGeneratorObject(Local_Value::op_arrow(&raw const value)) {
            let mut scopes = Local_Value::new();
            if MaybeLocal_Value::ToLocal_Value(&Self::generatorScopes(this, context, value), &raw mut scopes) {
                createDataProperty(
                    context,
                    properties,
                    Array::Length(Local_Array::op_arrow(&raw const properties)) as i32,
                    Local_Value::new_String_(toV8StringInternalized((*this).m_isolate, c"[[Scopes]]".as_ptr())),
                );
                createDataProperty(
                    context,
                    properties,
                    Array::Length(Local_Array::op_arrow(&raw const properties)) as i32,
                    scopes,
                );
            }
        }
        if Value::IsFunction(Local_Value::op_arrow(&raw const value)) {
            let function: Local_Function = value.As_Function();
            let mut scopes = Local_Value::new();
            if MaybeLocal_Value::ToLocal_Value(&Self::functionScopes(this, context, function), &raw mut scopes) {
                createDataProperty(
                    context,
                    properties,
                    Array::Length(Local_Array::op_arrow(&raw const properties)) as i32,
                    Local_Value::new_String_(toV8StringInternalized((*this).m_isolate, c"[[Scopes]]".as_ptr())),
                );
                createDataProperty(
                    context,
                    properties,
                    Array::Length(Local_Array::op_arrow(&raw const properties)) as i32,
                    scopes,
                );
            }
        }
        let mut private_methods = Local_Array::new();
        if MaybeLocal_Array::ToLocal_Array(&Self::privateMethods(this, context, value), &raw mut private_methods) {
            createDataProperty(
                context,
                properties,
                Array::Length(Local_Array::op_arrow(&raw const properties)) as i32,
                Local_Value::new_String_(toV8StringInternalized((*this).m_isolate, c"[[PrivateMethods]]".as_ptr())),
            );
            createDataProperty(
                context,
                properties,
                Array::Length(Local_Array::op_arrow(&raw const properties)) as i32,
                Local_Value::new_Array(private_methods),
            );
        }
        MaybeLocal_Array::new_Array(properties)
    }

    pub unsafe fn queryObjects(this: *mut Self, context: Local_Context, prototype: Local_Object) -> Local_Array {
        let isolate = Isolate::GetCurrent();
        let mut v8_objects = vector_Global_Object::new();
        let _v8_objects = rt::guard(&raw mut v8_objects);
        let mut predicate = MatchPrototypePredicate::new((*this).m_inspector, context, prototype);
        HeapProfiler::QueryObjects(
            Isolate::GetHeapProfiler(isolate),
            context,
            &raw mut predicate as *mut QueryObjectPredicate,
            &raw mut v8_objects,
        );
        let mut microtasksScope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(&raw mut microtasksScope);
        let resultArray = Array::New(
            V8InspectorImpl::isolate((*this).m_inspector),
            vector_Global_Object::size(&raw const v8_objects) as i32,
        );
        let mut i: usize = 0;
        while i < vector_Global_Object::size(&raw const v8_objects) {
            createDataProperty(
                context,
                resultArray,
                i as i32,
                Local_Value::new_Object(PersistentBase_Object::Get(
                    vector_Global_Object::op_index(&raw mut v8_objects, i) as *const PersistentBase_Object,
                    isolate,
                )),
            );
            i = i.wrapping_add(1);
        }
        resultArray
    }

    pub unsafe fn createStackTrace(this: *mut Self, v8StackTrace: Local_StackTrace) -> unique_ptr_V8StackTraceImpl {
        V8StackTraceImpl::create(this, v8StackTrace, V8StackTraceImpl::kDefaultMaxCallStackSizeToCapture)
    }

    pub unsafe fn setAsyncCallStackDepth(this: *mut Self, agent: *mut V8DebuggerAgentImpl, depth: i32) {
        if depth <= 0 {
            unordered_map_V8DebuggerAgentImpl_ptr_i32::erase(
                &raw mut (*this).m_maxAsyncCallStackDepthMap,
                &raw const agent,
            );
        } else {
            *unordered_map_V8DebuggerAgentImpl_ptr_i32::op_index(
                &raw mut (*this).m_maxAsyncCallStackDepthMap,
                &raw const agent,
            ) = depth;
        }
        let mut maxAsyncCallStackDepth: i32 = 0;
        let mut begin_1 =
            unordered_map_V8DebuggerAgentImpl_ptr_i32::begin(&raw mut (*this).m_maxAsyncCallStackDepthMap);
        let end_1 = unordered_map_V8DebuggerAgentImpl_ptr_i32::end(&raw mut (*this).m_maxAsyncCallStackDepthMap);
        while !op_eq___hash_map_iterator_544d_ref(begin_1, end_1) {
            let pair: *const pair_a4c2 = begin_1.op_deref();
            if (*pair).second > maxAsyncCallStackDepth {
                maxAsyncCallStackDepth = (*pair).second;
            }
            __hash_map_iterator_544d::op_inc(&raw mut begin_1);
        }
        if (*this).m_maxAsyncCallStackDepth == maxAsyncCallStackDepth {
            return;
        }
        // TODO(dgozman): ideally, this should be per context group.
        (*this).m_maxAsyncCallStackDepth = maxAsyncCallStackDepth;
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_1 as *const *const V8InspectorClient_vtable)).maxAsyncCallStackDepthChanged)(
            this_1,
            (*this).m_maxAsyncCallStackDepth,
        );
        if maxAsyncCallStackDepth == 0 {
            Self::allAsyncTasksCanceled(this);
        }
        SetAsyncEventDelegate((*this).m_isolate, {
            let p_ = if maxAsyncCallStackDepth != 0 { this } else { std::ptr::null_mut::<Self>() };
            if p_.is_null() {
                std::ptr::null_mut::<AsyncEventDelegate>()
            } else {
                &raw mut (*p_).base_AsyncEventDelegate
            }
        });
    }

    pub unsafe fn setMaxCallStackSizeToCapture(this: *mut Self, agent: *mut V8RuntimeAgentImpl, size: i32) {
        if size < 0 {
            unordered_map_V8RuntimeAgentImpl_ptr_i32::erase(
                &raw mut (*this).m_maxCallStackSizeToCaptureMap,
                &raw const agent,
            );
        } else {
            *unordered_map_V8RuntimeAgentImpl_ptr_i32::op_index(
                &raw mut (*this).m_maxCallStackSizeToCaptureMap,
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
        if unordered_map_V8RuntimeAgentImpl_ptr_i32::empty(&raw const (*this).m_maxCallStackSizeToCaptureMap) {
            (*this).m_maxCallStackSizeToCapture = V8StackTraceImpl::kDefaultMaxCallStackSizeToCapture;
            Isolate::SetCaptureStackTraceForUncaughtExceptions((*this).m_isolate, false, 10, StackTrace::kOverview);
        } else {
            (*this).m_maxCallStackSizeToCapture = 0;
            let mut begin_1 =
                unordered_map_V8RuntimeAgentImpl_ptr_i32::begin(&raw mut (*this).m_maxCallStackSizeToCaptureMap);
            let end_1 = unordered_map_V8RuntimeAgentImpl_ptr_i32::end(&raw mut (*this).m_maxCallStackSizeToCaptureMap);
            while !op_eq___hash_map_iterator_fc4e_ref(begin_1, end_1) {
                let pair: *const pair_const_V8RuntimeAgentImpl_ptr_i32 = begin_1.op_deref();
                if (*this).m_maxCallStackSizeToCapture < (*pair).second {
                    (*this).m_maxCallStackSizeToCapture = (*pair).second;
                }
                __hash_map_iterator_fc4e::op_inc(&raw mut begin_1);
            }
            Isolate::SetCaptureStackTraceForUncaughtExceptions(
                (*this).m_isolate,
                (*this).m_maxCallStackSizeToCapture > 0,
                (*this).m_maxCallStackSizeToCapture,
                StackTrace::kOverview,
            );
        }
    }

    pub unsafe fn asyncParentFor(
        this: *const Self,
        stackTraceId: i32,
        asyncParent: *mut shared_ptr_AsyncStackTrace,
        externalParent: *mut V8StackTraceId,
    ) {
        let it = unordered_map_i32_weak_ptr_AsyncStackTrace::find(
            &raw const (*this).m_asyncParents,
            &raw const stackTraceId,
        );
        if !op_eq___hash_map_const_iterator_fb8c_ref(
            it,
            unordered_map_i32_weak_ptr_AsyncStackTrace::end_const(&raw const (*this).m_asyncParents),
        ) {
            shared_ptr_AsyncStackTrace::op_assign(
                asyncParent,
                &mut rt::scoped(weak_ptr_AsyncStackTrace::lock(&raw const (*it.op_arrow()).second)).0,
            );
            if (*asyncParent).to_bool() && AsyncStackTrace::isEmpty((*asyncParent).op_arrow()) {
                shared_ptr_AsyncStackTrace::op_assign(
                    asyncParent,
                    &mut rt::scoped(weak_ptr_AsyncStackTrace::lock(
                        &rt::scoped(AsyncStackTrace::parent((*asyncParent).op_arrow())).0,
                    ))
                    .0,
                );
            }
        } else {
            let externalIt = find_if_b064(
                deque_pair_i32_V8StackTraceId::begin(&raw const (*this).m_externalParents),
                deque_pair_i32_V8StackTraceId::end_const(&raw const (*this).m_externalParents),
                V8Debugger_asyncParentFor_Lambda { stackTraceId },
            );
            if !op_eq___deque_iterator_437e_ref(
                externalIt,
                deque_pair_i32_V8StackTraceId::end_const(&raw const (*this).m_externalParents),
            ) {
                V8StackTraceId::op_assign(externalParent, &raw const (*externalIt.op_arrow()).second);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_asyncParentFor_Lambda {
    pub stackTraceId: i32,
}

impl V8Debugger_asyncParentFor_Lambda {
    #[inline]
    pub unsafe fn call_pair_i32_V8StackTraceId(this: *const Self, p: *const pair_i32_V8StackTraceId) -> bool {
        (*p).first == (*this).stackTraceId
    }
}

impl V8Debugger {
    pub unsafe fn stackTraceFor(
        this: *mut Self,
        contextGroupId: i32,
        id: *const V8StackTraceId,
    ) -> shared_ptr_AsyncStackTrace {
        if !op_eq_isize_isize_isize_isize(
            V8DebuggerId::pair(&Self::debuggerIdFor(this, contextGroupId)),
            (*id).debugger_id,
        ) {
            return shared_ptr_AsyncStackTrace::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let it = unordered_map_usize_weak_ptr_AsyncStackTrace::find(
            &raw mut (*this).m_storedStackTraces,
            &raw const (*id).id,
        );
        if op_eq___hash_map_iterator_4519_ref(
            it,
            unordered_map_usize_weak_ptr_AsyncStackTrace::end(&raw mut (*this).m_storedStackTraces),
        ) {
            return shared_ptr_AsyncStackTrace::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        weak_ptr_AsyncStackTrace::lock(&raw const (*it.op_arrow()).second)
    }

    pub unsafe fn storeCurrentStackTrace(this: *mut Self, description: *const StringView) -> V8StackTraceId {
        if (*this).m_maxAsyncCallStackDepth == 0 {
            return {
                let mut v_1 = rt::room!(V8StackTraceId);
                V8StackTraceId::ctor(&raw mut v_1);
                v_1
            };
        }
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId == 0 {
            return {
                let mut v_2 = rt::room!(V8StackTraceId);
                V8StackTraceId::ctor(&raw mut v_2);
                v_2
            };
        }
        let kDontSkipFrames: i32 = 0;
        let mut asyncStack: shared_ptr_AsyncStackTrace = {
            rt::temp!(t_3, String16);
            toString16(t_3.p(), description);
            AsyncStackTrace::capture(this, t_3.live(), kDontSkipFrames)
        };
        let _asyncStack = rt::guard(&raw mut asyncStack);
        if !asyncStack.to_bool() {
            return {
                let mut v_4 = rt::room!(V8StackTraceId);
                V8StackTraceId::ctor(&raw mut v_4);
                v_4
            };
        }
        let id = AsyncStackTrace::store(
            this,
            shared_ptr_AsyncStackTrace::__Cr_new_shared_ptr_AsyncStackTrace_ref_93f5e(asyncStack),
        );
        list_shared_ptr_AsyncStackTrace::push_back(&raw mut (*this).m_allAsyncStacks, &raw mut asyncStack);
        Self::collectOldAsyncStacksIfNeeded(this);
        let shouldPause: bool = (*this).m_pauseOnAsyncCall && contextGroupId == (*this).m_targetContextGroupId;
        if shouldPause {
            (*this).m_pauseOnAsyncCall = false;
            ClearStepping((*this).m_isolate);
        }
        {
            let mut t_6 = rt::room!(V8DebuggerId);
            {
                let mut v_5 = rt::room!(V8StackTraceId);
                t_6 = Self::debuggerIdFor(this, contextGroupId);
                V8StackTraceId::ctor_usize_pair_isize_isize_bool(
                    &raw mut v_5,
                    id,
                    V8DebuggerId::pair(&raw const t_6),
                    shouldPause,
                );
                v_5
            }
        }
    }

    pub unsafe fn storeStackTrace(this: *mut Self, mut asyncStack: shared_ptr_AsyncStackTrace) -> usize {
        let _asyncStack = rt::guard(&raw mut asyncStack);
        (*this).m_lastStackTraceId = (*this).m_lastStackTraceId.wrapping_add(1);
        let id: usize = (*this).m_lastStackTraceId;
        weak_ptr_AsyncStackTrace::op_assign_AsyncStackTrace_0(
            unordered_map_usize_weak_ptr_AsyncStackTrace::op_index(&raw mut (*this).m_storedStackTraces, &raw const id),
            asyncStack,
        );
        id
    }

    pub unsafe fn externalAsyncTaskStarted(this: *mut Self, parent: *const V8StackTraceId) {
        if (*this).m_maxAsyncCallStackDepth == 0 || V8StackTraceId::IsInvalid(parent) {
            return;
        }
        vector_V8StackTraceId::push_back(&raw mut (*this).m_currentExternalParent, parent);
        vector_shared_ptr_AsyncStackTrace::emplace_back(&raw mut (*this).m_currentAsyncParent);
        vector_void_ptr::__Cr_push_back_void_ptr_ref_08a49(
            &raw mut (*this).m_currentTasks,
            &mut ((*parent).id as *mut rt::c_void),
        );
        if !(*parent).should_pause {
            return;
        }
        let didHaveBreak = Self::hasScheduledBreakOnNextFunctionCall(this);
        (*this).m_externalAsyncTaskPauseRequested = true;
        if didHaveBreak {
            return;
        }
        (*this).m_targetContextGroupId = Self::currentContextGroupId(this);
        SetBreakOnNextFunctionCall((*this).m_isolate);
    }

    pub unsafe fn externalAsyncTaskFinished(this: *mut Self, parent: *const V8StackTraceId) {
        if (*this).m_maxAsyncCallStackDepth == 0
            || vector_V8StackTraceId::empty(&raw const (*this).m_currentExternalParent)
        {
            return;
        }
        vector_V8StackTraceId::pop_back(&raw mut (*this).m_currentExternalParent);
        vector_shared_ptr_AsyncStackTrace::pop_back(&raw mut (*this).m_currentAsyncParent);
        vector_void_ptr::pop_back(&raw mut (*this).m_currentTasks);
        if !(*parent).should_pause {
            return;
        }
        (*this).m_externalAsyncTaskPauseRequested = false;
        if Self::hasScheduledBreakOnNextFunctionCall(this) {
            return;
        }
        ClearBreakOnNextFunctionCall((*this).m_isolate);
    }

    pub unsafe fn asyncTaskScheduled(
        this: *mut Self,
        taskName: *const StringView,
        task: *mut rt::c_void,
        recurring: bool,
    ) {
        let kDontSkipFrames: i32 = 0;
        Self::asyncTaskScheduledForStack(this, taskName, task, recurring, kDontSkipFrames);
        Self::asyncTaskCandidateForStepping(this, task);
    }

    pub unsafe fn asyncTaskCanceled(this: *mut Self, task: *mut rt::c_void) {
        Self::asyncTaskCanceledForStack(this, task);
        Self::asyncTaskCanceledForStepping(this, task);
    }

    pub unsafe fn asyncTaskStarted(this: *mut Self, task: *mut rt::c_void) {
        Self::asyncTaskStartedForStack(this, task);
        Self::asyncTaskStartedForStepping(this, task);
    }

    pub unsafe fn asyncTaskFinished(this: *mut Self, task: *mut rt::c_void) {
        Self::asyncTaskFinishedForStepping(this, task);
        Self::asyncTaskFinishedForStack(this, task);
    }

    pub unsafe fn asyncTaskScheduledForStack(
        this: *mut Self,
        taskName: *const StringView,
        task: *mut rt::c_void,
        recurring: bool,
        skipFrameCount: i32,
    ) {
        if (*this).m_maxAsyncCallStackDepth == 0 {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut asyncStack: shared_ptr_AsyncStackTrace = {
            rt::temp!(t_1, String16);
            toString16(t_1.p(), taskName);
            AsyncStackTrace::capture(this, t_1.live(), skipFrameCount)
        };
        let _asyncStack = rt::guard(&raw mut asyncStack);
        if asyncStack.to_bool() {
            weak_ptr_AsyncStackTrace::op_assign_AsyncStackTrace_0(
                unordered_map_void_ptr_c863::op_index(&raw mut (*this).m_asyncTaskStacks, &raw const task),
                asyncStack,
            );
            if recurring {
                unordered_set_void_ptr::insert(&raw mut (*this).m_recurringTasks, &raw const task);
            }
            list_shared_ptr_AsyncStackTrace::push_back(&raw mut (*this).m_allAsyncStacks, &raw mut asyncStack);
            Self::collectOldAsyncStacksIfNeeded(this);
        }
    }

    pub unsafe fn asyncTaskCanceledForStack(this: *mut Self, task: *mut rt::c_void) {
        if (*this).m_maxAsyncCallStackDepth == 0 {
            return;
        }
        unordered_map_void_ptr_c863::erase(&raw mut (*this).m_asyncTaskStacks, &raw const task);
        unordered_set_void_ptr::erase(&raw mut (*this).m_recurringTasks, &raw const task);
    }

    pub unsafe fn asyncTaskStartedForStack(this: *mut Self, task: *mut rt::c_void) {
        if (*this).m_maxAsyncCallStackDepth == 0 {
            return;
        }
        // Needs to support following order of events:
        // - asyncTaskScheduled
        //   <-- attached here -->
        // - asyncTaskStarted
        // - asyncTaskCanceled <-- canceled before finished
        //   <-- async stack requested here -->
        // - asyncTaskFinished
        vector_void_ptr::__Cr_push_back_void_ptr_ref_7463a(&raw mut (*this).m_currentTasks, &raw const task);
        let stackIt = unordered_map_void_ptr_c863::find(&raw mut (*this).m_asyncTaskStacks, &raw const task);
        if !op_eq___hash_map_iterator_cabf_ref(
            stackIt,
            unordered_map_void_ptr_c863::end(&raw mut (*this).m_asyncTaskStacks),
        ) && !(*stackIt.op_arrow()).second.expired()
        {
            let mut stack = shared_ptr_AsyncStackTrace::new_AsyncStackTrace_0_weak_ptr_AsyncStackTrace_ref(
                (*stackIt.op_arrow()).second,
            );
            let _stack = rt::guard(&raw mut stack);
            vector_shared_ptr_AsyncStackTrace::push_back(&raw mut (*this).m_currentAsyncParent, &raw const stack);
        } else {
            vector_shared_ptr_AsyncStackTrace::emplace_back(&raw mut (*this).m_currentAsyncParent);
        }
        vector_V8StackTraceId::emplace_back(&raw mut (*this).m_currentExternalParent);
    }

    pub unsafe fn asyncTaskFinishedForStack(this: *mut Self, task: *mut rt::c_void) {
        if (*this).m_maxAsyncCallStackDepth == 0 {
            return;
        }
        // We could start instrumenting half way and the stack is empty.
        if vector_void_ptr::empty(&raw const (*this).m_currentTasks) {
            return;
        }
        vector_void_ptr::pop_back(&raw mut (*this).m_currentTasks);
        vector_shared_ptr_AsyncStackTrace::pop_back(&raw mut (*this).m_currentAsyncParent);
        vector_V8StackTraceId::pop_back(&raw mut (*this).m_currentExternalParent);
        if op_eq___hash_const_iterator_a477_ref(
            unordered_set_void_ptr::find(&raw mut (*this).m_recurringTasks, &raw const task),
            unordered_set_void_ptr::end(&raw mut (*this).m_recurringTasks),
        ) {
            Self::asyncTaskCanceledForStack(this, task);
        }
    }

    pub unsafe fn asyncTaskCandidateForStepping(this: *mut Self, task: *mut rt::c_void) {
        if !(*this).m_pauseOnAsyncCall {
            return;
        }
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId != (*this).m_targetContextGroupId {
            return;
        }
        (*this).m_taskWithScheduledBreak = task;
        (*this).m_pauseOnAsyncCall = false;
        ClearStepping((*this).m_isolate);
    }

    pub unsafe fn asyncTaskStartedForStepping(this: *mut Self, task: *mut rt::c_void) {
        // TODO(kozyatinskiy): we should search task in async chain to support
        // blackboxing.
        if task != (*this).m_taskWithScheduledBreak {
            return;
        }
        let didHaveBreak = Self::hasScheduledBreakOnNextFunctionCall(this);
        (*this).m_taskWithScheduledBreakPauseRequested = true;
        if didHaveBreak {
            return;
        }
        (*this).m_targetContextGroupId = Self::currentContextGroupId(this);
        SetBreakOnNextFunctionCall((*this).m_isolate);
    }

    pub unsafe fn asyncTaskFinishedForStepping(this: *mut Self, task: *mut rt::c_void) {
        if task != (*this).m_taskWithScheduledBreak {
            return;
        }
        (*this).m_taskWithScheduledBreak = std::ptr::null_mut::<rt::c_void>();
        (*this).m_taskWithScheduledBreakPauseRequested = false;
        if Self::hasScheduledBreakOnNextFunctionCall(this) {
            return;
        }
        ClearBreakOnNextFunctionCall((*this).m_isolate);
    }

    pub unsafe fn asyncTaskCanceledForStepping(this: *mut Self, task: *mut rt::c_void) {
        Self::asyncTaskFinishedForStepping(this, task);
    }

    pub unsafe fn asyncStackTraceCaptured(this: *mut Self, mut id: i32) {
        let mut async_stack = Self::currentAsyncParent(this);
        let _async_stack = rt::guard(&raw mut async_stack);
        if async_stack.to_bool() {
            unordered_map_i32_weak_ptr_AsyncStackTrace::emplace_i32_ref_df01(
                &raw mut (*this).m_asyncParents,
                &raw mut id,
                &raw mut async_stack,
            );
        }
        let mut externalParent = Self::currentExternalParent(this);
        if !V8StackTraceId::IsInvalid(&raw const externalParent) {
            deque_pair_i32_V8StackTraceId::push_back(
                &raw mut (*this).m_externalParents,
                &mut make_pair_i32_ref_V8StackTraceId_ref(id, &raw mut externalParent),
            );
        }
    }

    pub unsafe fn allAsyncTasksCanceled(this: *mut Self) {
        unordered_map_void_ptr_c863::clear(&raw mut (*this).m_asyncTaskStacks);
        unordered_set_void_ptr::clear(&raw mut (*this).m_recurringTasks);
        vector_shared_ptr_AsyncStackTrace::clear(&raw mut (*this).m_currentAsyncParent);
        vector_V8StackTraceId::clear(&raw mut (*this).m_currentExternalParent);
        vector_void_ptr::clear(&raw mut (*this).m_currentTasks);
        vector_shared_ptr_AsyncStackTrace::clear(&raw mut (*this).m_currentAsyncParent);
        deque_pair_i32_V8StackTraceId::clear(&raw mut (*this).m_externalParents);
        list_shared_ptr_AsyncStackTrace::clear(&raw mut (*this).m_allAsyncStacks);
    }

    pub unsafe fn muteScriptParsedEvents(this: *mut Self) {
        (*this).m_ignoreScriptParsedEventsCounter = (*this).m_ignoreScriptParsedEventsCounter.wrapping_add(1);
    }

    pub unsafe fn unmuteScriptParsedEvents(this: *mut Self) {
        (*this).m_ignoreScriptParsedEventsCounter = (*this).m_ignoreScriptParsedEventsCounter.wrapping_sub(1);
    }

    pub unsafe fn captureStackTrace(this: *mut Self, fullStack: bool) -> unique_ptr_V8StackTraceImpl {
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId == 0 {
            return unique_ptr_V8StackTraceImpl::new_f9c8(std::ptr::null_mut::<rt::c_void>());
        }
        let mut stackSize: i32 = 1;
        if fullStack {
            stackSize = V8StackTraceImpl::kDefaultMaxCallStackSizeToCapture;
        } else {
            {
                rt::large_temp!(t_1, __Cr_function_fn_313fc);
                V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                    __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_3ecc7(
                        t_1.p(),
                        V8Debugger_captureStackTrace_Lambda { this_: this, stackSize: &raw mut stackSize },
                    );
                    t_1.live()
                });
            }
        }
        V8StackTraceImpl::capture(this, stackSize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_captureStackTrace_Lambda {
    pub this_: *mut V8Debugger,
    pub stackSize: *mut i32,
}

impl V8Debugger_captureStackTrace_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8RuntimeAgentImpl::enabled(V8InspectorSessionImpl::runtimeAgent(session)) {
            *(*this).stackSize = V8Debugger::maxCallStackSizeToCapture((*this).this_);
        }
    }
}

impl V8Debugger {
    pub unsafe fn currentContextGroupId(this: *mut Self) -> i32 {
        if !Isolate::InContext((*this).m_isolate) {
            return 0;
        }
        let _handleScope = rt::scoped(HandleScope::new((*this).m_isolate));
        V8InspectorImpl::contextGroupId_Local_Context(
            (*this).m_inspector,
            Isolate::GetCurrentContext((*this).m_isolate),
        )
    }

    pub unsafe fn collectOldAsyncStacksIfNeeded(this: *mut Self) {
        if list_shared_ptr_AsyncStackTrace::size(&raw const (*this).m_allAsyncStacks) <= (*this).m_maxAsyncCallStacks {
            return;
        }
        let halfOfLimitRoundedUp: usize =
            ((*this).m_maxAsyncCallStacks / 2).wrapping_add((*this).m_maxAsyncCallStacks % 2);
        while list_shared_ptr_AsyncStackTrace::size(&raw const (*this).m_allAsyncStacks) > halfOfLimitRoundedUp {
            list_shared_ptr_AsyncStackTrace::pop_front(&raw mut (*this).m_allAsyncStacks);
        }
        cleanupExpiredWeakPointers_3e15(&raw mut (*this).m_asyncTaskStacks);
        cleanupExpiredWeakPointers_095d(&raw mut (*this).m_cachedStackFrames);
        cleanupExpiredWeakPointers_18f3(&raw mut (*this).m_asyncParents);
        cleanupExpiredWeakPointers_6f6c(&raw mut (*this).m_storedStackTraces);
        let mut it = unordered_set_void_ptr::begin(&raw mut (*this).m_recurringTasks);
        while op_ne___hash_const_iterator_a477_ref(it, unordered_set_void_ptr::end(&raw mut (*this).m_recurringTasks)) {
            if op_eq___hash_map_iterator_cabf_ref(
                unordered_map_void_ptr_c863::find(&raw mut (*this).m_asyncTaskStacks, it.op_deref()),
                unordered_map_void_ptr_c863::end(&raw mut (*this).m_asyncTaskStacks),
            ) {
                it = unordered_set_void_ptr::erase___hash_const_iterator_a477(&raw mut (*this).m_recurringTasks, it);
            } else {
                __hash_const_iterator_a477::op_inc(&raw mut it);
            }
        }
        if deque_pair_i32_V8StackTraceId::size(&raw const (*this).m_externalParents) > kMaxExternalParents {
            let halfOfExternalParents: usize =
                deque_pair_i32_V8StackTraceId::size(&raw const (*this).m_externalParents).wrapping_add(1) / 2;
            while deque_pair_i32_V8StackTraceId::size(&raw const (*this).m_externalParents) > halfOfExternalParents {
                deque_pair_i32_V8StackTraceId::pop_front(&raw mut (*this).m_externalParents);
            }
        }
    }

    pub unsafe fn symbolize(this: *mut Self, v8Frame: Local_StackFrame) -> shared_ptr_StackFrame {
        let mut scriptId = StackFrame::GetScriptId(Local_StackFrame::op_arrow(&raw const v8Frame));
        let mut location = StackFrame::GetLocation(Local_StackFrame::op_arrow(&raw const v8Frame));
        let mut lineNumber = crate::include::v8_script::Location::GetLineNumber(&raw mut location);
        let mut columnNumber = crate::include::v8_script::Location::GetColumnNumber(&raw mut location);
        let mut key = V8Debugger_CachedStackFrameKey { scriptId, lineNumber, columnNumber };
        let mut functionName = rt::room!(String16);
        toProtocolString(
            &raw mut functionName,
            Self::isolate(this),
            StackFrame::GetFunctionName(Local_StackFrame::op_arrow(&raw const v8Frame)),
        );
        let _functionName = rt::guard(&raw mut functionName);
        let it = unordered_map_b4ef::find(&raw mut (*this).m_cachedStackFrames, &raw const key);
        let mut stackFrame = shared_ptr_StackFrame::new();
        let _stackFrame = rt::guard(&raw mut stackFrame);
        if !op_eq___hash_map_iterator_864f_ref(it, unordered_map_b4ef::end(&raw mut (*this).m_cachedStackFrames))
            && (*shared_ptr_StackFrame::op_assign(
                &raw mut stackFrame,
                &mut rt::scoped(weak_ptr_StackFrame::lock(&raw const (*it.op_arrow()).second)).0,
            ))
            .to_bool()
        {
            if String16::op_eq(
                crate::src::inspector::v8_stack_trace_impl::StackFrame::functionName(stackFrame.op_arrow()),
                &raw const functionName,
            ) {
                _stackFrame.forget();
                return stackFrame;
            }
        }
        let mut sourceURL = rt::room!(String16);
        toProtocolString(
            &raw mut sourceURL,
            Self::isolate(this),
            StackFrame::GetScriptNameOrSourceURL(Local_StackFrame::op_arrow(&raw const v8Frame)),
        );
        let _sourceURL = rt::guard(&raw mut sourceURL);
        let mut hasSourceURLComment = Local_String_::op_ne_String_(
            &StackFrame::GetScriptName(Local_StackFrame::op_arrow(&raw const v8Frame)),
            &StackFrame::GetScriptNameOrSourceURL(Local_StackFrame::op_arrow(&raw const v8Frame)),
        );
        shared_ptr_StackFrame::op_assign(
            &raw mut stackFrame,
            &mut rt::scoped(make_shared_StackFrame_3693(
                &raw mut functionName,
                &raw mut scriptId,
                &raw mut sourceURL,
                &raw mut lineNumber,
                &raw mut columnNumber,
                &raw mut hasSourceURLComment,
                &mut StackFrame::IsScriptOpaque(Local_StackFrame::op_arrow(&raw const v8Frame)),
            ))
            .0,
        );
        unordered_map_b4ef::emplace_2067(&raw mut (*this).m_cachedStackFrames, &raw mut key, &raw mut stackFrame);
        _stackFrame.forget();
        stackFrame
    }

    pub unsafe fn setMaxAsyncTaskStacksForTest(this: *mut Self, limit: i32) {
        (*this).m_maxAsyncCallStacks = 0;
        Self::collectOldAsyncStacksIfNeeded(this);
        (*this).m_maxAsyncCallStacks = limit as usize;
    }

    pub unsafe fn debuggerIdFor(this: *mut Self, contextGroupId: i32) -> V8DebuggerId {
        let it = unordered_map_i32_V8DebuggerId::find(
            &raw mut (*this).m_contextGroupIdToDebuggerId,
            &raw const contextGroupId,
        );
        if !op_eq___hash_map_iterator_3996_ref(
            it,
            unordered_map_i32_V8DebuggerId::end(&raw mut (*this).m_contextGroupIdToDebuggerId),
        ) {
            return (*it.op_arrow()).second;
        }
        let debuggerId = V8DebuggerId::generate((*this).m_inspector);
        unordered_map_i32_V8DebuggerId::insert_pair_i32_V8DebuggerId_0___hash_map_const_iterator_5a17(
            &raw mut (*this).m_contextGroupIdToDebuggerId,
            __hash_map_const_iterator_5a17::new(it),
            &mut make_pair_i32_ref_V8DebuggerId_ref(contextGroupId, debuggerId),
        );
        debuggerId
    }

    pub unsafe fn addInternalObject(
        this: *mut Self,
        context: Local_Context,
        object: Local_Object,
        type_: V8InternalValueType,
    ) -> bool {
        let contextId = InspectedContext::contextId_Local_Context(context);
        let mut inspectedContext = V8InspectorImpl::getContext((*this).m_inspector, contextId);
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        if inspectedContext.to_bool() {
            InspectedContext::addInternalObject(inspectedContext.op_arrow(), object, type_)
        } else {
            false
        }
    }

    pub unsafe fn dumpAsyncTaskStacksStateForTest(this: *mut Self) {
        rt::fprintf(
            *stdout.p(),
            c"Async stacks count: %zu\n".as_ptr(),
            rt::va!(list_shared_ptr_AsyncStackTrace::size(&raw const (*this).m_allAsyncStacks)),
        );
        rt::fprintf(
            *stdout.p(),
            c"Scheduled async tasks: %zu\n".as_ptr(),
            rt::va!(unordered_map_void_ptr_c863::size(&raw const (*this).m_asyncTaskStacks)),
        );
        rt::fprintf(
            *stdout.p(),
            c"Recurring async tasks: %zu\n".as_ptr(),
            rt::va!(unordered_set_void_ptr::size(&raw const (*this).m_recurringTasks)),
        );
        rt::fprintf(*stdout.p(), c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn hasScheduledBreakOnNextFunctionCall(this: *const Self) -> bool {
        (*this).m_pauseOnNextCallRequested
            || (*this).m_taskWithScheduledBreakPauseRequested
            || (*this).m_externalAsyncTaskPauseRequested
    }
}

pub type WrapMode = i32;
pub mod wrap_mode {
    pub const kJson: i32 = 0;
    pub const kIdOnly: i32 = 1;
    pub const kPreview: i32 = 2;
    pub const kDeep: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapSerializationOptions {
    pub maxDepth: i32,
    pub additionalParameters: Global_Object,
}

impl WrapSerializationOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).maxDepth = (*p1).maxDepth;
        Global_Object::ctor(&raw mut (*this).additionalParameters, &raw mut (*p1).additionalParameters);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).maxDepth = (*p1).maxDepth;
        Global_Object::op_assign_Object(&raw mut (*this).additionalParameters, &raw mut (*p1).additionalParameters);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global_Object::dtor(&raw mut (*this).additionalParameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapOptions {
    pub mode: WrapMode,
    pub serializationOptions: WrapSerializationOptions,
}

impl rt::Destroy for WrapOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut WrapOptions) { WrapOptions::dtor(this) }
}

impl WrapOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).mode = (*p1).mode;
        WrapSerializationOptions::ctor(&raw mut (*this).serializationOptions, &raw mut (*p1).serializationOptions);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).mode = (*p1).mode;
        WrapSerializationOptions::op_assign(&raw mut (*this).serializationOptions, &raw mut (*p1).serializationOptions);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WrapSerializationOptions::dtor(&raw mut (*this).serializationOptions); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger {
    pub base_DebugDelegate: DebugDelegate,
    pub base_AsyncEventDelegate: AsyncEventDelegate,
    pub m_isolate: *mut Isolate,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_enableCount: i32,
    pub m_breakpointsActiveCount: i32,
    pub m_ignoreScriptParsedEventsCounter: i32,
    pub m_originalHeapLimit: usize,
    pub m_scheduledOOMBreak: bool,
    pub m_targetContextGroupId: i32,
    pub m_pausedContextGroupId: i32,
    pub m_instrumentationPause: bool,
    pub m_requestedPauseAfterInstrumentation: bool,
    pub m_continueToLocationBreakpointId: i32,
    pub m_continueToLocationTargetCallFrames: String16,
    pub m_continueToLocationStack: unique_ptr_V8StackTraceImpl,
    pub m_cachedStackFrames: unordered_map_b4ef,
    pub m_asyncTaskStacks: unordered_map_void_ptr_c863,
    pub m_recurringTasks: unordered_set_void_ptr,
    pub m_maxAsyncCallStacks: usize,
    pub m_maxAsyncCallStackDepth: i32,
    pub m_maxCallStackSizeToCapture: i32,
    pub m_currentTasks: vector_void_ptr,
    pub m_currentAsyncParent: vector_shared_ptr_AsyncStackTrace,
    pub m_currentExternalParent: vector_V8StackTraceId,
    pub m_asyncParents: unordered_map_i32_weak_ptr_AsyncStackTrace,
    pub m_externalParents: deque_pair_i32_V8StackTraceId,
    // V8Debugger owns all the async stacks, while most of the other references
    // are weak, which allows to collect some stacks when there are too many.
    pub m_allAsyncStacks: list_shared_ptr_AsyncStackTrace,
    pub m_maxAsyncCallStackDepthMap: unordered_map_V8DebuggerAgentImpl_ptr_i32,
    pub m_maxCallStackSizeToCaptureMap: unordered_map_V8RuntimeAgentImpl_ptr_i32,
    pub m_taskWithScheduledBreak: *mut rt::c_void,
    // If any of the following three is true, we schedule pause on next JS
    // execution using SetBreakOnNextFunctionCall.
    pub m_externalAsyncTaskPauseRequested: bool,
    pub m_taskWithScheduledBreakPauseRequested: bool,
    pub m_pauseOnNextCallRequested: bool,
    pub m_pauseOnExceptionsState: ExceptionBreakState,
    // Whether we should pause on async call execution (if any) while stepping in.
    // See Debugger.stepInto for details.
    pub m_pauseOnAsyncCall: bool,
    pub m_storedStackTraces: unordered_map_usize_weak_ptr_AsyncStackTrace,
    pub m_lastStackTraceId: usize,
    pub m_contextGroupIdToDebuggerId: unordered_map_i32_V8DebuggerId,
    pub m_terminateExecutionCallback: unique_ptr_TerminateExecutionCallback,
    pub m_terminateExecutionCallbackContext: Global_Context,
    pub m_terminateExecutionCallbackMicrotaskQueue: BasicPersistent_MicrotaskQueue_46a3,
    pub m_terminateExecutionReported: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_vtable {
    pub destroy: unsafe fn(*mut V8Debugger),
    pub delete: unsafe fn(*mut V8Debugger),
    pub ScriptCompiled: unsafe fn(*mut V8Debugger, usize, bool),
    pub BreakProgramRequested: unsafe fn(*mut V8Debugger, usize, *const vector_i32, u32),
    pub BreakOnInstrumentation: unsafe fn(*mut V8Debugger, usize, i32) -> DebugDelegate_ActionAfterInstrumentation,
    pub ExceptionThrown: unsafe fn(*mut V8Debugger, usize, usize, usize, bool, ExceptionType),
    pub IsFunctionBlackboxed: unsafe fn(*mut V8Debugger, usize, *const Location, *const Location) -> bool,
    pub ShouldBeSkipped: unsafe fn(*mut V8Debugger, usize, i32, i32) -> bool,
    pub ShouldEnterFunction: unsafe fn(*mut V8Debugger, usize, *const Location, *const Location) -> bool,
    pub BreakpointConditionEvaluated: unsafe fn(*mut V8Debugger, usize, i32, bool, usize),
    pub AsyncEventOccurred: unsafe fn(*mut V8Debugger, DebugAsyncActionType, i32, bool, i32),
}

pub static V8Debugger_VTABLE: rt::Const<(rt::VTable<V8Debugger_vtable>, rt::VTable<AsyncEventDelegate_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: V8Debugger_vtable {
                destroy: V8Debugger::dtor,
                delete: |p0| unsafe {
                    V8Debugger::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                ScriptCompiled: |p0, p1, p2| unsafe { V8Debugger::ScriptCompiled(p0, rt::same_bytes(p1), p2) },
                BreakProgramRequested: |p0, p1, p2, p3| unsafe {
                    V8Debugger::BreakProgramRequested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
                },
                BreakOnInstrumentation: |p0, p1, p2| unsafe {
                    V8Debugger::BreakOnInstrumentation(p0, rt::same_bytes(p1), p2)
                },
                ExceptionThrown: |p0, p1, p2, p3, p4, p5| unsafe {
                    V8Debugger::ExceptionThrown(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
                },
                IsFunctionBlackboxed: |p0, p1, p2, p3| unsafe {
                    V8Debugger::IsFunctionBlackboxed(p0, rt::same_bytes(p1), p2, p3)
                },
                ShouldBeSkipped: |p0, p1, p2, p3| unsafe {
                    V8Debugger::ShouldBeSkipped(p0, rt::same_bytes(p1), p2, p3)
                },
                ShouldEnterFunction: |p0, p1, p2, p3| unsafe {
                    V8Debugger::ShouldEnterFunction(p0, rt::same_bytes(p1), p2, p3)
                },
                BreakpointConditionEvaluated: |p0, p1, p2, p3, p4| unsafe {
                    V8Debugger::BreakpointConditionEvaluated(p0, rt::same_bytes(p1), p2, p3, rt::same_bytes(p4))
                },
                AsyncEventOccurred: V8Debugger::AsyncEventOccurred,
            },
        },
        rt::VTable {
            offset_to_top: -8,
            type_info: std::ptr::null(),
            slots: AsyncEventDelegate_vtable {
                destroy: |p0| unsafe { V8Debugger::dtor((p0 as *mut u8).sub(8) as *mut V8Debugger) },
                delete: |p0| unsafe {
                    V8Debugger::dtor((p0 as *mut u8).sub(8) as *mut V8Debugger);
                    rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
                },
                AsyncEventOccurred: |p0, p1, p2, p3, p4| unsafe {
                    V8Debugger::AsyncEventOccurred((p0 as *mut u8).sub(8) as *mut V8Debugger, p1, p2, p3, p4)
                },
            },
        },
    ));

impl V8Debugger {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).m_isolate }

    #[inline]
    pub unsafe fn isPaused(this: *const Self) -> bool { (*this).m_pausedContextGroupId != 0 }

    #[inline]
    pub unsafe fn maxAsyncCallChainDepth(this: *mut Self) -> i32 { (*this).m_maxAsyncCallStackDepth }

    #[inline]
    pub unsafe fn maxCallStackSizeToCapture(this: *const Self) -> i32 { (*this).m_maxCallStackSizeToCapture }

    #[inline]
    pub unsafe fn inspector(this: *mut Self) -> *mut V8InspectorImpl { (*this).m_inspector }
}

pub type V8Debugger_ScopeTargetKind = u32;
impl V8Debugger {
    pub const FUNCTION: V8Debugger_ScopeTargetKind = 0;
    pub const GENERATOR: V8Debugger_ScopeTargetKind = 1;
}

// We cache symbolized stack frames by (scriptId,lineNumber,columnNumber)
// to reduce memory pressure for huge web apps with lots of deep async
// stacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_CachedStackFrameKey {
    pub scriptId: i32,
    pub lineNumber: i32,
    pub columnNumber: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_CachedStackFrameKey_Equal {
    pub _empty: u8,
}

impl V8Debugger_CachedStackFrameKey_Equal {
    #[inline]
    pub unsafe fn call(self, a: V8Debugger_CachedStackFrameKey, b: V8Debugger_CachedStackFrameKey) -> bool {
        a.scriptId == b.scriptId && a.lineNumber == b.lineNumber && a.columnNumber == b.columnNumber
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_CachedStackFrameKey_Hash {
    pub _empty: u8,
}

impl V8Debugger_CachedStackFrameKey_Hash {
    #[inline]
    pub unsafe fn call(self, key: V8Debugger_CachedStackFrameKey) -> usize {
        let mut code: usize = 0;
        code = code.wrapping_mul(31).wrapping_add(key.scriptId as usize);
        code = code.wrapping_mul(31).wrapping_add(key.lineNumber as usize);
        code = code.wrapping_mul(31).wrapping_add(key.columnNumber as usize);
        code
    }
}
