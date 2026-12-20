// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console.cc, src/inspector/v8-console.h

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::include::cppgc::allocation::{
    MakeGarbageCollected_026d, MakeGarbageCollected_Data_02d5, MakeGarbageCollected_TaskInfo_52ad,
};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMember_V8Console_93c9;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_inspector::{StringView, V8InspectorClient_vtable, V8InspectorSession_Inspectable_vtable};
use crate::include::v8_internal::TagRange;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::{
    DontEnum, None_, Object, Object_Wrappable, Object_WrapperTypeInfo, SideEffectType, side_effect_type,
};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Boolean, Name, Null, Primitive, PrimitiveArray, String_, Undefined, new_string_type};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference, TracedReferenceBase};
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_RemoteObject_46b3c, unique_ptr_DictionaryValue, unique_ptr_V8ConsoleMessage,
    unique_ptr_V8StackTraceImpl, unique_ptr_i8,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_to_array_T_584_52ebd;
use crate::lib::initializer_list::initializer_list_string_view;
use crate::lib::set::set_string_view;
use crate::lib::source_location::{__Cr_source_location___impl_value_f4547, source_location};
use crate::lib::span::span_const_Local_Value;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::common::globals::kMaxInt;
use crate::src::debug::debug_interface::{
    GetInspector, IsAPIFunctionWithSideEffects, RecordAsyncStackTaggingCreateTaskCall,
};
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::inspector::injected_script::InjectedScript;
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::{String16, String16Builder, op_add};
use crate::src::inspector::string_util::{
    toProtocolString, toProtocolStringWithTypeCheck, toV8String, toV8StringInternalized,
};
use crate::src::inspector::v8_console_message::{
    ConsoleAPIType, V8ConsoleMessage, V8ConsoleMessageStorage, console_api_type,
};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapOptions, WrapSerializationOptions, wrap_mode};
use crate::src::inspector::v8_debugger_agent_impl::{V8DebuggerAgentImpl, V8DebuggerAgentImpl_BreakpointSource};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::inspector::v8_value_utils::{createDataProperty, createDataProperty_Local_Object};
use crate::src::sandbox::cppheap_pointer_tag::{
    kInspectorCommandLineAPIDataTag, kInspectorCommandLineAPIScopeDataTag, kInspectorV8ConsoleTag,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;

pub unsafe fn consoleContextToString(ret: *mut String16, isolate: *mut Isolate, consoleContext: *const ConsoleContext) {
    if (*consoleContext).id() == 0 {
        String16::ctor(ret);
        return;
    }
    {
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        rt::temp!(t_1, String16);
        rt::temp!(t_4, String16);
        String16::op_add(
            t_1.p(),
            {
                toProtocolString(t_2.p(), isolate, (*consoleContext).name());
                t_2.live()
            },
            {
                String16::ctor_i8_ptr(t_3.p(), c"#".as_ptr());
                t_3.live()
            },
        );
        String16::op_add(ret, t_1.live(), {
            String16::fromInteger(t_4.p(), (*consoleContext).id());
            t_4.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleHelper {
    pub m_info: *const ConsoleCallArguments,
    pub m_consoleContext: *const ConsoleContext,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_inspectedContext: shared_ptr<InspectedContext, *mut InspectedContext>,
}

impl rt::Destroy for ConsoleHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConsoleHelper) { ConsoleHelper::dtor(this) }
}

impl ConsoleHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<InspectedContext, *mut InspectedContext>::dtor(&raw mut (*this).m_inspectedContext);
    }

    #[inline]
    pub unsafe fn new(
        info: *const ConsoleCallArguments,
        consoleContext: *const ConsoleContext,
        inspector: *mut V8InspectorImpl,
    ) -> Self {
        Self {
            m_info: info,
            m_consoleContext: consoleContext,
            m_inspector: inspector,
            m_inspectedContext: shared_ptr::<InspectedContext, *mut InspectedContext>::__Cr_new_2f63b(),
        }
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { V8InspectorImpl::isolate((*this).m_inspector) }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> { Isolate::GetCurrentContext(Self::isolate(this)) }

    #[inline]
    pub unsafe fn contextId(this: *const Self) -> i32 { InspectedContext::contextId_Local_Context(Self::context(this)) }

    #[inline]
    pub unsafe fn groupId(this: *const Self) -> i32 {
        V8InspectorImpl::contextGroupId((*this).m_inspector, Self::contextId(this))
    }

    #[inline]
    pub unsafe fn injectedScript(this: *mut Self, sessionId: i32) -> shared_ptr<InjectedScript, *mut InjectedScript> {
        shared_ptr::<InspectedContext, *mut InspectedContext>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).m_inspectedContext,
            &mut rt::scoped(V8InspectorImpl::getContext_i32(
                (*this).m_inspector,
                Self::groupId(this),
                Self::contextId(this),
            ))
            .0,
        );
        if !(*this).m_inspectedContext.__Cr_to_bool_const_8afed() {
            return shared_ptr::<InjectedScript, *mut InjectedScript>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        InspectedContext::getInjectedScript((*this).m_inspectedContext.op_arrow(), sessionId)
    }

    #[inline]
    pub unsafe fn session(this: *mut Self, sessionId: i32) -> *mut V8InspectorSessionImpl {
        V8InspectorImpl::sessionById((*this).m_inspector, Self::groupId(this), sessionId)
    }

    /// Returns the console message storage for the current context group, or
    /// nullptr if the current context is not (or no longer) associated with any
    /// context group. The latter can happen for example when user JavaScript
    /// (i.e. a `toString()` method on a label argument) causes the embedder to
    /// destroy the current context. In that case we must not create a storage
    /// for the (invalid) context group 0, since that would never be cleaned up.
    #[inline]
    pub unsafe fn consoleMessageStorage(this: *mut Self) -> *mut V8ConsoleMessageStorage {
        let contextGroupId = Self::groupId(this);
        if contextGroupId == 0 {
            return std::ptr::null_mut::<V8ConsoleMessageStorage>();
        }
        V8InspectorImpl::ensureConsoleMessageStorage((*this).m_inspector, contextGroupId)
    }

    #[inline]
    pub unsafe fn reportCall(this: *mut Self, type_: ConsoleAPIType) {
        if ConsoleCallArguments::Length((*this).m_info) == 0 {
            return;
        }
        let mut arguments = LocalVector::<Value>::new(Self::isolate(this));
        let _arguments = rt::guard(&raw mut arguments);
        LocalVector::<Value>::reserve(&raw mut arguments, ConsoleCallArguments::Length((*this).m_info) as usize);
        let mut i: i32 = 0;
        while i < ConsoleCallArguments::Length((*this).m_info) {
            LocalVector::<Value>::push_back(&raw mut arguments, ConsoleCallArguments::op_index((*this).m_info, i));
            i = i.wrapping_add(1);
        }
        Self::reportCall_span_const_Local_Value(
            this,
            type_,
            span_const_Local_Value::__Cr_new_T_465_33ddd(&raw mut arguments),
        );
    }

    #[inline]
    pub unsafe fn reportCallWithDefaultArgument(this: *mut Self, type_: ConsoleAPIType, message: *const String16) {
        let mut arguments = LocalVector::<Value>::new(Self::isolate(this));
        let _arguments = rt::guard(&raw mut arguments);
        LocalVector::<Value>::reserve(&raw mut arguments, ConsoleCallArguments::Length((*this).m_info) as usize);
        let mut i: i32 = 0;
        while i < ConsoleCallArguments::Length((*this).m_info) {
            LocalVector::<Value>::push_back(&raw mut arguments, ConsoleCallArguments::op_index((*this).m_info, i));
            i = i.wrapping_add(1);
        }
        if ConsoleCallArguments::Length((*this).m_info) == 0 {
            LocalVector::<Value>::push_back(
                &raw mut arguments,
                Local::<Value>::new_T_373::<String_>(toV8String(Self::isolate(this), message)),
            );
        }
        Self::reportCall_span_const_Local_Value(
            this,
            type_,
            span_const_Local_Value::__Cr_new_T_465_33ddd(&raw mut arguments),
        );
    }

    #[inline]
    pub unsafe fn reportCallAndReplaceFirstArgument(this: *mut Self, type_: ConsoleAPIType, message: *const String16) {
        let mut arguments = LocalVector::<Value>::new(Self::isolate(this));
        let _arguments = rt::guard(&raw mut arguments);
        LocalVector::<Value>::push_back(
            &raw mut arguments,
            Local::<Value>::new_T_373::<String_>(toV8String(Self::isolate(this), message)),
        );
        let mut i: i32 = 1;
        while i < ConsoleCallArguments::Length((*this).m_info) {
            LocalVector::<Value>::push_back(&raw mut arguments, ConsoleCallArguments::op_index((*this).m_info, i));
            i = i.wrapping_add(1);
        }
        Self::reportCall_span_const_Local_Value(
            this,
            type_,
            span_const_Local_Value::__Cr_new_T_465_33ddd(&raw mut arguments),
        );
    }

    #[inline]
    pub unsafe fn reportCallWithArgument(this: *mut Self, type_: ConsoleAPIType, message: *const String16) {
        let mut arguments = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<String_>(
            toV8String(Self::isolate(this), message),
        )]);
        Self::reportCall_span_const_Local_Value(
            this,
            type_,
            span_const_Local_Value::__Cr_new_T_456_96da9::<1>(&raw mut arguments),
        );
    }

    #[inline]
    pub unsafe fn reportCall_span_const_Local_Value(
        this: *mut Self,
        type_: ConsoleAPIType,
        arguments: span_const_Local_Value,
    ) {
        if Self::groupId(this) == 0 {
            return;
        }
        // Depending on the type of the console message, we capture only parts of
        // the stack trace, or no stack trace at all.
        let mut stackTrace = unique_ptr_V8StackTraceImpl::new_157();
        let _stackTrace = rt::guard(&raw mut stackTrace);
        match type_ {
            console_api_type::kTrace => {
                // The purpose of `console.trace()` is to output a stack trace to the
                // developer tools console, therefore we should always strive to
                // capture a full stack trace, even before any debugger is attached.
                unique_ptr_V8StackTraceImpl::op_assign_unique_ptr_V8StackTraceImpl_ref(
                    &raw mut stackTrace,
                    &mut rt::scoped(V8Debugger::captureStackTrace(
                        V8InspectorImpl::debugger((*this).m_inspector),
                        true,
                    ))
                    .0,
                );
            }
            console_api_type::kTimeEnd => {
                // The `console.time()` and `console.timeEnd()` APIs are meant for
                // performance investigations, and therefore it's important to reduce
                // the total overhead of these calls, but also make sure these APIs
                // have consistent performance overhead. In order to guarantee that,
                // we always capture only the top frame, otherwise the performance
                // characteristics of `console.timeEnd()` would differ based on the
                // current call depth, which would skew the results.
                //
                // See https://crbug.com/41433391 for more information.
                unique_ptr_V8StackTraceImpl::op_assign_unique_ptr_V8StackTraceImpl_ref(
                    &raw mut stackTrace,
                    &mut rt::scoped(V8StackTraceImpl::capture(V8InspectorImpl::debugger((*this).m_inspector), 1)).0,
                );
            }
            _ => {
                // All other APIs get a full stack trace only when the debugger is
                // attached, otherwise record only the top frame.
                unique_ptr_V8StackTraceImpl::op_assign_unique_ptr_V8StackTraceImpl_ref(
                    &raw mut stackTrace,
                    &mut rt::scoped(V8Debugger::captureStackTrace(
                        V8InspectorImpl::debugger((*this).m_inspector),
                        false,
                    ))
                    .0,
                );
            }
        }
        let mut message: unique_ptr_V8ConsoleMessage = {
            rt::temp!(t_2, String16);
            V8ConsoleMessage::createForConsoleAPI(
                Self::context(this),
                Self::contextId(this),
                Self::groupId(this),
                (*this).m_inspector,
                {
                    let this_1 = V8InspectorImpl::client((*this).m_inspector);
                    ((**(this_1 as *const *const V8InspectorClient_vtable)).currentTimeMS)(this_1)
                },
                type_,
                arguments,
                {
                    consoleContextToString(t_2.p(), Self::isolate(this), (*this).m_consoleContext);
                    t_2.live()
                },
                unique_ptr_V8StackTraceImpl::new(&raw mut stackTrace),
            )
        };
        let _message = rt::guard(&raw mut message);
        if Self::groupId(this) == 0 {
            return;
        }
        V8ConsoleMessageStorage::addMessage(
            Self::consoleMessageStorage(this),
            unique_ptr_V8ConsoleMessage::new(&raw mut message),
        );
    }

    /// Returns the first argument converted to a string, or "default" if the
    /// first argument is missing or undefined. Returns an empty MaybeLocal if
    /// the conversion throws an exception or terminates execution.
    #[inline]
    pub unsafe fn firstArgToString(this: *mut Self) -> MaybeLocal<String_> {
        if ConsoleCallArguments::Length((*this).m_info) > 0 {
            let arg = ConsoleCallArguments::op_index((*this).m_info, 0);
            if Value::IsString(Local::<Value>::op_arrow(&raw const arg)) {
                return MaybeLocal::<String_>::v8_new_T_741_65e77(arg.v8_As_const_432_fa655::<String_>());
            }
            if !Value::IsUndefined(Local::<Value>::op_arrow(&raw const arg)) {
                return Value::ToString(Local::<Value>::op_arrow(&raw const arg), Self::context(this));
            }
        }
        MaybeLocal::<String_>::v8_new_T_741_65e77(toV8StringInternalized(Self::isolate(this), c"default".as_ptr()))
    }

    #[inline]
    pub unsafe fn firstArgAsObject(this: *mut Self) -> MaybeLocal<Object> {
        if ConsoleCallArguments::Length((*this).m_info) < 1
            || !Value::IsObject(Local::<Value>::op_arrow(&ConsoleCallArguments::op_index((*this).m_info, 0)))
        {
            return MaybeLocal::<Object>::new();
        }
        MaybeLocal::<Object>::v8_new_T_741_65e77(
            ConsoleCallArguments::op_index((*this).m_info, 0).v8_As_const_432_fa655::<Object>(),
        )
    }

    #[inline]
    pub unsafe fn firstArgAsFunction(this: *mut Self) -> MaybeLocal<Function> {
        if ConsoleCallArguments::Length((*this).m_info) < 1
            || !Value::IsFunction(Local::<Value>::op_arrow(&ConsoleCallArguments::op_index((*this).m_info, 0)))
        {
            return MaybeLocal::<Function>::new();
        }
        let mut func = ConsoleCallArguments::op_index((*this).m_info, 0).v8_As_const_432_fa655::<Function>();
        while Value::IsFunction(Local::<Value>::op_arrow(&Function::GetBoundFunction(Local::<Function>::op_arrow(
            &raw const func,
        )))) {
            func = Function::GetBoundFunction(Local::<Function>::op_arrow(&raw const func))
                .v8_As_const_432_fa655::<Function>();
        }
        MaybeLocal::<Function>::v8_new_T_741_65e77(func)
    }

    #[inline]
    pub unsafe fn forEachSession(
        this: *mut Self,
        callback: *mut __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>,
    ) {
        V8InspectorImpl::forEachSession((*this).m_inspector, Self::groupId(this), callback);
    }
}

