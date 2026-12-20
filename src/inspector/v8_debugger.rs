// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger.cc, src/inspector/v8-debugger.h

use crate::gen_::src::inspector::protocol::Debugger::{Any, Current};
use crate::gen_::src::inspector::protocol::Runtime::TerminateExecutionCallbackImpl;
use crate::imports::stdout;
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_function::Function;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_inspector::{StringView, V8InspectorClient, V8InspectorClient_vtable, V8StackTraceId};
use crate::include::v8_isolate::{Isolate, Isolate_AllowJavascriptExecutionScope};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Name, Null, Primitive, String_};
use crate::include::v8_profiler::{HeapProfiler, QueryObjectPredicate};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__algorithm::find_if::find_if_b064;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__functional::hash::{__Cr_hash_1c9ed, __Cr_hash_27b25};
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{
    __Cr_op_eq_T_T_6fbb5, __Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_const_iterator_a477, __hash_iterator,
    __hash_node, __hash_node_4254, __hash_node_92b2, __hash_node_d9d0, __hash_node_destructor,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_b539b, unique_ptr_Location, unique_ptr_ScopeIterator, unique_ptr_TerminateExecutionCallback,
    unique_ptr_V8StackTrace, unique_ptr_V8StackTraceImpl,
};
use crate::lib::__tree::{__tree_iterator_be99, __tree_node_84b9};
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_make_pair_T_T_525_01d95, __Cr_make_pair_T_T_525_9be21, pair,
};
use crate::lib::__vector::vector::{
    vector_Global_Object, vector_Global_Script, vector_V8StackTraceId, vector_i32, vector_shared_ptr_AsyncStackTrace,
    vector_unique_ptr_V8DebuggerScript, vector_void_ptr,
};
use crate::lib::deque::{__Cr_op_eq_T_T_74c59, deque_pair_i32_V8StackTraceId};
use crate::lib::list::list_shared_ptr_AsyncStackTrace;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_i32_unordered_set_i32};
use crate::lib::source_location::{__Cr_source_location___impl_value_e822c, source_location};
use crate::lib::string::string;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __Cr_unordered_map_1adad, __hash_map_const_iterator,
    __hash_map_iterator, unordered_map_V8DebuggerAgentImpl_ptr_i32, unordered_map_V8RuntimeAgentImpl_ptr_i32,
    unordered_map_b4ef, unordered_map_i32_V8DebuggerId, unordered_map_i32_weak_ptr_AsyncStackTrace,
    unordered_map_usize_weak_ptr_AsyncStackTrace, unordered_map_void_ptr_c863,
};
use crate::lib::unordered_set::{unordered_set_i32, unordered_set_void_ptr};
use crate::opaque::__hash_value_type;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_StackFrame_3693;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_V8DebuggerScript_0;
use crate::src::copies::lib::__utility::pair::op_eq_isize_isize_isize_isize;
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
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame, V8StackTraceImpl};
use crate::src::inspector::v8_value_utils::{createDataProperty, createDataProperty_Local_Object};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;

pub const kMaxAsyncTaskStacks: usize = 8 * 1024;

pub const kMaxExternalParents: usize = 1 * 1024;

pub const kNoBreakpointId: i32 = 0;