pub unsafe fn createBoundFunctionProperty(
    context: Local<Context>,
    console: Local<Object>,
    data: Local<Data>,
    name: *const i8,
    callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) {
    let funcName = toV8StringInternalized(Isolate::GetCurrent(), name);
    let mut func = Local::<Function>::new();
    if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
        &Function::New(context, callback, data, 0, constructor_behavior::kThrow, side_effect_type),
        &raw mut func,
    ) {
        return;
    }
    Function::SetName(Local::<Function>::op_arrow(&raw const func), funcName);
    createDataProperty_Local_Object(
        context,
        console,
        Local::<Name>::new_T_373::<String_>(funcName),
        Local::<Value>::new_T_373::<Function>(func),
    );
}

pub type InspectRequest = u32;
pub const kRegular: InspectRequest = 0;
pub const kCopyToClipboard: InspectRequest = 1;
pub const kQueryObjects: InspectRequest = 2;

impl V8Console {
    pub unsafe fn ctor(this: *mut Self, inspector: *mut V8InspectorImpl) {
        *(this as *mut ConsoleDelegate) = ConsoleDelegate::new();
        (*this).base.base.vptr = &raw const V8Console_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_inspector = inspector;
        (*this).m_taskTemplate = TracedReference::<ObjectTemplate>::new();
    }

    pub unsafe fn Debug(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        ConsoleHelper::reportCall(
            &mut rt::scoped(ConsoleHelper::new(info, consoleContext, (*this).m_inspector)).0,
            console_api_type::kDebug,
        );
    }

    pub unsafe fn Error(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        ConsoleHelper::reportCall(
            &mut rt::scoped(ConsoleHelper::new(info, consoleContext, (*this).m_inspector)).0,
            console_api_type::kError,
        );
    }

    pub unsafe fn Info(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        ConsoleHelper::reportCall(
            &mut rt::scoped(ConsoleHelper::new(info, consoleContext, (*this).m_inspector)).0,
            console_api_type::kInfo,
        );
    }

    pub unsafe fn Log(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        ConsoleHelper::reportCall(
            &mut rt::scoped(ConsoleHelper::new(info, consoleContext, (*this).m_inspector)).0,
            console_api_type::kLog,
        );
    }

    pub unsafe fn Warn(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        ConsoleHelper::reportCall(
            &mut rt::scoped(ConsoleHelper::new(info, consoleContext, (*this).m_inspector)).0,
            console_api_type::kWarning,
        );
    }

    pub unsafe fn Dir(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        ConsoleHelper::reportCall(
            &mut rt::scoped(ConsoleHelper::new(info, consoleContext, (*this).m_inspector)).0,
            console_api_type::kDir,
        );
    }

    pub unsafe fn DirXml(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        ConsoleHelper::reportCall(
            &mut rt::scoped(ConsoleHelper::new(info, consoleContext, (*this).m_inspector)).0,
            console_api_type::kDirXML,
        );
    }

    pub unsafe fn Table(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        ConsoleHelper::reportCall(
            &mut rt::scoped(ConsoleHelper::new(info, consoleContext, (*this).m_inspector)).0,
            console_api_type::kTable,
        );
    }

    pub unsafe fn Trace_ConsoleCallArguments_ref(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        consoleContext: *const ConsoleContext,
    ) {
        {
            rt::temp!(t_2, ConsoleHelper);
            rt::temp!(t_1, String16);
            *t_2.p() = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
            ConsoleHelper::reportCallWithDefaultArgument(t_2.live(), console_api_type::kTrace, {
                String16::ctor_i8_ptr(t_1.p(), c"console.trace".as_ptr());
                t_1.live()
            });
        }
    }

    pub unsafe fn Group(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        {
            rt::temp!(t_2, ConsoleHelper);
            rt::temp!(t_1, String16);
            *t_2.p() = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
            ConsoleHelper::reportCallWithDefaultArgument(t_2.live(), console_api_type::kStartGroup, {
                String16::ctor_i8_ptr(t_1.p(), c"console.group".as_ptr());
                t_1.live()
            });
        }
    }

    pub unsafe fn GroupCollapsed(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        consoleContext: *const ConsoleContext,
    ) {
        {
            rt::temp!(t_2, ConsoleHelper);
            rt::temp!(t_1, String16);
            *t_2.p() = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
            ConsoleHelper::reportCallWithDefaultArgument(t_2.live(), console_api_type::kStartGroupCollapsed, {
                String16::ctor_i8_ptr(t_1.p(), c"console.groupCollapsed".as_ptr());
                t_1.live()
            });
        }
    }

    pub unsafe fn GroupEnd(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        {
            rt::temp!(t_2, ConsoleHelper);
            rt::temp!(t_1, String16);
            *t_2.p() = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
            ConsoleHelper::reportCallWithDefaultArgument(t_2.live(), console_api_type::kEndGroup, {
                String16::ctor_i8_ptr(t_1.p(), c"console.groupEnd".as_ptr());
                t_1.live()
            });
        }
    }

    pub unsafe fn Clear(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        if ConsoleHelper::groupId(&raw const helper) == 0 {
            return;
        }
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_1 as *const *const V8InspectorClient_vtable)).consoleClear)(
            this_1,
            ConsoleHelper::groupId(&raw const helper),
        );
        {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"console.clear".as_ptr());
            ConsoleHelper::reportCallWithDefaultArgument(&raw mut helper, console_api_type::kClear, t_2.live());
        }
    }

    pub unsafe fn Count(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut v8Label = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgToString(&raw mut helper),
            &raw mut v8Label,
        ) {
            return;
        }
        rt::local!(label, String16);
        toProtocolString(label, V8InspectorImpl::isolate((*this).m_inspector), v8Label);
        let _label = rt::guard(label);
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let mut count: i32 = 0;
        let storage = ConsoleHelper::consoleMessageStorage(&raw mut helper);
        if !storage.is_null() {
            count = V8ConsoleMessageStorage::count(
                storage,
                ConsoleHelper::contextId(&raw const helper),
                (*consoleContext).id(),
                label,
            );
            {
                rt::temp!(t_3, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_4, String16);
                rt::temp!(t_1, String16);
                String16::op_add(
                    t_1.p(),
                    {
                        String16::op_add(t_2.p(), label, {
                            String16::ctor_i8_ptr(t_3.p(), c": ".as_ptr());
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        String16::fromInteger(t_4.p(), count);
                        t_4.live()
                    },
                );
                ConsoleHelper::reportCallWithArgument(&raw mut helper, console_api_type::kCount, t_1.live());
            }
        }
    }

    pub unsafe fn CountReset(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        consoleContext: *const ConsoleContext,
    ) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut v8Label = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgToString(&raw mut helper),
            &raw mut v8Label,
        ) {
            return;
        }
        rt::local!(label, String16);
        toProtocolString(label, V8InspectorImpl::isolate((*this).m_inspector), v8Label);
        let _label = rt::guard(label);
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = ConsoleHelper::consoleMessageStorage(&raw mut helper);
        if !storage.is_null()
            && !V8ConsoleMessageStorage::countReset(
                storage,
                ConsoleHelper::contextId(&raw const helper),
                (*consoleContext).id(),
                label,
            )
        {
            {
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_1, String16);
                String16::op_add(
                    t_1.p(),
                    {
                        op_add(t_2.p(), c"Count for '".as_ptr(), label);
                        t_2.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_3.p(), c"' does not exist".as_ptr());
                        t_3.live()
                    },
                );
                ConsoleHelper::reportCallWithArgument(&raw mut helper, console_api_type::kWarning, t_1.live());
            }
        }
    }

    pub unsafe fn Assert(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        let mut arguments = LocalVector::<Value>::new(isolate);
        let _arguments = rt::guard(&raw mut arguments);
        let mut i: i32 = 1;
        while i < ConsoleCallArguments::Length(info) {
            LocalVector::<Value>::push_back(&raw mut arguments, ConsoleCallArguments::op_index(info, i));
            i = i.wrapping_add(1);
        }
        if ConsoleCallArguments::Length(info) < 2 {
            {
                rt::temp!(t_1, String16);
                String16::ctor_i8_ptr(t_1.p(), c"console.assert".as_ptr());
                LocalVector::<Value>::push_back(
                    &raw mut arguments,
                    Local::<Value>::new_T_373::<String_>(toV8String(isolate, t_1.live())),
                );
            }
        }
        ConsoleHelper::reportCall_span_const_Local_Value(
            &raw mut helper,
            console_api_type::kAssert,
            span_const_Local_Value::__Cr_new_T_465_33ddd(&raw mut arguments),
        );
        if ConsoleHelper::groupId(&raw const helper) == 0 || Isolate::IsExecutionTerminating(isolate) {
            return;
        }
        V8Debugger::breakProgramOnAssert(
            V8InspectorImpl::debugger((*this).m_inspector),
            ConsoleHelper::groupId(&raw const helper),
        );
    }

    pub unsafe fn Profile(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut v8Title = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgToString(&raw mut helper),
            &raw mut v8Title,
        ) {
            return;
        }
        rt::local!(title, String16);
        toProtocolString(title, V8InspectorImpl::isolate((*this).m_inspector), v8Title);
        let _title = rt::guard(title);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_05020(t_1.p(), V8Console_Profile_Lambda { title });
            ConsoleHelper::forEachSession(&raw mut helper, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Console_Profile_Lambda {
    pub title: *mut String16,
}

impl V8Console_Profile_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !V8InspectorSessionImpl::profilerAgent(session).is_null() {
            V8ProfilerAgentImpl::consoleProfile(V8InspectorSessionImpl::profilerAgent(session), (*this).title);
        }
    }
}

impl V8Console {
    pub unsafe fn ProfileEnd(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        consoleContext: *const ConsoleContext,
    ) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut v8Title = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgToString(&raw mut helper),
            &raw mut v8Title,
        ) {
            return;
        }
        rt::local!(title, String16);
        toProtocolString(title, V8InspectorImpl::isolate((*this).m_inspector), v8Title);
        let _title = rt::guard(title);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_b69ce(t_1.p(), V8Console_ProfileEnd_Lambda { title });
            ConsoleHelper::forEachSession(&raw mut helper, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Console_ProfileEnd_Lambda {
    pub title: *mut String16,
}

impl V8Console_ProfileEnd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !V8InspectorSessionImpl::profilerAgent(session).is_null() {
            V8ProfilerAgentImpl::consoleProfileEnd(V8InspectorSessionImpl::profilerAgent(session), (*this).title);
        }
    }
}