pub unsafe fn cleanupExpiredWeakPointers<T: Copy, U: Copy, V: Copy, W: Copy>(
    map: *mut __Cr_unordered_map_1adad<T, weak_ptr<U>, V, W>,
) where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
    >: rt::Destroy,
{
    let mut it = __Cr_unordered_map_1adad::<T, weak_ptr<U>, V, W>::begin(map);
    while !__Cr_op_eq_T_T_95895::<T, weak_ptr<U>>(it, __Cr_unordered_map_1adad::<T, weak_ptr<U>, V, W>::end(map)) {
        if (*it.op_arrow()).second.expired() {
            it = __Cr_unordered_map_1adad::<T, weak_ptr<U>, V, W>::__Cr_erase_T_d10a5(map, it);
        } else {
            __hash_map_iterator::<
                __hash_iterator<*mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
            >::op_inc(&raw mut it);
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
    pub unsafe fn new(inspector: *mut V8InspectorImpl, context: Local<Context>, prototype: Local<Object>) -> Self {
        let mut this = Self {
            base: QueryObjectPredicate::new(),
            m_inspector: inspector,
            m_context: context,
            m_prototype: Local::<Value>::new_T_373::<Object>(prototype),
        };
        this.base.vptr = &raw const MatchPrototypePredicate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Filter(this: *mut Self, object: Local<Object>) -> bool {
        if Value::IsModuleNamespaceObject(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            return false;
        }
        let mut objectContext = Local::<Context>::new();
        if !MaybeLocal::<Context>::v8_ToLocal_T_const_756_2b9e9(&GetCreationContext(object), &raw mut objectContext) {
            return false;
        }
        if Local::<Context>::op_ne(&raw const objectContext, &raw const (*this).m_context) {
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
        let mut prototype = Object::GetPrototype(Local::<Object>::op_arrow(&raw const object));
        while Value::IsObject(Local::<Value>::op_arrow(&raw const prototype)) {
            if Local::<Value>::op_eq::<Value>(&raw const (*this).m_prototype, &raw const prototype) {
                return true;
            }
            prototype = Object::GetPrototype(Local::<Object>::op_arrow(&prototype.v8_As_const_432_fa655::<Object>()));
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
        (*this).m_continueToLocationStack = unique_ptr_V8StackTraceImpl::new_157();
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
        (*this).m_terminateExecutionCallback = unique_ptr_TerminateExecutionCallback::new_157();
        (*this).m_terminateExecutionCallbackContext = Global::<Context>::new();
        (*this).m_terminateExecutionCallbackMicrotaskQueue =
            BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_e822c.p(),
            }));
        (*this).m_terminateExecutionReported = true;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_DebugDelegate.vptr = &raw const V8Debugger_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_AsyncEventDelegate.vptr = &raw const V8Debugger_VTABLE.0.1.slots as *const rt::Table;
        Isolate::RemoveCallCompletedCallback((*this).m_isolate, Some(Self::terminateExecutionCompletedCallback));
        let microtask_queue = BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_Get_const_4bcfd(
            &raw const (*this).m_terminateExecutionCallbackMicrotaskQueue,
        );
        if !microtask_queue.is_null() {
            crate::src::execution::microtask_queue::MicrotaskQueue::RemoveMicrotasksCompletedCallback(
                microtask_queue as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
                Some(Self::terminateExecutionCompletedCallbackIgnoringData),
                microtask_queue as *mut rt::c_void,
            );
        }
        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_Clear_d48cd(
            &raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue,
        );
        PersistentBase::<Context>::Reset(&raw mut (*this).m_terminateExecutionCallbackContext.base);
        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_dtor_04591(
            &raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue,
        );
        Global::<Context>::dtor(&raw mut (*this).m_terminateExecutionCallbackContext);
        unique_ptr_TerminateExecutionCallback::__Cr_dtor_afdcd(&raw mut (*this).m_terminateExecutionCallback);
        unordered_map_i32_V8DebuggerId::__Cr_dtor_0fbf7(&raw mut (*this).m_contextGroupIdToDebuggerId);
        unordered_map_usize_weak_ptr_AsyncStackTrace::__Cr_dtor_c5739(&raw mut (*this).m_storedStackTraces);
        unordered_map_V8RuntimeAgentImpl_ptr_i32::__Cr_dtor_0fbf7(&raw mut (*this).m_maxCallStackSizeToCaptureMap);
        unordered_map_V8DebuggerAgentImpl_ptr_i32::__Cr_dtor_0fbf7(&raw mut (*this).m_maxAsyncCallStackDepthMap);
        list_shared_ptr_AsyncStackTrace::__Cr_dtor_222a0(&raw mut (*this).m_allAsyncStacks);
        deque_pair_i32_V8StackTraceId::__Cr_dtor_9932f::<12, 12>(&raw mut (*this).m_externalParents);
        unordered_map_i32_weak_ptr_AsyncStackTrace::__Cr_dtor_c5739(&raw mut (*this).m_asyncParents);
        vector_V8StackTraceId::__Cr_dtor_6810b(&raw mut (*this).m_currentExternalParent);
        vector_shared_ptr_AsyncStackTrace::__Cr_dtor_9a447(&raw mut (*this).m_currentAsyncParent);
        vector_void_ptr::__Cr_dtor_6810b(&raw mut (*this).m_currentTasks);
        unordered_set_void_ptr::__Cr_dtor_eee2f(&raw mut (*this).m_recurringTasks);
        unordered_map_void_ptr_c863::__Cr_dtor_c5739(&raw mut (*this).m_asyncTaskStacks);
        unordered_map_b4ef::__Cr_dtor_c5739(&raw mut (*this).m_cachedStackFrames);
        unique_ptr_V8StackTraceImpl::__Cr_dtor_da7c5(&raw mut (*this).m_continueToLocationStack);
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
            let mut hasAgentAcceptsPause = false;
            if (*this).m_instrumentationPause {
                Self::quitMessageLoopIfAgentsFinishedInstrumentation(this);
            } else {
                {
                    rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
                    V8InspectorImpl::forEachSession((*this).m_inspector, (*this).m_pausedContextGroupId, {
                        __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_03b0f(t_1.p(), V8Debugger_disable_Lambda { scheduledOOMBreak: &raw mut scheduledOOMBreak, hasAgentAcceptsPause: &raw mut hasAgentAcceptsPause });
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

    /// Each script inherits debug data from v8::Context where it has been
    /// compiled.
    /// Only scripts whose debug data matches |contextGroupId| will be reported.
    /// Passing 0 will result in reporting all scripts.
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
        rt::local!(contextScripts, map_i32_unordered_set_i32);
        map_i32_unordered_set_i32::ctor(contextScripts);
        let _contextScripts = rt::guard(contextScripts);
        GetContextScripts((*this).m_isolate, contextScripts);
        let mut i: usize = 0;
        while i < vector_Global_Script::size(&raw const scripts) {
            'next: {
                let script = PersistentBase::<Script>::Get(
                    vector_Global_Script::op_index(&raw mut scripts, i) as *const PersistentBase<Script>,
                    (*this).m_isolate,
                );
                if !Script::WasCompiled(Local::<Script>::op_arrow(&raw const script)) {
                    break 'next;
                }
                let mut contextId: i32 = 0;
                if !Script::IsEmbedded(Local::<Script>::op_arrow(&raw const script)) {
                    let scriptId = Script::Id(Local::<Script>::op_arrow(&raw const script));
                    let mut begin_1 = map_i32_unordered_set_i32::begin::<__tree_node_84b9>(contextScripts);
                    let end_1 = map_i32_unordered_set_i32::end::<__tree_node_84b9>(contextScripts);
                    'outer: while __Cr_op_ne_T_T_c0603::<i32, unordered_set_i32, __tree_node_84b9>(begin_1, end_1) {
                        'next2: {
                            let parts =
                                __map_iterator::<__tree_iterator_be99>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                                    as *const pair<i32, unordered_set_i32>;
                            let candidateContextId = __Cr_get_T_604_b0417::<i32, unordered_set_i32>(parts);
                            let scriptIds = __Cr_get_T_604_94f2d::<i32, unordered_set_i32>(parts);
                            if V8InspectorImpl::contextGroupId((*this).m_inspector, *candidateContextId)
                                != contextGroupId
                            {
                                break 'next2;
                            }
                            let mut context = V8InspectorImpl::getContext((*this).m_inspector, *candidateContextId);
                            let _context = rt::guard(&raw mut context);
                            if !context.__Cr_to_bool_const_8afed()
                                || InspectedContext::context(context.op_arrow()).base.base.IsEmpty()
                            {
                                break 'next2;
                            }
                            if __Cr_op_ne_T_T_abc4b::<i32, i32>(
                                unordered_set_i32::find_i32_ref_const(scriptIds, &raw const scriptId),
                                unordered_set_i32::__Cr_end_const_f7e45(scriptIds),
                            ) {
                                contextId = *candidateContextId;
                                break 'outer;
                            }
                        }
                        __map_iterator::<__tree_iterator_be99>::op_inc(&raw mut begin_1);
                    }
                    if contextId == 0 {
                        break 'next;
                    }
                }
                vector_unique_ptr_V8DebuggerScript::__Cr_push_back_T_73067(
                    ret,
                    &mut rt::scoped(make_unique_V8DebuggerScript_0(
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
        core::mem::forget(_result);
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
        if (*this).m_pauseOnExceptionsState == pauseOnExceptionsState {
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
        BreakRightNow((*this).m_isolate, EnumSet::<u8, i32>::base_new_a428f());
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
        BreakRightNow(isolate, EnumSet::<u8, i32> { bits_: 128, _of: std::marker::PhantomData });
    }
}

impl V8Debugger {
    pub unsafe fn requestPauseAfterInstrumentation(this: *mut Self) {
        (*this).m_requestedPauseAfterInstrumentation = true;
    }

    pub unsafe fn quitMessageLoopIfAgentsFinishedInstrumentation(this: *mut Self) {
        let mut allAgentsFinishedInstrumentation = true;
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, (*this).m_pausedContextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_a5c2d(t_1.p(), V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda { allAgentsFinishedInstrumentation: &raw mut allAgentsFinishedInstrumentation });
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
                    let context: Local<Context> = ((**(this_1 as *const *const V8InspectorClient_vtable))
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
        if (*this).m_pauseOnExceptionsState == NoBreakOnException {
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
        BreakRightNow((*this).m_isolate, EnumSet::<u8, i32> { bits_: 16, _of: std::marker::PhantomData });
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
        context: Local<Context>,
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
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        });
                        t_2.live()
                    });
                }
            }
            return;
        }
        unique_ptr_TerminateExecutionCallback::op_assign_unique_ptr_TerminateExecutionCallback_ref(
            &raw mut (*this).m_terminateExecutionCallback,
            &raw mut callback,
        );
        Self::installTerminateExecutionCallbacks(this, context);
        Isolate::TerminateExecution((*this).m_isolate);
    }

    pub unsafe fn installTerminateExecutionCallbacks(this: *mut Self, context: Local<Context>) {
        Isolate::AddCallCompletedCallback((*this).m_isolate, Some(Self::terminateExecutionCompletedCallback));
        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_Clear_d48cd(
            &raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue,
        );
        if !context.base.base.IsEmpty() {
            PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut (*this).m_terminateExecutionCallbackContext.base,
                (*this).m_isolate,
                &raw const context,
            );
            PersistentBase::<Context>::SetWeak(&raw mut (*this).m_terminateExecutionCallbackContext.base);
            let microtask_queue = Context::GetMicrotaskQueue(Local::<Context>::op_arrow(&raw const context));
            if !microtask_queue.is_null() {
                BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_op_assign_MicrotaskQueue_ptr_1bce2(
                    &raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue,
                    microtask_queue,
                );
                crate::src::execution::microtask_queue::MicrotaskQueue::AddMicrotasksCompletedCallback(
                    microtask_queue as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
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
        let microtask_queue = BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_Get_const_4bcfd(
            &raw const (*this).m_terminateExecutionCallbackMicrotaskQueue,
        );
        if !microtask_queue.is_null() {
            crate::src::execution::microtask_queue::MicrotaskQueue::RemoveMicrotasksCompletedCallback(
                microtask_queue as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
                Some(Self::terminateExecutionCompletedCallbackIgnoringData),
                microtask_queue as *mut rt::c_void,
            );
        }
        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_Clear_d48cd(
            &raw mut (*this).m_terminateExecutionCallbackMicrotaskQueue,
        );
        Isolate::CancelTerminateExecution((*this).m_isolate);
        PersistentBase::<Context>::Reset(&raw mut (*this).m_terminateExecutionCallbackContext.base);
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
        crate::src::execution::microtask_queue::MicrotaskQueue::RemoveMicrotasksCompletedCallback(
            data as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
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
        rt::local!(v8Location, Location);
        Location::ctor_i32(
            v8Location,
            crate::gen_::src::inspector::protocol::Debugger::Location::getLineNumber(location.op_arrow()),
            crate::gen_::src::inspector::protocol::Debugger::Location::getColumnNumber(location.op_arrow(), 0),
        );
        if {
            rt::temp!(t_1, String16);
            String16::ctor(t_1.p());
            V8DebuggerScript::setBreakpoint(
                script,
                t_1.live(),
                v8Location,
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
                unique_ptr_V8StackTraceImpl::op_assign_unique_ptr_V8StackTraceImpl_ref(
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
                string::ctor_0(t_3.p(), c"Cannot continue to specified location".as_ptr(), rt::zeroed!(allocator<i8>));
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
            );
        }
        unique_ptr_V8StackTraceImpl::reset_V8StackTraceImpl_ptr(
            &raw mut (*this).m_continueToLocationStack,
            std::ptr::null_mut::<V8StackTraceImpl>(),
        );
    }

    pub unsafe fn handleProgramBreak(
        this: *mut Self,
        mut pausedContext: Local<Context>,
        mut exception: Local<Value>,
        breakpointIds: *const vector_i32,
        mut breakReasons: EnumSet<u8, i32>,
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
            EnumSet::<u8, i32>::base_Add_T_7c411(&raw mut breakReasons, break_reason::kAsyncStep);
        }
        if (*this).m_pauseOnNextCallRequested {
            EnumSet::<u8, i32>::base_Add_T_7c411(&raw mut breakReasons, break_reason::kAgent);
        }
        (*this).m_targetContextGroupId = 0;
        (*this).m_pauseOnNextCallRequested = false;
        (*this).m_pauseOnAsyncCall = false;
        (*this).m_taskWithScheduledBreak = std::ptr::null_mut::<rt::c_void>();
        (*this).m_externalAsyncTaskPauseRequested = false;
        (*this).m_taskWithScheduledBreakPauseRequested = false;
        let isOOMBreak = breakReasons.base_contains_T_const_4261d(break_reason::kOOM);
        let mut hasAgents = false;
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_f6856(t_1.p(), V8Debugger_handleProgramBreak_Lambda_528 { isOOMBreak, hasAgents: &raw mut hasAgents });
                t_1.live()
            });
        }
        if !hasAgents {
            return;
        }
        if vector_i32::size(breakpointIds) == 1
            && *vector_i32::op_index_const(breakpointIds, 0) == (*this).m_continueToLocationBreakpointId
        {
            rt::local!(contextScope, Context_Scope);
            Context_Scope::ctor(contextScope, pausedContext);
            let _contextScope = rt::guard(contextScope);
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
        rt::local!(allow_script, Isolate_AllowJavascriptExecutionScope);
        Isolate_AllowJavascriptExecutionScope::ctor(allow_script, (*this).m_isolate);
        let _allow_script = rt::guard(allow_script);
        {
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_c1e3b(t_2.p(), V8Debugger_handleProgramBreak_Lambda_552 { pausedContext: &raw mut pausedContext, exception: &raw mut exception, breakpointIds, exceptionType: &raw mut exceptionType, isUncaught: &raw mut isUncaught, isOOMBreak, breakReasons: &raw mut breakReasons });
                t_2.live()
            });
        }
        {
            rt::local!(scope, Context_Scope);
            Context_Scope::ctor(scope, pausedContext);
            let _scope = rt::guard(scope);
            {
                rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
                V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                    __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_bd440(t_3.p(), V8Debugger_handleProgramBreak_Lambda_564 { _empty: 0 });
                    t_3.live()
                });
            }
            let this_4 = V8InspectorImpl::client((*this).m_inspector);
            ((**(this_4 as *const *const V8InspectorClient_vtable)).runMessageLoopOnPause)(this_4, contextGroupId);
            (*this).m_pausedContextGroupId = 0;
        }
        {
            rt::temp!(t_5, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_1da66(t_5.p(), V8Debugger_handleProgramBreak_Lambda_574 { _empty: 0 });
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
    pub pausedContext: *mut Local<Context>,
    pub exception: *mut Local<Value>,
    pub breakpointIds: *const vector_i32,
    pub exceptionType: *mut ExceptionType,
    pub isUncaught: *mut bool,
    pub isOOMBreak: bool,
    pub breakReasons: *mut EnumSet<u8, i32>,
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
        let delivered = BreakRightNow(isolate, EnumSet::<u8, i32> { bits_: 64, _of: std::marker::PhantomData });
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
    pub unsafe fn ScriptCompiled(this: *mut Self, mut script: Local<Script>, has_compile_error: bool) {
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
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession(
                (*this).m_inspector,
                V8InspectorImpl::contextGroupId((*this).m_inspector, contextId),
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_ed747(t_1.p(), V8Debugger_ScriptCompiled_Lambda { isolate, script: &raw mut script, has_compile_error, contextId, client });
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
    pub script: *mut Local<Script>,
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
            make_unique_V8DebuggerScript_0(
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
        pausedContext: Local<Context>,
        instrumentationId: i32,
    ) -> DebugDelegate_ActionAfterInstrumentation {
        // Don't allow nested breaks.
        if Self::isPaused(this) {
            return debug_delegate_action_after_instrumentation::kPauseIfBreakpointsHit;
        }
        let contextGroupId = V8InspectorImpl::contextGroupId_Local_Context((*this).m_inspector, pausedContext);
        let mut hasAgents = false;
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_afa06(t_1.p(), V8Debugger_BreakOnInstrumentation_Lambda_670 { hasAgents: &raw mut hasAgents });
                t_1.live()
            });
        }
        if !hasAgents {
            return debug_delegate_action_after_instrumentation::kPauseIfBreakpointsHit;
        }
        (*this).m_pausedContextGroupId = contextGroupId;
        (*this).m_instrumentationPause = true;
        {
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_c4b59(t_2.p(), V8Debugger_BreakOnInstrumentation_Lambda_680 { instrumentationId });
                t_2.live()
            });
        }
        {
            rt::local!(scope, Context_Scope);
            Context_Scope::ctor(scope, pausedContext);
            let _scope = rt::guard(scope);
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
            rt::temp!(t_4, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_8d546(t_4.p(), V8Debugger_BreakOnInstrumentation_Lambda_699 { hasAgents: &raw mut hasAgents });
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
        // isOOMBreak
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
        // isOOMBreak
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
        // isOOMBreak
        if V8DebuggerAgentImpl::acceptsPause(V8InspectorSessionImpl::debuggerAgent(session), false) {
            *(*this).hasAgents = true;
        }
    }
}

impl V8Debugger {
    pub unsafe fn BreakProgramRequested(
        this: *mut Self,
        pausedContext: Local<Context>,
        break_points_hit: *const vector_i32,
        reasons: EnumSet<u8, i32>,
    ) {
        Self::handleProgramBreak(
            this,
            pausedContext,
            Local::<Value>::new(),
            break_points_hit,
            reasons,
            kException,
            false,
        );
    }

    pub unsafe fn ExceptionThrown(
        this: *mut Self,
        pausedContext: Local<Context>,
        exception: Local<Value>,
        promise: Local<Value>,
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
            EnumSet::<u8, i32> { bits_: 8, _of: std::marker::PhantomData },
            exceptionType,
            isUncaught,
        );
    }

    pub unsafe fn IsFunctionBlackboxed(
        this: *mut Self,
        script: Local<Script>,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId == 0 {
            return false;
        }
        let mut hasAgents = false;
        let mut allBlackboxed = true;
        rt::local!(scriptId, String16);
        String16::fromInteger(scriptId, Script::Id(Local::<Script>::op_arrow(&raw const script)));
        let _scriptId = rt::guard(scriptId);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_4ab85(t_1.p(), V8Debugger_IsFunctionBlackboxed_Lambda { hasAgents: &raw mut hasAgents, allBlackboxed: &raw mut allBlackboxed, scriptId, start, end });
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
    pub unsafe fn ShouldBeSkipped(this: *mut Self, script: Local<Script>, line: i32, column: i32) -> bool {
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId == 0 {
            return false;
        }
        let mut hasAgents = false;
        let mut allShouldBeSkipped = true;
        rt::local!(scriptId, String16);
        String16::fromInteger(scriptId, Script::Id(Local::<Script>::op_arrow(&raw const script)));
        let _scriptId = rt::guard(scriptId);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_2053c(t_1.p(), V8Debugger_ShouldBeSkipped_Lambda { hasAgents: &raw mut hasAgents, allShouldBeSkipped: &raw mut allShouldBeSkipped, scriptId, line, column });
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
        script: Local<Script>,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId == 0 {
            return false;
        }
        let mut shouldEnter = false;
        rt::local!(scriptId, String16);
        String16::fromInteger(scriptId, Script::Id(Local::<Script>::op_arrow(&raw const script)));
        let _scriptId = rt::guard(scriptId);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_02704(t_1.p(), V8Debugger_ShouldEnterFunction_Lambda { shouldEnter: &raw mut shouldEnter, scriptId, start, end });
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
        context: Local<Context>,
        breakpoint_id: i32,
        exception_thrown: bool,
        exception: Local<Value>,
    ) {
        if !exception_thrown || exception.base.base.IsEmpty() {
            return;
        }
        let message = CreateMessageFromException(Self::isolate(this), exception);
        let origin = Message::GetScriptOrigin(Local::<Message>::op_arrow(&raw const message));
        rt::local!(url, String16);
        String16::ctor(url);
        let _url = rt::guard(url);
        if Value::IsString(Local::<Value>::op_arrow(&ScriptOrigin::ResourceName(&raw const origin))) {
            {
                rt::temp!(t_1, String16);
                toProtocolString(
                    t_1.p(),
                    Self::isolate(this),
                    ScriptOrigin::ResourceName(&raw const origin).v8_As_const_432_fa655::<String_>(),
                );
                String16::v8_inspector_op_assign_String16_ref_3cee2(url, t_1.live());
            }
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
            toStringView(url),
            Message::GetLineNumber(Local::<Message>::op_arrow(&raw const message), context).FromMaybe(&0) as u32,
            Message::GetStartColumn(Local::<Message>::op_arrow(&raw const message)).wrapping_add(1) as u32,
            unique_ptr_V8StackTrace::__Cr_new_T_192_5224d::<V8StackTraceImpl>(
                &mut rt::scoped(Self::createStackTrace(
                    this,
                    Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message)),
                ))
                .0,
            ),
            ScriptOrigin::ScriptId(&raw const origin),
        );
    }

    /// v8::debug::DebugEventListener implementation.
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

    pub unsafe fn currentAsyncParent(this: *mut Self) -> shared_ptr<AsyncStackTrace, *mut AsyncStackTrace> {
        if vector_shared_ptr_AsyncStackTrace::empty(&raw const (*this).m_currentAsyncParent) {
            shared_ptr::<AsyncStackTrace, *mut AsyncStackTrace>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<
                rt::c_void,
            >())
        } else {
            shared_ptr::<AsyncStackTrace, *mut AsyncStackTrace>::__Cr_new_T_d58d3(
                *vector_shared_ptr_AsyncStackTrace::back(&raw mut (*this).m_currentAsyncParent),
            )
        }
    }

    pub unsafe fn currentExternalParent(this: *mut Self) -> V8StackTraceId {
        if vector_V8StackTraceId::empty(&raw const (*this).m_currentExternalParent) {
            rt::local!(v_1, V8StackTraceId);
            V8StackTraceId::ctor(v_1);
            *v_1
        } else {
            *vector_V8StackTraceId::back(&raw mut (*this).m_currentExternalParent)
        }
    }

    pub unsafe fn getTargetScopes(
        this: *mut Self,
        context: Local<Context>,
        value: Local<Value>,
        kind: V8Debugger_ScopeTargetKind,
    ) -> MaybeLocal<Value> {
        let mut iterator = unique_ptr_ScopeIterator::new_157();
        let _iterator = rt::guard(&raw mut iterator);
        let mut generator_function = Local::<Function>::new();
        match kind {
            Self::FUNCTION => {
                unique_ptr_ScopeIterator::op_assign_unique_ptr_ScopeIterator_ref(
                    &raw mut iterator,
                    &mut rt::scoped(ScopeIterator::CreateForFunction(
                        (*this).m_isolate,
                        value.v8_As_const_432_fa655::<Function>(),
                    ))
                    .0,
                );
            }
            Self::GENERATOR => {
                let generatorObject = GeneratorObject::Cast(value);
                if !GeneratorObject::IsSuspended(Local::<GeneratorObject>::op_arrow(&raw const generatorObject)) {
                    return MaybeLocal::<Value>::new();
                }
                generator_function =
                    GeneratorObject::Function(Local::<GeneratorObject>::op_arrow(&raw const generatorObject));
                unique_ptr_ScopeIterator::op_assign_unique_ptr_ScopeIterator_ref(
                    &raw mut iterator,
                    &mut rt::scoped(ScopeIterator::CreateForGeneratorObject(
                        (*this).m_isolate,
                        value.v8_As_const_432_fa655::<Object>(),
                    ))
                    .0,
                );
            }
            _ => {}
        }
        if !iterator.to_bool() {
            return MaybeLocal::<Value>::new();
        }
        let result = Array::New((*this).m_isolate, 0);
        if !Object::SetPrototype(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Primitive>(Null((*this).m_isolate)),
        )
        .FromMaybe(&false)
        {
            return MaybeLocal::<Value>::new();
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
                if ((**(this_2 as *const *const ScopeIterator_vtable)).GetType)(this_2) != ScopeIterator::ScopeTypeLocal
                    && {
                        let this_3 = iterator.op_arrow();
                        ((**(this_3 as *const *const ScopeIterator_vtable)).GetVariableInfo)(this_3)
                    } == scope_iterator_variable_info::kEmpty
                {
                    break 'next;
                }
                let scope = Object::New((*this).m_isolate);
                if !Self::addInternalObject(this, context, scope, v8_internal_value_type::kScope) {
                    return MaybeLocal::<Value>::new();
                }
                rt::local!(nameSuffix, String16);
                toProtocolStringWithTypeCheck(nameSuffix, (*this).m_isolate, {
                    let this_4 = iterator.op_arrow();
                    ((**(this_4 as *const *const ScopeIterator_vtable)).GetFunctionDebugName)(this_4)
                });
                let _nameSuffix = rt::guard(nameSuffix);
                rt::local!(description, String16);
                String16::ctor(description);
                let _description = rt::guard(description);
                if String16::length(nameSuffix) != 0 {
                    {
                        rt::temp!(t_6, String16);
                        rt::temp!(t_7, String16);
                        rt::temp!(t_5, String16);
                        String16::op_add(
                            t_5.p(),
                            {
                                op_add(t_6.p(), c" (".as_ptr(), nameSuffix);
                                t_6.live()
                            },
                            {
                                String16::ctor_i8_ptr(t_7.p(), c")".as_ptr());
                                t_7.live()
                            },
                        );
                        String16::v8_inspector_op_assign_String16_ref_3cee2(nameSuffix, t_5.live());
                    }
                }
                let this_8 = iterator.op_arrow();
                match ((**(this_8 as *const *const ScopeIterator_vtable)).GetType)(this_8) {
                    ScopeIterator::ScopeTypeGlobal => {
                        rt::temp!(t_9, String16);
                        op_add(t_9.p(), c"Global".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_9.live());
                    }
                    ScopeIterator::ScopeTypeLocal => {
                        rt::temp!(t_10, String16);
                        op_add(t_10.p(), c"Local".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_10.live());
                    }
                    ScopeIterator::ScopeTypeWith => {
                        rt::temp!(t_11, String16);
                        op_add(t_11.p(), c"With Block".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_11.live());
                    }
                    ScopeIterator::ScopeTypeClosure => {
                        rt::temp!(t_12, String16);
                        op_add(t_12.p(), c"Closure".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_12.live());
                    }
                    ScopeIterator::ScopeTypeCatch => {
                        rt::temp!(t_13, String16);
                        op_add(t_13.p(), c"Catch".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_13.live());
                    }
                    ScopeIterator::ScopeTypeBlock => {
                        rt::temp!(t_14, String16);
                        op_add(t_14.p(), c"Block".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_14.live());
                    }
                    ScopeIterator::ScopeTypeScript => {
                        rt::temp!(t_15, String16);
                        op_add(t_15.p(), c"Script".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_15.live());
                    }
                    ScopeIterator::ScopeTypeEval => {
                        rt::temp!(t_16, String16);
                        op_add(t_16.p(), c"Eval".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_16.live());
                    }
                    ScopeIterator::ScopeTypeModule => {
                        rt::temp!(t_17, String16);
                        op_add(t_17.p(), c"Module".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_17.live());
                    }
                    ScopeIterator::ScopeTypeWasmExpressionStack => {
                        rt::temp!(t_18, String16);
                        op_add(t_18.p(), c"Wasm Expression Stack".as_ptr(), nameSuffix);
                        String16::v8_inspector_op_assign_String16_ref_3cee2(description, t_18.live());
                    }
                    _ => {}
                }
                let this_19 = iterator.op_arrow();
                let object: Local<Object> = ((**(this_19 as *const *const ScopeIterator_vtable)).GetObject)(this_19);
                createDataProperty_Local_Object(
                    context,
                    scope,
                    Local::<Name>::new_T_373::<String_>(toV8StringInternalized(
                        (*this).m_isolate,
                        c"description".as_ptr(),
                    )),
                    Local::<Value>::new_T_373::<String_>(toV8String((*this).m_isolate, description)),
                );
                createDataProperty_Local_Object(
                    context,
                    scope,
                    Local::<Name>::new_T_373::<String_>(toV8StringInternalized((*this).m_isolate, c"object".as_ptr())),
                    Local::<Value>::new_T_373::<Object>(object),
                );
                createDataProperty(
                    context,
                    result,
                    Array::Length(Local::<Array>::op_arrow(&raw const result)) as i32,
                    Local::<Value>::new_T_373::<Object>(scope),
                );
            }
            V8Debugger_getTargetScopes_Lambda::call(&raw const advance);
        }
        if !Self::addInternalObject(
            this,
            context,
            Local::<Object>::new_T_373::<Array>(result),
            v8_internal_value_type::kScopeList,
        ) {
            return MaybeLocal::<Value>::new();
        }
        MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Array>(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Debugger_getTargetScopes_Lambda {
    pub generator_function: *mut Local<Function>,
    pub iterator: *mut unique_ptr_ScopeIterator,
    pub this_: *mut V8Debugger,
}

impl V8Debugger_getTargetScopes_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !(*(*this).generator_function).base.base.IsEmpty() && {
            let this_1 = (*(*this).iterator).op_arrow();
            ((**(this_1 as *const *const ScopeIterator_vtable)).GetType)(this_1)
        } == ScopeIterator::ScopeTypeLocal
        {
            unique_ptr_ScopeIterator::op_assign_unique_ptr_ScopeIterator_ref(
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
        context: Local<Context>,
        function: Local<Function>,
    ) -> MaybeLocal<Value> {
        Self::getTargetScopes(this, context, Local::<Value>::new_T_373::<Function>(function), Self::FUNCTION)
    }

    pub unsafe fn generatorScopes(
        this: *mut Self,
        context: Local<Context>,
        generator: Local<Value>,
    ) -> MaybeLocal<Value> {
        Self::getTargetScopes(this, context, generator, Self::GENERATOR)
    }

    pub unsafe fn collectionsEntries(
        this: *mut Self,
        context: Local<Context>,
        collection: Local<Value>,
    ) -> MaybeLocal<Array> {
        let isolate = Isolate::GetCurrent();
        let mut entries = Local::<Array>::new();
        let mut isKeyValue = false;
        if !Value::IsObject(Local::<Value>::op_arrow(&raw const collection))
            || !MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
                &Object::PreviewEntries(
                    Local::<Object>::op_arrow(&collection.v8_As_const_432_fa655::<Object>()),
                    &raw mut isKeyValue,
                ),
                &raw mut entries,
            )
        {
            return MaybeLocal::<Array>::new();
        }
        let wrappedEntries = Array::New(isolate, 0);
        rt::check!(
            !isKeyValue || Array::Length(Local::<Array>::op_arrow(&raw const wrappedEntries)) % 2 == 0,
            V8_Fatal,
            c"!isKeyValue || wrappedEntries->Length() % 2 == 0"
        );
        if !Object::SetPrototype(
            Local::<Array>::op_arrow(&raw const wrappedEntries) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Primitive>(Null(isolate)),
        )
        .FromMaybe(&false)
        {
            return MaybeLocal::<Array>::new();
        }
        let mut i: u32 = 0;
        while i < Array::Length(Local::<Array>::op_arrow(&raw const entries)) {
            'next: {
                let mut item = Local::<Value>::new();
                if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get(Local::<Array>::op_arrow(&raw const entries) as *mut Object, context, i),
                    &raw mut item,
                ) {
                    break 'next;
                }
                let mut value = Local::<Value>::new();
                if isKeyValue
                    && !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                        &Object::Get(
                            Local::<Array>::op_arrow(&raw const entries) as *mut Object,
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
                    Local::<Object>::op_arrow(&raw const wrapper),
                    context,
                    Local::<Value>::new_T_373::<Primitive>(Null(isolate)),
                )
                .FromMaybe(&false)
                {
                    break 'next;
                }
                createDataProperty_Local_Object(
                    context,
                    wrapper,
                    Local::<Name>::new_T_373::<String_>(toV8StringInternalized(
                        isolate,
                        if isKeyValue { c"key".as_ptr() } else { c"value".as_ptr() },
                    )),
                    item,
                );
                if isKeyValue {
                    createDataProperty_Local_Object(
                        context,
                        wrapper,
                        Local::<Name>::new_T_373::<String_>(toV8StringInternalized(isolate, c"value".as_ptr())),
                        value,
                    );
                }
                if !Self::addInternalObject(this, context, wrapper, v8_internal_value_type::kEntry) {
                    break 'next;
                }
                createDataProperty(
                    context,
                    wrappedEntries,
                    Array::Length(Local::<Array>::op_arrow(&raw const wrappedEntries)) as i32,
                    Local::<Value>::new_T_373::<Object>(wrapper),
                );
            }
            i = i.wrapping_add(if isKeyValue { 2i32 } else { 1i32 } as u32);
        }
        MaybeLocal::<Array>::v8_new_T_741_65e77(wrappedEntries)
    }

    pub unsafe fn privateMethods(
        this: *mut Self,
        context: Local<Context>,
        receiver: Local<Value>,
    ) -> MaybeLocal<Array> {
        if !Value::IsObject(Local::<Value>::op_arrow(&raw const receiver)) {
            return MaybeLocal::<Array>::new();
        }
        let isolate = Isolate::GetCurrent();
        let mut names = LocalVector::<Value>::new(isolate);
        let _names = rt::guard(&raw mut names);
        let mut values = LocalVector::<Value>::new(isolate);
        let _values = rt::guard(&raw mut values);
        let filter = private_member_filter::kPrivateMethods;
        if !GetPrivateMembers(
            context,
            receiver.v8_As_const_432_fa655::<Object>(),
            filter,
            &raw mut names,
            &raw mut values,
        ) || LocalVector::<Value>::empty(&raw const names)
        {
            return MaybeLocal::<Array>::new();
        }
        let result = Array::New(isolate, 0);
        if !Object::SetPrototype(
            Local::<Array>::op_arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Primitive>(Null(isolate)),
        )
        .FromMaybe(&false)
        {
            return MaybeLocal::<Array>::new();
        }
        let mut i: u32 = 0;
        while (i as usize) < LocalVector::<Value>::size(&raw const names) {
            'next: {
                let name = *LocalVector::<Value>::op_index(&raw mut names, i as usize);
                let value = *LocalVector::<Value>::op_index(&raw mut values, i as usize);
                let wrapper = Object::New(isolate);
                if !Object::SetPrototype(
                    Local::<Object>::op_arrow(&raw const wrapper),
                    context,
                    Local::<Value>::new_T_373::<Primitive>(Null(isolate)),
                )
                .FromMaybe(&false)
                {
                    break 'next;
                }
                createDataProperty_Local_Object(
                    context,
                    wrapper,
                    Local::<Name>::new_T_373::<String_>(toV8StringInternalized(isolate, c"name".as_ptr())),
                    name,
                );
                createDataProperty_Local_Object(
                    context,
                    wrapper,
                    Local::<Name>::new_T_373::<String_>(toV8StringInternalized(isolate, c"value".as_ptr())),
                    value,
                );
                if !Self::addInternalObject(this, context, wrapper, v8_internal_value_type::kPrivateMethod) {
                    break 'next;
                }
                createDataProperty(
                    context,
                    result,
                    Array::Length(Local::<Array>::op_arrow(&raw const result)) as i32,
                    Local::<Value>::new_T_373::<Object>(wrapper),
                );
            }
            i = i.wrapping_add(1);
        }
        if !Self::addInternalObject(
            this,
            context,
            Local::<Object>::new_T_373::<Array>(result),
            v8_internal_value_type::kPrivateMethodList,
        ) {
            return MaybeLocal::<Array>::new();
        }
        MaybeLocal::<Array>::v8_new_T_741_65e77(result)
    }

    pub unsafe fn internalProperties(
        this: *mut Self,
        context: Local<Context>,
        value: Local<Value>,
    ) -> MaybeLocal<Array> {
        let mut properties = Local::<Array>::new();
        if !MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
            &GetInternalProperties((*this).m_isolate, value),
            &raw mut properties,
        ) {
            return MaybeLocal::<Array>::new();
        }
        let mut entries = Local::<Array>::new();
        if MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
            &Self::collectionsEntries(this, context, value),
            &raw mut entries,
        ) {
            createDataProperty(
                context,
                properties,
                Array::Length(Local::<Array>::op_arrow(&raw const properties)) as i32,
                Local::<Value>::new_T_373::<String_>(toV8StringInternalized(
                    (*this).m_isolate,
                    c"[[Entries]]".as_ptr(),
                )),
            );
            createDataProperty(
                context,
                properties,
                Array::Length(Local::<Array>::op_arrow(&raw const properties)) as i32,
                Local::<Value>::new_T_373::<Array>(entries),
            );
        }
        if Value::IsGeneratorObject(Local::<Value>::op_arrow(&raw const value)) {
            let mut scopes = Local::<Value>::new();
            if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Self::generatorScopes(this, context, value),
                &raw mut scopes,
            ) {
                createDataProperty(
                    context,
                    properties,
                    Array::Length(Local::<Array>::op_arrow(&raw const properties)) as i32,
                    Local::<Value>::new_T_373::<String_>(toV8StringInternalized(
                        (*this).m_isolate,
                        c"[[Scopes]]".as_ptr(),
                    )),
                );
                createDataProperty(
                    context,
                    properties,
                    Array::Length(Local::<Array>::op_arrow(&raw const properties)) as i32,
                    scopes,
                );
            }
        }
        if Value::IsFunction(Local::<Value>::op_arrow(&raw const value)) {
            let function = value.v8_As_const_432_fa655::<Function>();
            let mut scopes = Local::<Value>::new();
            if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Self::functionScopes(this, context, function),
                &raw mut scopes,
            ) {
                createDataProperty(
                    context,
                    properties,
                    Array::Length(Local::<Array>::op_arrow(&raw const properties)) as i32,
                    Local::<Value>::new_T_373::<String_>(toV8StringInternalized(
                        (*this).m_isolate,
                        c"[[Scopes]]".as_ptr(),
                    )),
                );
                createDataProperty(
                    context,
                    properties,
                    Array::Length(Local::<Array>::op_arrow(&raw const properties)) as i32,
                    scopes,
                );
            }
        }
        let mut private_methods = Local::<Array>::new();
        if MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
            &Self::privateMethods(this, context, value),
            &raw mut private_methods,
        ) {
            createDataProperty(
                context,
                properties,
                Array::Length(Local::<Array>::op_arrow(&raw const properties)) as i32,
                Local::<Value>::new_T_373::<String_>(toV8StringInternalized(
                    (*this).m_isolate,
                    c"[[PrivateMethods]]".as_ptr(),
                )),
            );
            createDataProperty(
                context,
                properties,
                Array::Length(Local::<Array>::op_arrow(&raw const properties)) as i32,
                Local::<Value>::new_T_373::<Array>(private_methods),
            );
        }
        MaybeLocal::<Array>::v8_new_T_741_65e77(properties)
    }

    pub unsafe fn queryObjects(this: *mut Self, context: Local<Context>, prototype: Local<Object>) -> Local<Array> {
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
        rt::local!(microtasksScope, MicrotasksScope);
        MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(microtasksScope);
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
                Local::<Value>::new_T_373::<Object>(PersistentBase::<Object>::Get(
                    vector_Global_Object::op_index(&raw mut v8_objects, i) as *const PersistentBase<Object>,
                    isolate,
                )),
            );
            i = i.wrapping_add(1);
        }
        resultArray
    }

    pub unsafe fn createStackTrace(this: *mut Self, v8StackTrace: Local<StackTrace>) -> unique_ptr_V8StackTraceImpl {
        V8StackTraceImpl::create(this, v8StackTrace, V8StackTraceImpl::kDefaultMaxCallStackSizeToCapture)
    }

    pub unsafe fn setAsyncCallStackDepth(this: *mut Self, agent: *mut V8DebuggerAgentImpl, depth: i32) {
        if depth <= 0 {
            unordered_map_V8DebuggerAgentImpl_ptr_i32::__Cr_erase_T_053dd(
                &raw mut (*this).m_maxAsyncCallStackDepthMap,
                &raw const agent,
            );
        } else {
            *unordered_map_V8DebuggerAgentImpl_ptr_i32::__Cr_op_index_T_60a4f(
                &raw mut (*this).m_maxAsyncCallStackDepthMap,
                &raw const agent,
            ) = depth;
        }
        let mut maxAsyncCallStackDepth: i32 = 0;
        let mut begin_1 =
            unordered_map_V8DebuggerAgentImpl_ptr_i32::begin(&raw mut (*this).m_maxAsyncCallStackDepthMap);
        let end_1 = unordered_map_V8DebuggerAgentImpl_ptr_i32::end(&raw mut (*this).m_maxAsyncCallStackDepthMap);
        while !__Cr_op_eq_T_T_95895::<*mut V8DebuggerAgentImpl, i32>(begin_1, end_1) {
            let pair = begin_1.op_deref() as *const pair<*mut V8DebuggerAgentImpl, i32>;
            if (*pair).second > maxAsyncCallStackDepth {
                maxAsyncCallStackDepth = (*pair).second;
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_92b2>>::op_inc(&raw mut begin_1);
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
            unordered_map_V8RuntimeAgentImpl_ptr_i32::__Cr_erase_T_053dd(
                &raw mut (*this).m_maxCallStackSizeToCaptureMap,
                &raw const agent,
            );
        } else {
            *unordered_map_V8RuntimeAgentImpl_ptr_i32::__Cr_op_index_T_60a4f(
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
            while !__Cr_op_eq_T_T_95895::<*mut V8RuntimeAgentImpl, i32>(begin_1, end_1) {
                let pair = begin_1.op_deref() as *const pair<*mut V8RuntimeAgentImpl, i32>;
                if (*this).m_maxCallStackSizeToCapture < (*pair).second {
                    (*this).m_maxCallStackSizeToCapture = (*pair).second;
                }
                __hash_map_iterator::<__hash_iterator<*mut __hash_node_d9d0>>::op_inc(&raw mut begin_1);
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
        asyncParent: *mut shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>,
        externalParent: *mut V8StackTraceId,
    ) {
        let it = unordered_map_i32_weak_ptr_AsyncStackTrace::__Cr_find_i32_ref_const_38bc7(
            &raw const (*this).m_asyncParents,
            &raw const stackTraceId,
        );
        if !__Cr_op_eq_T_T_7a4cb::<i32, weak_ptr<AsyncStackTrace>>(
            it,
            unordered_map_i32_weak_ptr_AsyncStackTrace::end_const(&raw const (*this).m_asyncParents),
        ) {
            shared_ptr::<AsyncStackTrace, *mut AsyncStackTrace>::__Cr_op_assign_T_9eac1(
                asyncParent,
                &mut rt::scoped(weak_ptr::<AsyncStackTrace>::lock(&raw const (*it.op_arrow()).second)).0,
            );
            if (*asyncParent).__Cr_to_bool_const_8afed() && AsyncStackTrace::isEmpty((*asyncParent).op_arrow()) {
                shared_ptr::<AsyncStackTrace, *mut AsyncStackTrace>::__Cr_op_assign_T_9eac1(
                    asyncParent,
                    &mut rt::scoped(weak_ptr::<AsyncStackTrace>::lock(
                        &rt::scoped(AsyncStackTrace::parent((*asyncParent).op_arrow())).0,
                    ))
                    .0,
                );
            }
        } else {
            let externalIt = find_if_b064(
                deque_pair_i32_V8StackTraceId::begin_const::<12>(&raw const (*this).m_externalParents),
                deque_pair_i32_V8StackTraceId::end_const::<12>(&raw const (*this).m_externalParents),
                V8Debugger_asyncParentFor_Lambda { stackTraceId },
            );
            if !__Cr_op_eq_T_T_74c59::<pair<i32, V8StackTraceId>>(
                externalIt,
                deque_pair_i32_V8StackTraceId::end_const::<12>(&raw const (*this).m_externalParents),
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
    pub unsafe fn call_pair_i32_V8StackTraceId(this: *const Self, p: *const pair<i32, V8StackTraceId>) -> bool {
        (*p).first == (*this).stackTraceId
    }
}

impl V8Debugger {
    pub unsafe fn stackTraceFor(
        this: *mut Self,
        contextGroupId: i32,
        id: *const V8StackTraceId,
    ) -> shared_ptr<AsyncStackTrace, *mut AsyncStackTrace> {
        if !op_eq_isize_isize_isize_isize(
            V8DebuggerId::pair(&Self::debuggerIdFor(this, contextGroupId)),
            (*id).debugger_id,
        ) {
            return shared_ptr::<AsyncStackTrace, *mut AsyncStackTrace>::__Cr_new_mutrtcvoid_870db(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let it = unordered_map_usize_weak_ptr_AsyncStackTrace::__Cr_find_usize_ref_d1561(
            &raw mut (*this).m_storedStackTraces,
            &raw const (*id).id,
        );
        if __Cr_op_eq_T_T_95895::<usize, weak_ptr<AsyncStackTrace>>(
            it,
            unordered_map_usize_weak_ptr_AsyncStackTrace::end(&raw mut (*this).m_storedStackTraces),
        ) {
            return shared_ptr::<AsyncStackTrace, *mut AsyncStackTrace>::__Cr_new_mutrtcvoid_870db(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        weak_ptr::<AsyncStackTrace>::lock(&raw const (*it.op_arrow()).second)
    }

    pub unsafe fn storeCurrentStackTrace(this: *mut Self, description: *const StringView) -> V8StackTraceId {
        if (*this).m_maxAsyncCallStackDepth == 0 {
            return {
                rt::local!(v_1, V8StackTraceId);
                V8StackTraceId::ctor(v_1);
                *v_1
            };
        }
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let contextGroupId = Self::currentContextGroupId(this);
        if contextGroupId == 0 {
            return {
                rt::local!(v_2, V8StackTraceId);
                V8StackTraceId::ctor(v_2);
                *v_2
            };
        }
        let kDontSkipFrames: i32 = 0;
        let mut asyncStack: shared_ptr<AsyncStackTrace, *mut AsyncStackTrace> = {
            rt::temp!(t_3, String16);
            toString16(t_3.p(), description);
            AsyncStackTrace::capture(this, t_3.live(), kDontSkipFrames)
        };
        let _asyncStack = rt::guard(&raw mut asyncStack);
        if !asyncStack.__Cr_to_bool_const_8afed() {
            return {
                rt::local!(v_4, V8StackTraceId);
                V8StackTraceId::ctor(v_4);
                *v_4
            };
        }
        let id = AsyncStackTrace::store(
            this,
            shared_ptr::<AsyncStackTrace, *mut AsyncStackTrace>::__Cr_new_T_d58d3(asyncStack),
        );
        list_shared_ptr_AsyncStackTrace::push_back_shared_ptr_AsyncStackTrace_ref(
            &raw mut (*this).m_allAsyncStacks,
            &raw mut asyncStack,
        );
        Self::collectOldAsyncStacksIfNeeded(this);
        let shouldPause = (*this).m_pauseOnAsyncCall && contextGroupId == (*this).m_targetContextGroupId;
        if shouldPause {
            (*this).m_pauseOnAsyncCall = false;
            ClearStepping((*this).m_isolate); // Cancel step into.
        }
        {
            let mut t_6 = rt::room!(V8DebuggerId);
            {
                rt::local!(v_5, V8StackTraceId);
                t_6 = Self::debuggerIdFor(this, contextGroupId);
                V8StackTraceId::ctor_usize_pair_isize_isize_bool(
                    v_5,
                    id,
                    V8DebuggerId::pair(&raw const t_6),
                    shouldPause,
                );
                *v_5
            }
        }
    }

    pub unsafe fn storeStackTrace(
        this: *mut Self,
        mut asyncStack: shared_ptr<AsyncStackTrace, *mut AsyncStackTrace>,
    ) -> usize {
        let _asyncStack = rt::guard(&raw mut asyncStack);
        (*this).m_lastStackTraceId = (*this).m_lastStackTraceId.wrapping_add(1);
        let id = (*this).m_lastStackTraceId;
        weak_ptr::<AsyncStackTrace>::op_assign_1228(
            unordered_map_usize_weak_ptr_AsyncStackTrace::__Cr_op_index_usize_ref_9979c(
                &raw mut (*this).m_storedStackTraces,
                &raw const id,
            ),
            asyncStack,
        );
        id
    }

    pub unsafe fn externalAsyncTaskStarted(this: *mut Self, parent: *const V8StackTraceId) {
        if (*this).m_maxAsyncCallStackDepth == 0 || V8StackTraceId::IsInvalid(parent) {
            return;
        }
        vector_V8StackTraceId::push_back_V8StackTraceId_ref(&raw mut (*this).m_currentExternalParent, parent);
        vector_shared_ptr_AsyncStackTrace::__Cr_emplace_back_1091_4a970(&raw mut (*this).m_currentAsyncParent);
        vector_void_ptr::__Cr_push_back_T_780bf(&raw mut (*this).m_currentTasks, (*parent).id as *mut rt::c_void);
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
        vector_V8StackTraceId::__Cr_pop_back_a6347(&raw mut (*this).m_currentExternalParent);
        vector_shared_ptr_AsyncStackTrace::__Cr_pop_back_24bd9(&raw mut (*this).m_currentAsyncParent);
        vector_void_ptr::__Cr_pop_back_a6347(&raw mut (*this).m_currentTasks);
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
        let mut asyncStack: shared_ptr<AsyncStackTrace, *mut AsyncStackTrace> = {
            rt::temp!(t_1, String16);
            toString16(t_1.p(), taskName);
            AsyncStackTrace::capture(this, t_1.live(), skipFrameCount)
        };
        let _asyncStack = rt::guard(&raw mut asyncStack);
        if asyncStack.__Cr_to_bool_const_8afed() {
            weak_ptr::<AsyncStackTrace>::op_assign_1228(
                unordered_map_void_ptr_c863::op_index_void_ptr_ref(&raw mut (*this).m_asyncTaskStacks, &raw const task),
                asyncStack,
            );
            if recurring {
                unordered_set_void_ptr::__Cr_insert_T_f4005(&raw mut (*this).m_recurringTasks, &raw const task);
            }
            list_shared_ptr_AsyncStackTrace::push_back_shared_ptr_AsyncStackTrace_ref(
                &raw mut (*this).m_allAsyncStacks,
                &raw mut asyncStack,
            );
            Self::collectOldAsyncStacksIfNeeded(this);
        }
    }

    pub unsafe fn asyncTaskCanceledForStack(this: *mut Self, task: *mut rt::c_void) {
        if (*this).m_maxAsyncCallStackDepth == 0 {
            return;
        }
        unordered_map_void_ptr_c863::__Cr_erase_T_f8bb9(&raw mut (*this).m_asyncTaskStacks, &raw const task);
        unordered_set_void_ptr::__Cr_erase_T_df66b(&raw mut (*this).m_recurringTasks, &raw const task);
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
        vector_void_ptr::__Cr_push_back_T_7444b(&raw mut (*this).m_currentTasks, task);
        let stackIt =
            unordered_map_void_ptr_c863::__Cr_find_T_b8631(&raw mut (*this).m_asyncTaskStacks, &raw const task);
        if !__Cr_op_eq_T_T_95895::<*mut rt::c_void, weak_ptr<AsyncStackTrace>>(
            stackIt,
            unordered_map_void_ptr_c863::end(&raw mut (*this).m_asyncTaskStacks),
        ) && !(*stackIt.op_arrow()).second.expired()
        {
            let mut stack =
                shared_ptr::<AsyncStackTrace, *mut AsyncStackTrace>::new_T_424((*stackIt.op_arrow()).second);
            let _stack = rt::guard(&raw mut stack);
            vector_shared_ptr_AsyncStackTrace::__Cr_push_back_T_83bbd(
                &raw mut (*this).m_currentAsyncParent,
                &raw const stack,
            );
        } else {
            vector_shared_ptr_AsyncStackTrace::__Cr_emplace_back_1091_4a970(&raw mut (*this).m_currentAsyncParent);
        }
        vector_V8StackTraceId::__Cr_emplace_back_1091_540c5(&raw mut (*this).m_currentExternalParent);
    }

    pub unsafe fn asyncTaskFinishedForStack(this: *mut Self, task: *mut rt::c_void) {
        if (*this).m_maxAsyncCallStackDepth == 0 {
            return;
        }
        // We could start instrumenting half way and the stack is empty.
        if vector_void_ptr::empty(&raw const (*this).m_currentTasks) {
            return;
        }
        vector_void_ptr::__Cr_pop_back_a6347(&raw mut (*this).m_currentTasks);
        vector_shared_ptr_AsyncStackTrace::__Cr_pop_back_24bd9(&raw mut (*this).m_currentAsyncParent);
        vector_V8StackTraceId::__Cr_pop_back_a6347(&raw mut (*this).m_currentExternalParent);
        if __Cr_op_eq_T_T_6fbb5::<*mut rt::c_void, *mut rt::c_void>(
            unordered_set_void_ptr::__Cr_find_T_1e7fb(&raw mut (*this).m_recurringTasks, &raw const task),
            unordered_set_void_ptr::__Cr_end_58833(&raw mut (*this).m_recurringTasks),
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
        ClearStepping((*this).m_isolate); // Cancel step into.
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
        if async_stack.__Cr_to_bool_const_8afed() {
            unordered_map_i32_weak_ptr_AsyncStackTrace::emplace_i32_ref_df01(
                &raw mut (*this).m_asyncParents,
                &raw mut id,
                &raw mut async_stack,
            );
        }
        let mut externalParent = Self::currentExternalParent(this);
        if !V8StackTraceId::IsInvalid(&raw const externalParent) {
            deque_pair_i32_V8StackTraceId::__Cr_push_back_T_27f41::<12>(
                &raw mut (*this).m_externalParents,
                &mut __Cr_make_pair_T_T_525_01d95::<i32, V8StackTraceId>(id, &raw mut externalParent),
            );
        }
    }

    pub unsafe fn allAsyncTasksCanceled(this: *mut Self) {
        unordered_map_void_ptr_c863::__Cr_clear_d5206(&raw mut (*this).m_asyncTaskStacks);
        unordered_set_void_ptr::__Cr_clear_625cf(&raw mut (*this).m_recurringTasks);
        vector_shared_ptr_AsyncStackTrace::__Cr_clear_ba729(&raw mut (*this).m_currentAsyncParent);
        vector_V8StackTraceId::__Cr_clear_b473f(&raw mut (*this).m_currentExternalParent);
        vector_void_ptr::__Cr_clear_b473f(&raw mut (*this).m_currentTasks);
        vector_shared_ptr_AsyncStackTrace::__Cr_clear_ba729(&raw mut (*this).m_currentAsyncParent);
        deque_pair_i32_V8StackTraceId::__Cr_clear_e5b53::<12, 12>(&raw mut (*this).m_externalParents);
        list_shared_ptr_AsyncStackTrace::__Cr_clear_fdff8(&raw mut (*this).m_allAsyncStacks);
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
            return unique_ptr_V8StackTraceImpl::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut stackSize: i32 = 1;
        if fullStack {
            stackSize = V8StackTraceImpl::kDefaultMaxCallStackSizeToCapture;
        } else {
            {
                rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
                V8InspectorImpl::forEachSession((*this).m_inspector, contextGroupId, {
                    __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_3ecc7(t_1.p(), V8Debugger_captureStackTrace_Lambda { this_: this, stackSize: &raw mut stackSize });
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
        let halfOfLimitRoundedUp = ((*this).m_maxAsyncCallStacks / 2).wrapping_add((*this).m_maxAsyncCallStacks % 2);
        while list_shared_ptr_AsyncStackTrace::size(&raw const (*this).m_allAsyncStacks) > halfOfLimitRoundedUp {
            list_shared_ptr_AsyncStackTrace::__Cr_pop_front_6967a(&raw mut (*this).m_allAsyncStacks);
        }
        cleanupExpiredWeakPointers::<
            *mut rt::c_void,
            AsyncStackTrace,
            __Cr_hash_1c9ed<*mut rt::c_void>,
            __Cr_equal_to_7c429<*mut rt::c_void>,
        >(&raw mut (*this).m_asyncTaskStacks);
        cleanupExpiredWeakPointers::<
            V8Debugger_CachedStackFrameKey,
            StackFrame,
            V8Debugger_CachedStackFrameKey_Hash,
            V8Debugger_CachedStackFrameKey_Equal,
        >(&raw mut (*this).m_cachedStackFrames);
        cleanupExpiredWeakPointers::<i32, AsyncStackTrace, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>(
            &raw mut (*this).m_asyncParents,
        );
        cleanupExpiredWeakPointers::<usize, AsyncStackTrace, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>(
            &raw mut (*this).m_storedStackTraces,
        );
        let mut it = unordered_set_void_ptr::__Cr_begin_aca29(&raw mut (*this).m_recurringTasks);
        while __Cr_op_ne_T_T_abc4b::<*mut rt::c_void, *mut rt::c_void>(
            it,
            unordered_set_void_ptr::__Cr_end_58833(&raw mut (*this).m_recurringTasks),
        ) {
            if __Cr_op_eq_T_T_95895::<*mut rt::c_void, weak_ptr<AsyncStackTrace>>(
                unordered_map_void_ptr_c863::__Cr_find_T_b8631(&raw mut (*this).m_asyncTaskStacks, it.op_deref()),
                unordered_map_void_ptr_c863::end(&raw mut (*this).m_asyncTaskStacks),
            ) {
                it = unordered_set_void_ptr::__Cr_erase_T_f9d75(&raw mut (*this).m_recurringTasks, it);
            } else {
                __hash_const_iterator_a477::op_inc(&raw mut it);
            }
        }
        if deque_pair_i32_V8StackTraceId::size(&raw const (*this).m_externalParents) > kMaxExternalParents {
            let halfOfExternalParents =
                deque_pair_i32_V8StackTraceId::size(&raw const (*this).m_externalParents).wrapping_add(1) / 2;
            while deque_pair_i32_V8StackTraceId::size(&raw const (*this).m_externalParents) > halfOfExternalParents {
                deque_pair_i32_V8StackTraceId::__Cr_pop_front_def4d::<12>(&raw mut (*this).m_externalParents);
            }
        }
    }

    pub unsafe fn symbolize(
        this: *mut Self,
        v8Frame: Local<crate::include::v8_debug::StackFrame>,
    ) -> shared_ptr<StackFrame, *mut StackFrame> {
        let scriptId = crate::include::v8_debug::StackFrame::GetScriptId(
            Local::<crate::include::v8_debug::StackFrame>::op_arrow(&raw const v8Frame),
        );
        let mut location = crate::include::v8_debug::StackFrame::GetLocation(Local::<
            crate::include::v8_debug::StackFrame,
        >::op_arrow(&raw const v8Frame));
        let lineNumber = crate::include::v8_script::Location::GetLineNumber(&raw mut location);
        let columnNumber = crate::include::v8_script::Location::GetColumnNumber(&raw mut location);
        let mut key = V8Debugger_CachedStackFrameKey { scriptId, lineNumber, columnNumber };
        rt::local!(functionName, String16);
        toProtocolString(
            functionName,
            Self::isolate(this),
            crate::include::v8_debug::StackFrame::GetFunctionName(
                Local::<crate::include::v8_debug::StackFrame>::op_arrow(&raw const v8Frame),
            ),
        );
        let _functionName = rt::guard(functionName);
        let it = unordered_map_b4ef::find_CachedStackFrameKey_ref(&raw mut (*this).m_cachedStackFrames, &raw const key);
        let mut stackFrame = shared_ptr::<StackFrame, *mut StackFrame>::__Cr_new_2f63b();
        let _stackFrame = rt::guard(&raw mut stackFrame);
        if !__Cr_op_eq_T_T_95895::<V8Debugger_CachedStackFrameKey, weak_ptr<StackFrame>>(
            it,
            unordered_map_b4ef::end(&raw mut (*this).m_cachedStackFrames),
        ) && (*shared_ptr::<StackFrame, *mut StackFrame>::__Cr_op_assign_T_9eac1(
            &raw mut stackFrame,
            &mut rt::scoped(weak_ptr::<StackFrame>::lock(&raw const (*it.op_arrow()).second)).0,
        ))
        .__Cr_to_bool_const_8afed()
        {
            if String16::op_eq(StackFrame::functionName(stackFrame.op_arrow()), functionName) {
                core::mem::forget(_stackFrame);
                return stackFrame;
            }
        }
        rt::local!(sourceURL, String16);
        toProtocolString(
            sourceURL,
            Self::isolate(this),
            crate::include::v8_debug::StackFrame::GetScriptNameOrSourceURL(
                Local::<crate::include::v8_debug::StackFrame>::op_arrow(&raw const v8Frame),
            ),
        );
        let _sourceURL = rt::guard(sourceURL);
        let hasSourceURLComment = Local::<String_>::op_ne(
            &crate::include::v8_debug::StackFrame::GetScriptName(
                Local::<crate::include::v8_debug::StackFrame>::op_arrow(&raw const v8Frame),
            ),
            &crate::include::v8_debug::StackFrame::GetScriptNameOrSourceURL(Local::<
                crate::include::v8_debug::StackFrame,
            >::op_arrow(&raw const v8Frame)),
        );
        let a_7 = crate::include::v8_debug::StackFrame::IsScriptOpaque(
            Local::<crate::include::v8_debug::StackFrame>::op_arrow(&raw const v8Frame),
        );
        shared_ptr::<StackFrame, *mut StackFrame>::__Cr_op_assign_T_9eac1(
            &raw mut stackFrame,
            &mut rt::scoped(make_shared_StackFrame_3693(
                functionName,
                scriptId,
                sourceURL,
                lineNumber,
                columnNumber,
                hasSourceURLComment,
                a_7,
            ))
            .0,
        );
        unordered_map_b4ef::emplace_2067(&raw mut (*this).m_cachedStackFrames, &raw mut key, &raw mut stackFrame);
        core::mem::forget(_stackFrame);
        stackFrame
    }

    pub unsafe fn setMaxAsyncTaskStacksForTest(this: *mut Self, limit: i32) {
        (*this).m_maxAsyncCallStacks = 0;
        Self::collectOldAsyncStacksIfNeeded(this);
        (*this).m_maxAsyncCallStacks = limit as usize;
    }

    pub unsafe fn debuggerIdFor(this: *mut Self, contextGroupId: i32) -> V8DebuggerId {
        let it = unordered_map_i32_V8DebuggerId::__Cr_find_i32_ref_9cb8f(
            &raw mut (*this).m_contextGroupIdToDebuggerId,
            &raw const contextGroupId,
        );
        if !__Cr_op_eq_T_T_95895::<i32, V8DebuggerId>(
            it,
            unordered_map_i32_V8DebuggerId::end(&raw mut (*this).m_contextGroupIdToDebuggerId),
        ) {
            return (*it.op_arrow()).second;
        }
        let debuggerId = V8DebuggerId::generate((*this).m_inspector);
        unordered_map_i32_V8DebuggerId::insert_pair_i32_V8DebuggerId_0___hash_map_const_iterator_5a17(
            &raw mut (*this).m_contextGroupIdToDebuggerId,
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_4254>>::__Cr_new_T_f60d3(it),
            &mut __Cr_make_pair_T_T_525_9be21::<i32, V8DebuggerId>(contextGroupId, debuggerId),
        );
        debuggerId
    }

    pub unsafe fn addInternalObject(
        this: *mut Self,
        context: Local<Context>,
        object: Local<Object>,
        type_: V8InternalValueType,
    ) -> bool {
        let contextId = InspectedContext::contextId_Local_Context(context);
        let mut inspectedContext = V8InspectorImpl::getContext((*this).m_inspector, contextId);
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        if inspectedContext.__Cr_to_bool_const_8afed() {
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
            rt::va!(unordered_set_void_ptr::__Cr_size_const_25261(&raw const (*this).m_recurringTasks)),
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
    pub additionalParameters: Global<Object>,
}

impl WrapSerializationOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).maxDepth = (*p1).maxDepth;
        Global::<Object>::ctor(&raw mut (*this).additionalParameters, &raw mut (*p1).additionalParameters);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).maxDepth = (*p1).maxDepth;
        Global::<Object>::op_assign(&raw mut (*this).additionalParameters, &raw mut (*p1).additionalParameters);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global::<Object>::dtor(&raw mut (*this).additionalParameters); }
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
    /// V8Debugger owns all the async stacks, while most of the other references
    /// are weak, which allows to collect some stacks when there are too many.
    pub m_allAsyncStacks: list_shared_ptr_AsyncStackTrace,
    pub m_maxAsyncCallStackDepthMap: unordered_map_V8DebuggerAgentImpl_ptr_i32,
    pub m_maxCallStackSizeToCaptureMap: unordered_map_V8RuntimeAgentImpl_ptr_i32,
    pub m_taskWithScheduledBreak: *mut rt::c_void,
    /// If any of the following three is true, we schedule pause on next JS
    /// execution using SetBreakOnNextFunctionCall.
    /// External async task.
    pub m_externalAsyncTaskPauseRequested: bool,
    /// Local async task.
    pub m_taskWithScheduledBreakPauseRequested: bool,
    /// setPauseOnNextCall API call.
    pub m_pauseOnNextCallRequested: bool,
    pub m_pauseOnExceptionsState: ExceptionBreakState,
    /// Whether we should pause on async call execution (if any) while stepping in.
    /// See Debugger.stepInto for details.
    pub m_pauseOnAsyncCall: bool,
    pub m_storedStackTraces: unordered_map_usize_weak_ptr_AsyncStackTrace,
    pub m_lastStackTraceId: usize,
    pub m_contextGroupIdToDebuggerId: unordered_map_i32_V8DebuggerId,
    pub m_terminateExecutionCallback: unique_ptr_TerminateExecutionCallback,
    pub m_terminateExecutionCallbackContext: Global<Context>,
    pub m_terminateExecutionCallbackMicrotaskQueue: BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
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

/// We cache symbolized stack frames by (scriptId,lineNumber,columnNumber)
/// to reduce memory pressure for huge web apps with lots of deep async
/// stacks.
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