impl V8Console {
    pub unsafe fn Time(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut label = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgToString(&raw mut helper),
            &raw mut label,
        ) {
            return;
        }
        rt::local!(protocolLabel, String16);
        toProtocolString(protocolLabel, V8InspectorImpl::isolate((*this).m_inspector), label);
        let _protocolLabel = rt::guard(protocolLabel);
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = ConsoleHelper::consoleMessageStorage(&raw mut helper);
        if storage.is_null() {
            return;
        }
        if !V8ConsoleMessageStorage::time(
            storage,
            ConsoleHelper::contextId(&raw const helper),
            (*consoleContext).id(),
            protocolLabel,
        ) {
            {
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_1, String16);
                String16::op_add(
                    t_1.p(),
                    {
                        op_add(t_2.p(), c"Timer '".as_ptr(), protocolLabel);
                        t_2.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_3.p(), c"' already exists".as_ptr());
                        t_3.live()
                    },
                );
                ConsoleHelper::reportCallWithArgument(&raw mut helper, console_api_type::kWarning, t_1.live());
            }
            return;
        }
        let this_4 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_4 as *const *const V8InspectorClient_vtable)).consoleTime)(
            this_4,
            V8InspectorImpl::isolate((*this).m_inspector),
            rt::same_bytes(label),
        );
    }

    pub unsafe fn TimeLog(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut label = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgToString(&raw mut helper),
            &raw mut label,
        ) {
            return;
        }
        rt::local!(protocolLabel, String16);
        toProtocolString(protocolLabel, V8InspectorImpl::isolate((*this).m_inspector), label);
        let _protocolLabel = rt::guard(protocolLabel);
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = ConsoleHelper::consoleMessageStorage(&raw mut helper);
        if storage.is_null() {
            return;
        }
        let mut elapsed = V8ConsoleMessageStorage::timeLog(
            storage,
            ConsoleHelper::contextId(&raw const helper),
            (*consoleContext).id(),
            protocolLabel,
        );
        if !elapsed.base.base.base.base.base.__Cr_has_value_const_bef97() {
            {
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_1, String16);
                String16::op_add(
                    t_1.p(),
                    {
                        op_add(t_2.p(), c"Timer '".as_ptr(), protocolLabel);
                        t_2.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_3.p(), c"' does not exist".as_ptr());
                        t_3.live()
                    },
                );
                ConsoleHelper::reportCallWithArgument(&raw mut helper, console_api_type::kWarning, t_1.live());
            }
            return;
        }
        let mut message = rt::room!(String16);
        {
            rt::temp!(t_6, String16);
            rt::temp!(t_5, String16);
            rt::temp!(t_7, String16);
            rt::temp!(t_4, String16);
            rt::temp!(t_8, String16);
            String16::op_add(
                t_4.p(),
                {
                    String16::op_add(t_5.p(), protocolLabel, {
                        String16::ctor_i8_ptr(t_6.p(), c": ".as_ptr());
                        t_6.live()
                    });
                    t_5.live()
                },
                {
                    String16::fromDouble(t_7.p(), *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut elapsed));
                    t_7.live()
                },
            );
            String16::op_add(&raw mut message, t_4.live(), {
                String16::ctor_i8_ptr(t_8.p(), c" ms".as_ptr());
                t_8.live()
            });
        }
        let _message = rt::guard(&raw mut message);
        ConsoleHelper::reportCallAndReplaceFirstArgument(&raw mut helper, console_api_type::kLog, &raw const message);
    }

    pub unsafe fn TimeEnd(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut label = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgToString(&raw mut helper),
            &raw mut label,
        ) {
            return;
        }
        rt::local!(protocolLabel, String16);
        toProtocolString(protocolLabel, V8InspectorImpl::isolate((*this).m_inspector), label);
        let _protocolLabel = rt::guard(protocolLabel);
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = ConsoleHelper::consoleMessageStorage(&raw mut helper);
        if storage.is_null() {
            return;
        }
        let mut elapsed = V8ConsoleMessageStorage::timeEnd(
            storage,
            ConsoleHelper::contextId(&raw const helper),
            (*consoleContext).id(),
            protocolLabel,
        );
        if !elapsed.base.base.base.base.base.__Cr_has_value_const_bef97() {
            {
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_1, String16);
                String16::op_add(
                    t_1.p(),
                    {
                        op_add(t_2.p(), c"Timer '".as_ptr(), protocolLabel);
                        t_2.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_3.p(), c"' does not exist".as_ptr());
                        t_3.live()
                    },
                );
                ConsoleHelper::reportCallWithArgument(&raw mut helper, console_api_type::kWarning, t_1.live());
            }
            return;
        }
        let this_4 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_4 as *const *const V8InspectorClient_vtable)).consoleTimeEnd)(
            this_4,
            V8InspectorImpl::isolate((*this).m_inspector),
            rt::same_bytes(label),
        );
        let mut message = rt::room!(String16);
        {
            rt::temp!(t_7, String16);
            rt::temp!(t_6, String16);
            rt::temp!(t_8, String16);
            rt::temp!(t_5, String16);
            rt::temp!(t_9, String16);
            String16::op_add(
                t_5.p(),
                {
                    String16::op_add(t_6.p(), protocolLabel, {
                        String16::ctor_i8_ptr(t_7.p(), c": ".as_ptr());
                        t_7.live()
                    });
                    t_6.live()
                },
                {
                    String16::fromDouble(t_8.p(), *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut elapsed));
                    t_8.live()
                },
            );
            String16::op_add(&raw mut message, t_5.live(), {
                String16::ctor_i8_ptr(t_9.p(), c" ms".as_ptr());
                t_9.live()
            });
        }
        let _message = rt::guard(&raw mut message);
        ConsoleHelper::reportCallWithArgument(&raw mut helper, console_api_type::kTimeEnd, &raw const message);
    }

    pub unsafe fn TimeStamp(this: *mut Self, info: *const ConsoleCallArguments, consoleContext: *const ConsoleContext) {
        let mut helper = ConsoleHelper::new(info, consoleContext, (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut label = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgToString(&raw mut helper),
            &raw mut label,
        ) {
            return;
        }
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        let mut args = LocalVector::<Value>::new(isolate);
        let _args = rt::guard(&raw mut args);
        LocalVector::<Value>::reserve(&raw mut args, ConsoleCallArguments::Length(info) as usize);
        let mut i: i32 = 0;
        while i < ConsoleCallArguments::Length(info) {
            LocalVector::<Value>::push_back(&raw mut args, ConsoleCallArguments::op_index(info, i));
            i = i.wrapping_add(1);
        }
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_1 as *const *const V8InspectorClient_vtable)).consoleTimeStampWithArgs)(
            this_1,
            isolate,
            rt::same_bytes(label),
            &raw const args,
        );
    }

    /// TODO(foolip): There is no spec for the Memory Info API, see blink-dev:
    /// https://groups.google.com/a/chromium.org/d/msg/blink-dev/g5YRCGpC9vs/b4OJz71NmPwJ
    pub unsafe fn memoryGetterCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>) {
        let mut memoryValue = Local::<Value>::new();
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &((**(this_1 as *const *const V8InspectorClient_vtable)).memoryInfo)(
                this_1,
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                rt::same_bytes(Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info))),
            ),
            &raw mut memoryValue,
        ) {
            return;
        }
        ReturnValue::<Value>::Set_T::<Value>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            memoryValue,
        );
    }

    pub unsafe fn memorySetterCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>) {
        // We can't make the attribute readonly as it breaks existing code that relies
        // on being able to assign to console.memory in strict mode. Instead, the
        // setter just ignores the passed value.  http://crbug.com/468611
    }

    pub unsafe fn createTask(this: *mut Self, info: *const FunctionCallbackInfo<Value>) {
        let mut isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        RecordAsyncStackTaggingCreateTaskCall(isolate);
        if FunctionCallbackInfo::<Value>::Length(info) < 1
            || !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
            || String_::Length(Local::<String_>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)
                .v8_As_const_432_fa655::<String_>(),
            )) == 0
        {
            Isolate::ThrowError_i8_array_ref::<43, 43>(
                isolate,
                c"First argument must be a non-empty string.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let task = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&Self::taskTemplate(this)),
            Isolate::GetCurrentContext(isolate),
        ));
        let taskInfo = MakeGarbageCollected_TaskInfo_52ad(
            CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate)),
            &raw mut isolate,
            &mut { this },
        );
        let taskId = TaskInfo::Id(taskInfo);
        Object::Wrap_Local_Object_ref::<28417>(isolate, &raw const task, taskInfo as *mut Object_Wrappable);
        rt::local!(nameArgument, String16);
        toProtocolString(
            nameArgument,
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
            .v8_As_const_432_fa655::<String_>(),
        );
        let _nameArgument = rt::guard(nameArgument);
        let taskName = StringView::new_u16_ptr(String16::characters16(nameArgument), String16::length(nameArgument));
        V8InspectorImpl::asyncTaskScheduled((*this).m_inspector, taskName, taskId, /* recurring */ true);
        ReturnValue::<Value>::Set_T::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            task,
        );
    }

    /// Lazily creates m_taskTemplate and returns a local handle to it.
    /// We can't create the template upfront as to not be part of Chromium's
    /// context snapshot.
    pub unsafe fn taskTemplate(this: *mut Self) -> Local<ObjectTemplate> {
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        if !(*this).m_taskTemplate.base.base.base.IsEmpty() {
            return BasicTracedReference::<ObjectTemplate>::Get(&raw const (*this).m_taskTemplate.base, isolate);
        }
        let consTemplate = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let taskTemplate =
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const consTemplate));
        let signature = Signature::New(isolate, consTemplate);
        let funcTemplate = FunctionTemplate::New(
            isolate,
            Some(TaskInfo::runTask),
            Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
            signature,
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const taskTemplate) as *mut Template,
            isolate,
            c"run".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(funcTemplate),
            None_,
        );
        TracedReference::<ObjectTemplate>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*this).m_taskTemplate,
            isolate,
            &raw const taskTemplate,
        );
        taskTemplate
    }
}

impl TaskInfo {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, console: *mut V8Console) {
        *(this as *mut Object_Wrappable) = Object_Wrappable::new();
        (*this).base.base.vptr = &raw const TaskInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_isolate = isolate;
        BasicMember_V8Console_93c9::internal_ctor_T_5f805(&raw mut (*this).m_console, console);
        (*this).m_id = unique_ptr_i8::new_165(rt::new_at(rt::operator_new(size_of::<i8>()) as *mut i8, 0i8));
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const TaskInfo_VTABLE.0.0.slots as *const rt::Table;
        let inspector = GetInspector((*this).m_isolate) as *mut V8InspectorImpl;
        if !inspector.is_null() {
            V8InspectorImpl::asyncTaskCanceled(inspector, Self::Id(this));
        }
        unique_ptr_i8::__Cr_dtor_e449d(&raw mut (*this).m_id);
        Object_Wrappable::dtor(this as *mut Object_Wrappable);
    }

    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_V8Console(visitor, &raw const (*this).m_console);
    }

    pub unsafe fn runTask(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) < 1
            || !Value::IsFunction(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<35, 35>(
                isolate,
                c"First argument must be a function.".as_ptr() as *const [i8; 35],
            );
            return;
        }
        let function = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)
        .v8_As_const_432_fa655::<Function>();
        let task = FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info);
        let taskInfo = Object::Unwrap::<Self, 28417>(isolate, &raw const task);
        if taskInfo.is_null() {
            Isolate::ThrowError_i8_array_ref::<36, 36>(
                isolate,
                c"'run' called with illegal receiver.".as_ptr() as *const [i8; 36],
            );
            return;
        }
        let console = BasicMember_V8Console_93c9::internal_Get_const_8bca7(&raw const (*taskInfo).m_console);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        if (*console).m_inspector.is_null() {
            // Inspector has been cleared, so we're in shutdown.
            return;
        }
        V8InspectorImpl::asyncTaskStarted((*console).m_inspector, Self::Id(taskInfo));
        let mut result = Local::<Value>::new();
        if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Function::Call(
                Local::<Function>::op_arrow(&raw const function),
                Isolate::GetCurrentContext(isolate),
                Local::<Value>::new_T_373::<Primitive>(Undefined(isolate)),
                0,
                std::ptr::null_mut::<Local<Value>>(),
            ),
            &raw mut result,
        ) {
            ReturnValue::<Value>::Set_T::<Value>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                result,
            );
        }
        V8InspectorImpl::asyncTaskFinished((*console).m_inspector, Self::Id(taskInfo));
    }
}

impl V8Console_CommandLineAPIData {
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_V8Console(visitor, &raw const (*this).m_console);
    }
}

impl V8Console {
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_172::<ObjectTemplate>(visitor, &raw const (*this).m_taskTemplate);
    }

    /// CommandLineAPI
    pub unsafe fn keysCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        ReturnValue::<Value>::Set_T::<Array>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Array::New(isolate, 0),
        );
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        let mut helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut obj = Local::<Object>::new();
        if !MaybeLocal::<Object>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgAsObject(&raw mut helper),
            &raw mut obj,
        ) {
            return;
        }
        let mut names = Local::<Array>::new();
        if !MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetOwnPropertyNames(
                Local::<Object>::op_arrow(&raw const obj),
                Isolate::GetCurrentContext(isolate),
            ),
            &raw mut names,
        ) {
            return;
        }
        ReturnValue::<Value>::Set_T::<Array>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            names,
        );
    }

    pub unsafe fn valuesCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        ReturnValue::<Value>::Set_T::<Array>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Array::New(isolate, 0),
        );
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        let mut helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut obj = Local::<Object>::new();
        if !MaybeLocal::<Object>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgAsObject(&raw mut helper),
            &raw mut obj,
        ) {
            return;
        }
        let mut names = Local::<Array>::new();
        let context = Isolate::GetCurrentContext(isolate);
        if !MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetOwnPropertyNames(Local::<Object>::op_arrow(&raw const obj), context),
            &raw mut names,
        ) {
            return;
        }
        let values = Array::New(isolate, Array::Length(Local::<Array>::op_arrow(&raw const names)) as i32);
        let mut i: u32 = 0;
        while i < Array::Length(Local::<Array>::op_arrow(&raw const names)) {
            let mut key = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get(Local::<Array>::op_arrow(&raw const names) as *mut Object, context, i),
                &raw mut key,
            ) {
                return;
            }
            let mut value = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(Local::<Object>::op_arrow(&raw const obj), context, key),
                &raw mut value,
            ) {
                return;
            }
            if createDataProperty(context, values, i as i32, value).v8_IsNothing_const_179c1() {
                return;
            }
            i = i.wrapping_add(1);
        }
        ReturnValue::<Value>::Set_T::<Array>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            values,
        );
    }
}

pub unsafe fn setFunctionBreakpoint(
    helper: *mut ConsoleHelper,
    sessionId: i32,
    function: Local<Function>,
    source: V8DebuggerAgentImpl_BreakpointSource,
    condition: Local<String_>,
    enable: bool,
) {
    let session = ConsoleHelper::session(helper, sessionId);
    if session.is_null() {
        return;
    }
    if !V8DebuggerAgentImpl::enabled(V8InspectorSessionImpl::debuggerAgent(session)) {
        return;
    }
    if enable {
        V8DebuggerAgentImpl::setBreakpointFor(
            V8InspectorSessionImpl::debuggerAgent(session),
            function,
            condition,
            source,
        );
    } else {
        V8DebuggerAgentImpl::removeBreakpointFor(V8InspectorSessionImpl::debuggerAgent(session), function, source);
    }
}

impl V8Console {
    pub unsafe fn debugFunctionCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        let mut helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut function = Local::<Function>::new();
        let mut condition = Local::<String_>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgAsFunction(&raw mut helper),
            &raw mut function,
        ) {
            return;
        }
        if ConsoleCallArguments::Length(args) > 1
            && Value::IsString(Local::<Value>::op_arrow(&ConsoleCallArguments::op_index(args, 1)))
        {
            condition = ConsoleCallArguments::op_index(args, 1).v8_As_const_432_fa655::<String_>();
        }
        setFunctionBreakpoint(
            &raw mut helper,
            sessionId,
            function,
            V8DebuggerAgentImpl::DebugCommandBreakpointSource,
            condition,
            true,
        );
    }

    pub unsafe fn undebugFunctionCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        let mut helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut function = Local::<Function>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgAsFunction(&raw mut helper),
            &raw mut function,
        ) {
            return;
        }
        setFunctionBreakpoint(
            &raw mut helper,
            sessionId,
            function,
            V8DebuggerAgentImpl::DebugCommandBreakpointSource,
            Local::<String_>::new(),
            false,
        );
    }

    pub unsafe fn monitorFunctionCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        let mut helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut function = Local::<Function>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgAsFunction(&raw mut helper),
            &raw mut function,
        ) {
            return;
        }
        let mut name = Function::GetName(Local::<Function>::op_arrow(&raw const function));
        if !Value::IsString(Local::<Value>::op_arrow(&raw const name))
            || String_::Length(Local::<String_>::op_arrow(&name.v8_As_const_432_fa655::<String_>())) == 0
        {
            name = Function::GetInferredName(Local::<Function>::op_arrow(&raw const function));
        }
        rt::local!(functionName, String16);
        toProtocolStringWithTypeCheck(
            functionName,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            name,
        );
        let _functionName = rt::guard(functionName);
        rt::local!(builder, String16Builder);
        String16Builder::ctor(builder);
        let _builder = rt::guard(builder);
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"console.log(\"function ".as_ptr());
            String16Builder::append_String16_ref(builder, t_1.live());
        }
        if String16::isEmpty(functionName) {
            {
                rt::temp!(t_2, String16);
                String16::ctor_i8_ptr(t_2.p(), c"(anonymous function)".as_ptr());
                String16Builder::append_String16_ref(builder, t_2.live());
            }
        } else {
            String16Builder::append_String16_ref(builder, functionName);
        }
        {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), c" called\" + (typeof arguments !== \"undefined\" && arguments.length > 0 ? \" with arguments: \" + Array.prototype.join.call(arguments, \", \") : \"\")) && false".as_ptr());
            String16Builder::append_String16_ref(builder, t_3.live());
        }
        {
            rt::temp!(t_4, String16);
            setFunctionBreakpoint(
                &raw mut helper,
                sessionId,
                function,
                V8DebuggerAgentImpl::MonitorCommandBreakpointSource,
                toV8String(
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                    {
                        String16Builder::toString(t_4.p(), builder);
                        t_4.live()
                    },
                ),
                true,
            );
        }
    }

    pub unsafe fn unmonitorFunctionCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        let mut helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut function = Local::<Function>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &ConsoleHelper::firstArgAsFunction(&raw mut helper),
            &raw mut function,
        ) {
            return;
        }
        setFunctionBreakpoint(
            &raw mut helper,
            sessionId,
            function,
            V8DebuggerAgentImpl::MonitorCommandBreakpointSource,
            Local::<String_>::new(),
            false,
        );
    }

    pub unsafe fn lastEvaluationResultCallback(
        this: *mut Self,
        info: *const FunctionCallbackInfo<Value>,
        sessionId: i32,
    ) {
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        let mut helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let mut injectedScript = ConsoleHelper::injectedScript(&raw mut helper, sessionId);
        let _injectedScript = rt::guard(&raw mut injectedScript);
        if !injectedScript.__Cr_to_bool_const_8afed() {
            return;
        }
        ReturnValue::<Value>::Set_T::<Value>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            InjectedScript::lastEvaluationResult(injectedScript.op_arrow()),
        );
    }
}

pub unsafe fn inspectImpl(
    info: *const FunctionCallbackInfo<Value>,
    value: Local<Value>,
    sessionId: i32,
    request: InspectRequest,
    inspector: *mut V8InspectorImpl,
    omitFocus: bool,
) {
    if request == kRegular {
        ReturnValue::<Value>::Set_T::<Value>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            value,
        );
    }
    rt::local!(args, ConsoleCallArguments);
    ConsoleCallArguments::ctor(args, info);
    let mut helper = ConsoleHelper::new(args, &ConsoleContext::new(), inspector);
    let _helper = rt::guard(&raw mut helper);
    let mut injectedScript = ConsoleHelper::injectedScript(&raw mut helper, sessionId);
    let _injectedScript = rt::guard(&raw mut injectedScript);
    if !injectedScript.__Cr_to_bool_const_8afed() {
        return;
    }
    let mut wrappedObject = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
    let _wrappedObject = rt::guard(&raw mut wrappedObject);
    rt::local!(response, DispatchResponse);
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_3, WrapOptions);
        rt::temp!(t_2, WrapOptions);
        InjectedScript::wrapObject(
            response,
            injectedScript.op_arrow(),
            value,
            {
                String16::ctor_i8_ptr(t_1.p(), rt::EMPTY.as_ptr());
                t_1.live()
            },
            {
                WrapOptions::ctor(t_2.p(), {
                    *t_3.p() = WrapOptions {
                        mode: wrap_mode::kIdOnly,
                        serializationOptions: WrapSerializationOptions {
                            maxDepth: kMaxInt,
                            additionalParameters: Global::<Object>::new(),
                        },
                    };
                    t_3.live()
                });
                t_2.live()
            },
            &raw mut wrappedObject,
        );
    }
    let _response = rt::guard(response);
    if !DispatchResponse::IsSuccess(response) {
        return;
    }
    let mut hints = DictionaryValue::create();
    let _hints = rt::guard(&raw mut hints);
    if request == kCopyToClipboard {
        {
            rt::temp!(t_4, String16);
            DictionaryValue::setBoolean(
                hints.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_4.p(), c"copyToClipboard".as_ptr());
                    t_4.live()
                },
                true,
            );
        }
    } else if request == kQueryObjects {
        {
            rt::temp!(t_5, String16);
            DictionaryValue::setBoolean(
                hints.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_5.p(), c"queryObjects".as_ptr());
                    t_5.live()
                },
                true,
            );
        }
    }
    if omitFocus {
        {
            rt::temp!(t_6, String16);
            DictionaryValue::setBoolean(
                hints.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_6.p(), c"omitFocus".as_ptr());
                    t_6.live()
                },
                true,
            );
        }
    }
    let session = ConsoleHelper::session(&raw mut helper, sessionId);
    if !session.is_null() {
        V8RuntimeAgentImpl::inspect(
            V8InspectorSessionImpl::runtimeAgent(session),
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut wrappedObject),
            unique_ptr_DictionaryValue::new(&raw mut hints),
            ConsoleHelper::contextId(&raw const helper),
        );
    }
}

impl V8Console {
    pub unsafe fn inspectCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            return;
        }
        let mut omitFocus = false;
        if FunctionCallbackInfo::<Value>::Length(info) >= 2
            && Value::IsObject(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info);
            let context = Isolate::GetCurrentContext(isolate);
            let options = FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)
            .v8_As_const_432_fa655::<Object>();
            let mut focusValue = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const options),
                    context,
                    Local::<Value>::new_T_373::<String_>(toV8StringInternalized(isolate, c"focus".as_ptr())),
                ),
                &raw mut focusValue,
            ) {
                return;
            }
            if Value::IsFalse(Local::<Value>::op_arrow(&raw const focusValue)) {
                omitFocus = true;
            }
        }
        inspectImpl(
            info,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
            sessionId,
            kRegular,
            (*this).m_inspector,
            omitFocus,
        );
    }

    pub unsafe fn copyCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            return;
        }
        inspectImpl(
            info,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
            sessionId,
            kCopyToClipboard,
            (*this).m_inspector,
            false,
        );
    }

    pub unsafe fn queryObjectsCallback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            return;
        }
        let mut arg = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0);
        if Value::IsFunction(Local::<Value>::op_arrow(&raw const arg)) {
            let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info);
            rt::local!(tryCatch, TryCatch);
            TryCatch::ctor(tryCatch, isolate);
            let _tryCatch = rt::guard(tryCatch);
            let mut prototype = Local::<Value>::new();
            if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Function>::op_arrow(&arg.v8_As_const_432_fa655::<Function>()) as *mut Object,
                    Isolate::GetCurrentContext(isolate),
                    Local::<Value>::new_T_373::<String_>(toV8StringInternalized(isolate, c"prototype".as_ptr())),
                ),
                &raw mut prototype,
            ) && Value::IsObject(Local::<Value>::op_arrow(&raw const prototype))
            {
                arg = prototype;
            }
            if TryCatch::HasCaught(tryCatch) {
                TryCatch::ReThrow(tryCatch);
                return;
            }
        }
        inspectImpl(info, arg, sessionId, kQueryObjects, (*this).m_inspector, false);
    }

    pub unsafe fn inspectedObject(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32, num: u32) {
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        let mut helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector);
        let _helper = rt::guard(&raw mut helper);
        let session = ConsoleHelper::session(&raw mut helper, sessionId);
        if !session.is_null() {
            let object = V8InspectorSessionImpl::inspectedObject(session, num);
            let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info);
            if !object.is_null() {
                ReturnValue::<Value>::Set_T::<Value>(
                    &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                    >(info),
                    ((**(object as *const *const V8InspectorSession_Inspectable_vtable)).get)(
                        object,
                        rt::same_bytes(Isolate::GetCurrentContext(isolate)),
                    ),
                );
            } else {
                ReturnValue::<Value>::Set_T::<Primitive>(
                    &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                    >(info),
                    Undefined(isolate),
                );
            }
        }
    }

    pub unsafe fn installMemoryGetter(this: *mut Self, context: Local<Context>, console: Local<Object>) {
        let isolate = Isolate::GetCurrent();
        let data =
            Local::<Data>::new_T_373::<CppHeapExternal>(CppHeapExternal::New::<Self>(isolate, this, Self::kPointerTag));
        Object::SetAccessorProperty(
            Local::<Object>::op_arrow(&raw const console),
            Local::<Name>::new_T_373::<String_>(toV8StringInternalized(isolate, c"memory".as_ptr())),
            MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
                context,
                Some(Self::call_memoryGetterCallback),
                data,
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasNoSideEffect,
            )),
            MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
                context,
                Some(Self::call_memorySetterCallback),
                data,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
            )),
            None_,
        );
    }

    pub unsafe fn installAsyncStackTaggingAPI(this: *mut Self, context: Local<Context>, console: Local<Object>) {
        let isolate = Isolate::GetCurrent();
        let data =
            Local::<Data>::new_T_373::<CppHeapExternal>(CppHeapExternal::New::<Self>(isolate, this, Self::kPointerTag));
        rt::local!(microtasksScope, MicrotasksScope);
        MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(microtasksScope);
        createBoundFunctionProperty(
            context,
            console,
            data,
            c"createTask".as_ptr(),
            Some(Self::call_createTask),
            side_effect_type::kHasSideEffect,
        );
    }

    pub unsafe fn createCommandLineAPI(this: *mut Self, context: Local<Context>, mut sessionId: i32) -> Local<Object> {
        let isolate = Isolate::GetCurrent();
        rt::local!(microtasksScope, MicrotasksScope);
        MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(microtasksScope);
        let commandLineAPI = Object::New(isolate);
        Object::SetPrototype(
            Local::<Object>::op_arrow(&raw const commandLineAPI),
            context,
            Local::<Value>::new_T_373::<Primitive>(Null(isolate)),
        )
        .FromMaybe(&false);
        let consoleData =
            Local::<Data>::new_T_373::<CppHeapExternal>(CppHeapExternal::New::<Self>(isolate, this, Self::kPointerTag));
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            consoleData,
            c"dir".as_ptr(),
            Some(Self::call_Dir),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            consoleData,
            c"dirxml".as_ptr(),
            Some(Self::call_DirXml),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            consoleData,
            c"profile".as_ptr(),
            Some(Self::call_Profile),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            consoleData,
            c"profileEnd".as_ptr(),
            Some(Self::call_ProfileEnd),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            consoleData,
            c"clear".as_ptr(),
            Some(Self::call_Clear),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            consoleData,
            c"table".as_ptr(),
            Some(Self::call_Table),
            side_effect_type::kHasSideEffect,
        );
        let sessionData = MakeGarbageCollected_026d(
            CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate)),
            &mut { this },
            &raw mut sessionId,
        );
        let data = Local::<Data>::new_T_373::<CppHeapExternal>(CppHeapExternal::New::<V8Console_CommandLineAPIData>(
            isolate,
            sessionData,
            V8Console_CommandLineAPIData::kPointerTag,
        ));
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"keys".as_ptr(),
            Some(Self::call_keysCallback),
            side_effect_type::kHasNoSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"values".as_ptr(),
            Some(Self::call_valuesCallback),
            side_effect_type::kHasNoSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"debug".as_ptr(),
            Some(Self::call_debugFunctionCallback),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"undebug".as_ptr(),
            Some(Self::call_undebugFunctionCallback),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"monitor".as_ptr(),
            Some(Self::call_monitorFunctionCallback),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"unmonitor".as_ptr(),
            Some(Self::call_unmonitorFunctionCallback),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"inspect".as_ptr(),
            Some(Self::call_inspectCallback),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"copy".as_ptr(),
            Some(Self::call_copyCallback),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"queryObjects".as_ptr(),
            Some(Self::call_queryObjectsCallback),
            side_effect_type::kHasSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"$_".as_ptr(),
            Some(Self::call_lastEvaluationResultCallback),
            side_effect_type::kHasNoSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"$0".as_ptr(),
            Some(Self::call_inspectedObject0),
            side_effect_type::kHasNoSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"$1".as_ptr(),
            Some(Self::call_inspectedObject1),
            side_effect_type::kHasNoSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"$2".as_ptr(),
            Some(Self::call_inspectedObject2),
            side_effect_type::kHasNoSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"$3".as_ptr(),
            Some(Self::call_inspectedObject3),
            side_effect_type::kHasNoSideEffect,
        );
        createBoundFunctionProperty(
            context,
            commandLineAPI,
            data,
            c"$4".as_ptr(),
            Some(Self::call_inspectedObject4),
            side_effect_type::kHasNoSideEffect,
        );
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_1 as *const *const V8InspectorClient_vtable)).installAdditionalCommandLineAPI)(
            this_1,
            rt::same_bytes(context),
            rt::same_bytes(commandLineAPI),
        );
        commandLineAPI
    }
}

pub unsafe fn isCommandLineAPIGetter(name: *const String16) -> bool {
    if String16::length(name) != 2 {
        return false;
    }
    // $0 ... $4, $_
    String16::op_index(name, 0) == b'$' as u16
        && ((String16::op_index(name, 1) >= b'0' as u16 && String16::op_index(name, 1) <= b'4' as u16)
            || String16::op_index(name, 1) == b'_' as u16)
}

impl V8Console_CommandLineAPIScope_Data {
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_172::<Object>(visitor, &raw const (*this).m_commandLineAPI);
        Visitor::Trace_172::<PrimitiveArray>(visitor, &raw const (*this).m_installedMethods);
    }
}

impl V8Console_CommandLineAPIScope {
    pub unsafe fn accessorGetterCallback(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIScope_Data>(
            Local::<CppHeapExternal>::op_arrow(
                &PropertyCallbackInfo::<Value>::DataV2::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            isolate,
            TagRange::new_T(
                V8Console_CommandLineAPIScope_Data::kPointerTag,
                V8Console_CommandLineAPIScope_Data::kPointerTag,
            ),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let commandLineAPI = V8Console_CommandLineAPIScope_Data::commandLineAPI(data, isolate);
        if commandLineAPI.base.base.IsEmpty() {
            {
                let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<bool>(
                    &mut Object::Delete_Local_Value(
                        Local::<Object>::op_arrow(&PropertyCallbackInfo::<Value>::Holder::<
                            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                        >(info)),
                        context,
                        Local::<Value>::new_T_373::<Name>(name),
                    )
                    .FromMaybe(&false),
                )];
            }
            return;
        }
        let mut value = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const commandLineAPI),
                context,
                Local::<Value>::new_T_373::<Name>(name),
            ),
            &raw mut value,
        ) {
            return;
        }
        if {
            rt::temp!(t_1, String16);
            toProtocolStringWithTypeCheck(
                t_1.p(),
                PropertyCallbackInfo::<Value>::GetIsolate::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                Local::<Value>::new_T_373::<Name>(name),
            );
            isCommandLineAPIGetter(t_1.live())
        } {
            rt::local!(microtasks, MicrotasksScope);
            MicrotasksScope::ctor(microtasks, context, MicrotasksScope::kDoNotRunMicrotasks);
            let _microtasks = rt::guard(microtasks);
            if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Function::Call(
                    Local::<Function>::op_arrow(&value.v8_As_const_432_fa655::<Function>()),
                    context,
                    Local::<Value>::new_T_373::<Object>(commandLineAPI),
                    0,
                    std::ptr::null_mut::<Local<Value>>(),
                ),
                &raw mut value,
            ) {
                ReturnValue::<Value>::Set_T::<Value>(
                    &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                    >(info),
                    value,
                );
            }
        } else {
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                value,
            );
        }
    }

    pub unsafe fn accessorGetterCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::accessorGetterCallback(rt::same_bytes(p0), p1)
    }

    pub unsafe fn accessorSetterCallback(
        name: Local<Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIScope_Data>(
            Local::<CppHeapExternal>::op_arrow(
                &PropertyCallbackInfo::<Boolean>::DataV2::<
                    { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex },
                    { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            isolate,
            TagRange::new_T(
                V8Console_CommandLineAPIScope_Data::kPointerTag,
                V8Console_CommandLineAPIScope_Data::kPointerTag,
            ),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        if V8Console_CommandLineAPIScope_Data::commandLineAPI(data, isolate).base.base.IsEmpty() {
            return;
        }
        if !Object::Delete_Local_Value(
            Local::<Object>::op_arrow(&PropertyCallbackInfo::<Boolean>::Holder::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
            >(info)),
            context,
            Local::<Value>::new_T_373::<Name>(name),
        )
        .FromMaybe(&false)
        {
            return;
        }
        if !Object::CreateDataProperty_Local_Name(
            Local::<Object>::op_arrow(&PropertyCallbackInfo::<Boolean>::Holder::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
            >(info)),
            context,
            name,
            value,
        )
        .FromMaybe(&false)
        {
            return;
        }
        let methods = V8Console_CommandLineAPIScope_Data::installedMethods(data, isolate);
        let mut i: i32 = 0;
        'outer: while i < PrimitiveArray::Length(Local::<PrimitiveArray>::op_arrow(&raw const methods)) {
            'next: {
                let methodName = PrimitiveArray::Get(Local::<PrimitiveArray>::op_arrow(&raw const methods), isolate, i);
                if !Value::StrictEquals(
                    Local::<Name>::op_arrow(&raw const name) as *const Value,
                    Local::<Value>::new_T_373::<Primitive>(methodName),
                ) {
                    break 'next;
                }
                PrimitiveArray::Set(
                    Local::<PrimitiveArray>::op_arrow(&raw const methods),
                    isolate,
                    i,
                    Undefined(isolate),
                );
                break 'outer;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn accessorSetterCallback_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::accessorSetterCallback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }
}

/// "get"-ting these functions from the global proxy is considered a side-effect.
/// Otherwise, malicious sites could stash references to these functions through
/// previews / ValueMirror and use them across origin isolation.
pub static UnsafeCommandLineAPIFns_object: rt::Global<LeakyObject<set_string_view, 24>> = rt::Global::zeroed();

pub static UnsafeCommandLineAPIFns_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn UnsafeCommandLineAPIFns() -> *mut set_string_view {
    // "get"-ting these functions from the global proxy is considered a side-effect.
    // Otherwise, malicious sites could stash references to these functions through
    // previews / ValueMirror and use them across origin isolation.
    if UnsafeCommandLineAPIFns_object_guard.begin() {
        LeakyObject::<set_string_view, 24>::ctor_initializer_list_string_view(
            UnsafeCommandLineAPIFns_object.p(),
            initializer_list_string_view {
                __begin_: &[
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"debug".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"undebug".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"monitor".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"unmonitor".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"inspect".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"copy".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"queryObjects".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                ] as *const [basic_string_view<i8, char_traits_i8>; 7]
                    as *const basic_string_view<i8, char_traits_i8>,
                __size_: 7,
            },
        );
        UnsafeCommandLineAPIFns_object_guard.end();
    }
    LeakyObject::<set_string_view, 24>::base_get_79fc9(UnsafeCommandLineAPIFns_object.p())
}

pub unsafe fn IsUnsafeCommandLineAPIFn(
    context: Local<Context>,
    commandLineAPI: Local<Object>,
    name: Local<Name>,
    isolate: *mut Isolate,
) -> bool {
    rt::local!(nameStr, string);
    {
        rt::temp!(t_1, String16);
        toProtocolStringWithTypeCheck(t_1.p(), isolate, Local::<Value>::new_T_373::<Name>(name));
        String16::utf8(nameStr, t_1.live());
    }
    let _nameStr = rt::guard(nameStr);
    if set_string_view::count_string_view_ref(UnsafeCommandLineAPIFns(), &string::to_string_view(nameStr)) > 0 {
        return true;
    }
    let mut descriptor_val = Local::<Value>::new();
    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Object::GetOwnPropertyDescriptor(Local::<Object>::op_arrow(&raw const commandLineAPI), context, name),
        &raw mut descriptor_val,
    ) || !Value::IsObject(Local::<Value>::op_arrow(&raw const descriptor_val))
    {
        return false;
    }
    let descriptor = descriptor_val.v8_As_const_432_fa655::<Object>();
    let mut value = Local::<Value>::new();
    if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const descriptor),
            context,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<6, 6>(
                isolate,
                c"value".as_ptr() as *const [i8; 6],
                new_string_type::kNormal,
            )),
        ),
        &raw mut value,
    ) {
        return false;
    }
    IsAPIFunctionWithSideEffects(value)
}

impl V8Console_CommandLineAPIScope {
    pub unsafe fn ctor(
        this: *mut Self,
        context: Local<Context>,
        mut commandLineAPI: Local<Object>,
        global: Local<Object>,
    ) {
        (*this).m_isolate = Isolate::GetCurrent();
        (*this).m_context = Global::<Context>::new_Isolate_ptr_T_367((*this).m_isolate, context);
        (*this).m_global = Global::<Object>::new_Isolate_ptr_T_367((*this).m_isolate, global);
        BasicPersistent::<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy>::ctor_Data_ptr(
            &raw mut (*this).m_data,
            MakeGarbageCollected_Data_02d5(
                CppHeap::GetAllocationHandle(Isolate::GetCppHeap((*this).m_isolate)),
                &raw mut (*this).m_isolate,
                &raw mut commandLineAPI,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4547.p() }),
        );
        rt::local!(microtasksScope, MicrotasksScope);
        MicrotasksScope::ctor(microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(microtasksScope);
        let mut names = Local::<Array>::new();
        if !MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetOwnPropertyNames(Local::<Object>::op_arrow(&raw const commandLineAPI), context),
            &raw mut names,
        ) {
            return;
        }
        let installedMethods =
            PrimitiveArray::New((*this).m_isolate, Array::Length(Local::<Array>::op_arrow(&raw const names)) as i32);
        V8Console_CommandLineAPIScope_Data::setInstalledMethods(
            BasicPersistent::<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy>::op_arrow(
                &raw const (*this).m_data,
            ),
            (*this).m_isolate,
            installedMethods,
        );
        let externalData =
            Local::<Data>::new_T_373::<CppHeapExternal>(CppHeapExternal::New::<V8Console_CommandLineAPIScope_Data>(
                (*this).m_isolate,
                BasicPersistent::<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy>::internal_Get_const_4bcfd(
                    &raw const (*this).m_data,
                ),
                V8Console_CommandLineAPIScope_Data::kPointerTag,
            ));
        let mut i: u32 = 0;
        while i < Array::Length(Local::<Array>::op_arrow(&raw const names)) {
            'next: {
                let mut name = Local::<Value>::new();
                if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get(Local::<Array>::op_arrow(&raw const names) as *mut Object, context, i),
                    &raw mut name,
                ) || !Value::IsName(Local::<Value>::op_arrow(&raw const name))
                {
                    break 'next;
                }
                if Object::HasRealNamedProperty(
                    Local::<Object>::op_arrow(&raw const global),
                    context,
                    name.v8_As_const_432_fa655::<Name>(),
                )
                .FromMaybe(&true)
                {
                    break 'next;
                }
                let get_accessor_side_effect_type: SideEffectType = if IsUnsafeCommandLineAPIFn(
                    context,
                    commandLineAPI,
                    name.v8_As_const_432_fa655::<Name>(),
                    Self::isolate(this),
                ) {
                    side_effect_type::kHasSideEffect
                } else {
                    side_effect_type::kHasNoSideEffect
                };
                if !Object::SetNativeDataProperty(
                    Local::<Object>::op_arrow(&raw const global),
                    context,
                    name.v8_As_const_432_fa655::<Name>(),
                    Some(Self::accessorGetterCallback_plain),
                    Some(Self::accessorSetterCallback_plain),
                    externalData,
                    DontEnum,
                    get_accessor_side_effect_type,
                    side_effect_type::kHasSideEffect,
                )
                .FromMaybe(&false)
                {
                    break 'next;
                }
                PrimitiveArray::Set(
                    Local::<PrimitiveArray>::op_arrow(&raw const installedMethods),
                    (*this).m_isolate,
                    i as i32,
                    Local::<Primitive>::new_T_373::<Name>(name.v8_As_const_432_fa655::<Name>()),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        'body: {
            V8Console_CommandLineAPIScope_Data::clearCommandLineAPI(BasicPersistent::<
                V8Console_CommandLineAPIScope_Data,
                StrongPersistentPolicy,
            >::op_arrow(&raw const (*this).m_data));
            if Isolate::IsExecutionTerminating((*this).m_isolate) {
                break 'body;
            }
            rt::local!(microtasksScope, MicrotasksScope);
            MicrotasksScope::ctor(microtasksScope, Self::context(this), MicrotasksScope::kDoNotRunMicrotasks);
            let _microtasksScope = rt::guard(microtasksScope);
            let names = V8Console_CommandLineAPIScope_Data::installedMethods(
                BasicPersistent::<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy>::op_arrow(
                    &raw const (*this).m_data,
                ),
                (*this).m_isolate,
            );
            if names.base.base.IsEmpty() {
                break 'body;
            }
            let mut i: i32 = 0;
            while i < PrimitiveArray::Length(Local::<PrimitiveArray>::op_arrow(&raw const names)) {
                let name =
                    PrimitiveArray::Get(Local::<PrimitiveArray>::op_arrow(&raw const names), (*this).m_isolate, i);
                if Value::IsName(Local::<Primitive>::op_arrow(&raw const name) as *const Value) {
                    let mut descriptor = Local::<Value>::new();
                    MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                        &Object::GetOwnPropertyDescriptor(
                            Local::<Object>::op_arrow(&Self::global(this)),
                            Self::context(this),
                            name.v8_As_const_432_fa655::<Name>(),
                        ),
                        &raw mut descriptor,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        BasicPersistent::<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy>::internal_dtor_5e6fd(
            &raw mut (*this).m_data,
        );
        Global::<Object>::dtor(&raw mut (*this).m_global);
        Global::<Context>::dtor(&raw mut (*this).m_context);
    }
}

/// Console API
/// https://console.spec.whatwg.org/#console-namespace
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Console_vtable {
    pub Trace: unsafe fn(*const V8Console, *mut Visitor),
    pub Debug: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Error: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Info: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Log: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Warn: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Dir: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub DirXml: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Table: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Trace_2: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Group: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub GroupCollapsed: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub GroupEnd: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Clear: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Count: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub CountReset: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Assert: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Profile: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub ProfileEnd: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub Time: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeLog: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeEnd: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeStamp: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub destroy: unsafe fn(*mut V8Console),
    pub delete: unsafe fn(*mut V8Console),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Console {
    pub base: ConsoleDelegate,
    pub m_inspector: *mut V8InspectorImpl,
    /// We cache the task template for the async stack tagging API for faster
    /// instantiation. Use `taskTemplate()` to retrieve the lazily created
    /// template.
    pub m_taskTemplate: TracedReference<ObjectTemplate>,
}

pub static V8Console_VTABLE: rt::Const<(rt::VTable<V8Console_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8Console_vtable {
        Trace: V8Console::Trace,
        Debug: V8Console::Debug,
        Error: V8Console::Error,
        Info: V8Console::Info,
        Log: V8Console::Log,
        Warn: V8Console::Warn,
        Dir: V8Console::Dir,
        DirXml: V8Console::DirXml,
        Table: V8Console::Table,
        Trace_2: V8Console::Trace_ConsoleCallArguments_ref,
        Group: V8Console::Group,
        GroupCollapsed: V8Console::GroupCollapsed,
        GroupEnd: V8Console::GroupEnd,
        Clear: V8Console::Clear,
        Count: V8Console::Count,
        CountReset: V8Console::CountReset,
        Assert: V8Console::Assert,
        Profile: V8Console::Profile,
        ProfileEnd: V8Console::ProfileEnd,
        Time: V8Console::Time,
        TimeLog: V8Console::TimeLog,
        TimeEnd: V8Console::TimeEnd,
        TimeStamp: V8Console::TimeStamp,
        destroy: V8Console::dtor,
        delete: |p0| unsafe {
            V8Console::dtor(p0);
            GarbageCollected::<V8Console>::op_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl V8Console {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConsoleDelegate::dtor(this as *mut ConsoleDelegate); }

    pub const kPointerTag: CppHeapPointerTag = kInspectorV8ConsoleTag;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Console_CommandLineAPIScope {
    pub m_isolate: *mut Isolate,
    pub m_context: Global<Context>,
    pub m_global: Global<Object>,
    pub m_data: BasicPersistent<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Console_CommandLineAPIScope_Data {
    pub m_commandLineAPI: TracedReference<Object>,
    pub m_installedMethods: TracedReference<PrimitiveArray>,
}

impl V8Console_CommandLineAPIScope_Data {
    pub const kPointerTag: CppHeapPointerTag = kInspectorCommandLineAPIScopeDataTag;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, commandLineAPI: Local<Object>) {
        TracedReference::<Object>::ctor_Isolate_ptr(&raw mut (*this).m_commandLineAPI, isolate, commandLineAPI);
        (*this).m_installedMethods = TracedReference::<PrimitiveArray>::new();
    }

    #[inline]
    pub unsafe fn commandLineAPI(this: *const Self, isolate: *mut Isolate) -> Local<Object> {
        BasicTracedReference::<Object>::Get(&raw const (*this).m_commandLineAPI.base, isolate)
    }

    #[inline]
    pub unsafe fn clearCommandLineAPI(this: *mut Self) {
        TracedReferenceBase::Reset(&raw mut (*this).m_commandLineAPI.base.base);
    }

    #[inline]
    pub unsafe fn installedMethods(this: *const Self, isolate: *mut Isolate) -> Local<PrimitiveArray> {
        BasicTracedReference::<PrimitiveArray>::Get(&raw const (*this).m_installedMethods.base, isolate)
    }

    #[inline]
    pub unsafe fn setInstalledMethods(this: *mut Self, isolate: *mut Isolate, installedMethods: Local<PrimitiveArray>) {
        TracedReference::<PrimitiveArray>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*this).m_installedMethods,
            isolate,
            &raw const installedMethods,
        );
    }
}

impl V8Console_CommandLineAPIScope {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).m_isolate }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::Get(&raw const (*this).m_context.base, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn global(this: *const Self) -> Local<Object> {
        PersistentBase::<Object>::Get(&raw const (*this).m_global.base, Self::isolate(this))
    }
}

impl V8Console {
    #[inline]
    pub unsafe fn clearInspector(this: *mut Self) {
        (*this).m_inspector = std::ptr::null_mut::<V8InspectorImpl>();
        TracedReferenceBase::Reset(&raw mut (*this).m_taskTemplate.base.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Console_CommandLineAPIData {
    pub m_console: BasicMember_V8Console_93c9,
    pub m_sessionId: i32,
}

impl V8Console_CommandLineAPIData {
    pub const kPointerTag: CppHeapPointerTag = kInspectorCommandLineAPIDataTag;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, console: *mut V8Console, sessionId: i32) {
        BasicMember_V8Console_93c9::internal_ctor_T_5f805(&raw mut (*this).m_console, console);
        (*this).m_sessionId = sessionId;
    }

    #[inline]
    pub unsafe fn console(this: *const Self) -> *mut V8Console {
        BasicMember_V8Console_93c9::internal_Get_const_8bca7(&raw const (*this).m_console)
    }

    #[inline]
    pub unsafe fn sessionId(this: *const Self) -> i32 { (*this).m_sessionId }
}

impl V8Console {
    #[inline]
    pub unsafe fn call_createTask(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::Value::<Self>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(Self::kPointerTag, Self::kPointerTag),
        );
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::createTask(console, info);
    }

    #[inline]
    pub unsafe fn call_memoryGetterCallback(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::Value::<Self>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(Self::kPointerTag, Self::kPointerTag),
        );
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::memoryGetterCallback(console, info);
    }

    #[inline]
    pub unsafe fn call_memorySetterCallback(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::Value::<Self>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(Self::kPointerTag, Self::kPointerTag),
        );
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::memorySetterCallback(console, info);
    }

    #[inline]
    pub unsafe fn call_copyCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::copyCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_debugFunctionCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::debugFunctionCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_inspectCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::inspectCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_inspectedObject0(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::inspectedObject0(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_inspectedObject1(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::inspectedObject1(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_inspectedObject2(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::inspectedObject2(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_inspectedObject3(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::inspectedObject3(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_inspectedObject4(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::inspectedObject4(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_keysCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::keysCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_lastEvaluationResultCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::lastEvaluationResultCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_monitorFunctionCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::monitorFunctionCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_queryObjectsCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::queryObjectsCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_undebugFunctionCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::undebugFunctionCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_unmonitorFunctionCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::unmonitorFunctionCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_valuesCallback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::Value::<V8Console_CommandLineAPIData>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(V8Console_CommandLineAPIData::kPointerTag, V8Console_CommandLineAPIData::kPointerTag),
        );
        rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
        let console = V8Console_CommandLineAPIData::console(data);
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        Self::valuesCallback(console, info, V8Console_CommandLineAPIData::sessionId(data));
    }

    #[inline]
    pub unsafe fn call_Clear(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::Value::<Self>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(Self::kPointerTag, Self::kPointerTag),
        );
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        Self::Clear(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_Dir(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::Value::<Self>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(Self::kPointerTag, Self::kPointerTag),
        );
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        Self::Dir(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_DirXml(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::Value::<Self>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(Self::kPointerTag, Self::kPointerTag),
        );
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        Self::DirXml(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_Profile(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::Value::<Self>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(Self::kPointerTag, Self::kPointerTag),
        );
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        Self::Profile(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_ProfileEnd(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::Value::<Self>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(Self::kPointerTag, Self::kPointerTag),
        );
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        Self::ProfileEnd(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_Table(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::Value::<Self>(
            Local::<CppHeapExternal>::op_arrow(
                &FunctionCallbackInfo::<Value>::DataV2::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                .v8_As_const_432_fa655::<CppHeapExternal>(),
            ),
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            TagRange::new_T(Self::kPointerTag, Self::kPointerTag),
        );
        rt::check!(!console.is_null(), V8_Fatal, c"(console) != nullptr");
        rt::check!(!(*console).m_inspector.is_null(), V8_Fatal, c"(console->m_inspector) != nullptr");
        rt::local!(args, ConsoleCallArguments);
        ConsoleCallArguments::ctor(args, info);
        Self::Table(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn inspectedObject0(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        Self::inspectedObject(this, info, sessionId, 0);
    }

    #[inline]
    pub unsafe fn inspectedObject1(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        Self::inspectedObject(this, info, sessionId, 1);
    }

    #[inline]
    pub unsafe fn inspectedObject2(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        Self::inspectedObject(this, info, sessionId, 2);
    }

    #[inline]
    pub unsafe fn inspectedObject3(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        Self::inspectedObject(this, info, sessionId, 3);
    }

    #[inline]
    pub unsafe fn inspectedObject4(this: *mut Self, info: *const FunctionCallbackInfo<Value>, sessionId: i32) {
        Self::inspectedObject(this, info, sessionId, 4);
    }
}

/// *
/// Each JS task object created via `console.createTask` has a corresponding
/// `TaskInfo` object on the C++ side (in a 1:1 relationship).
///
/// `TaskInfo` is an Oilpan object wrapped in the JS task object.
///
/// `TaskInfo` holds all the necessary information we need to properly cancel
/// the corresponding async task when the JS task object gets GC'ed and its
/// destructor runs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskInfo {
    pub base: Object_Wrappable,
    /// We store an off-heap pointer to the isolate so we can safely look up the
    /// inspector during ~TaskInfo() via v8::debug::GetInspector(m_isolate).
    /// Dereferencing m_console during sweeping is prohibited by Oilpan rules
    /// since V8Console is an on-heap object that might have already been swept.
    /// Furthermore, GetInspector provides robust protection against teardown
    /// races: if the inspector shuts down before TaskInfo is destructed, V8
    /// automatically clears the isolate's inspector pointer, ensuring
    /// GetInspector safely returns nullptr.
    pub m_isolate: *mut Isolate,
    pub m_console: BasicMember_V8Console_93c9,
    /// Task IDs must be unique across the entire process, but they are generated
    /// in multiple places (e.g. in Blink), making synchronization complex. To
    /// avoid coordinated ID generation, we use the memory allocator as an ID
    /// generator by using an allocation address as the ID. In principle, we could
    /// use the `this` pointer, but since TaskInfo is an Oilpan object, a future
    /// moving GC could cause the `this` pointer address to change over time.
    /// Therefore, we perform the smallest possible allocation and use the address
    /// of that memory. It is stored in a std::unique_ptr so that the memory gets
    /// deallocated eventually.
    pub m_id: unique_ptr_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskInfo_vtable {
    pub destroy: unsafe fn(*mut TaskInfo),
    pub delete: unsafe fn(*mut TaskInfo),
    pub GetHumanReadableName: unsafe fn(*const TaskInfo) -> *const i8,
    pub GetWrapperTypeInfo: unsafe fn(*const TaskInfo) -> *const Object_WrapperTypeInfo,
    pub Trace: unsafe fn(*const TaskInfo, *mut Visitor),
}

pub static TaskInfo_VTABLE: rt::Const<(rt::VTable<TaskInfo_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskInfo_vtable {
        destroy: TaskInfo::dtor,
        delete: |p0| unsafe {
            TaskInfo::dtor(p0);
            GarbageCollected::<Object_Wrappable>::op_delete(p0 as *mut rt::c_void);
        },
        GetHumanReadableName: |p0| unsafe { Object_Wrappable::GetHumanReadableName(p0 as *const Object_Wrappable) },
        GetWrapperTypeInfo: |p0| unsafe { Object_Wrappable::GetWrapperTypeInfo(p0 as *const Object_Wrappable) },
        Trace: TaskInfo::Trace,
    },
},));

impl TaskInfo {
    /// For these task IDs we duplicate the ID logic from blink and use even
    /// pointers compared to the odd IDs we use for promises. This guarantees that
    /// we don't have any conflicts between task IDs.
    #[inline]
    pub unsafe fn Id(this: *const Self) -> *mut rt::c_void { (((*this).m_id.get() as usize) << 1) as *mut rt::c_void }
}
