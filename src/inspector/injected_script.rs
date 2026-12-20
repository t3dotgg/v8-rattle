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

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, Value_vtable};
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, DeepSerializedValue, DeepSerializedValue_DeepSerializedValueBuilder, ExceptionDetails,
    ExceptionDetails_ExceptionDetailsBuilder, InternalPropertyDescriptor,
    InternalPropertyDescriptor_InternalPropertyDescriptorBuilder, ObjectPreview, PrivatePropertyDescriptor,
    PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder, PropertyDescriptor,
    PropertyDescriptor_PropertyDescriptorBuilder, PropertyPreview, RemoteObject, RemoteObject_TypeEnum_Undefined,
};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_data::Data;
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_inspector::{V8Inspector, V8InspectorClient_vtable};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Number, Primitive, String_, Undefined, new_string_type};
use crate::include::v8_promise::{Promise, Promise_Resolver};
use crate::include::v8_template::constructor_behavior;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__hash_table::__Cr_op_eq_T_T_6fbb5;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_51e9_751e9, __Cr_unique_ptr_DeepSerializedValue_2f7ec, __Cr_unique_ptr_RemoteObject_46b3c,
    make_unique_T_712, unique_ptr_1129, unique_ptr_37ce, unique_ptr_CommandLineAPIScope, unique_ptr_CustomPreview,
    unique_ptr_DictionaryValue, unique_ptr_ExceptionDetails, unique_ptr_ObjectPreview,
    unique_ptr_ProtocolPromiseHandler, unique_ptr_RemoteCallFrameId, unique_ptr_RemoteObjectId,
    unique_ptr_V8StackTraceImpl, unique_ptr_WrapOptions, unique_ptr_f3a3,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_SideEffectCheckScope_0};
use crate::lib::__tree::{__tree_const_iterator_055c, __tree_iterator_a7fc, __tree_node_05fb};
use crate::lib::__utility::pair::{__Cr_get_T_598_adfe9, __Cr_get_T_598_ee0ff};
use crate::lib::__vector::vector::{
    vector_0004, vector_InternalPropertyMirror, vector_JsType, vector_PrivatePropertyMirror, vector_PropertyMirror,
    vector_String16, vector_db6f, vector_i32, vector_unique_ptr_PropertyDescriptor, vector_unique_ptr_PropertyPreview,
};
use crate::lib::map::{__Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_isize_6e5c};
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, unordered_map_String16_PropertyPreview_ptr,
    unordered_map_String16_vector_i32, unordered_map_i32_Global_Value, unordered_map_i32_String16,
};
use crate::lib::unordered_set::{unordered_set_String16, unordered_set_shared_ptr_EvaluateCallback};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kMaxInt;
use crate::src::copies::base::logging::{CmpEQImpl_isize_i32, CmpNEImpl_8afe, CmpNEImpl_dd16};
use crate::src::debug::debug_interface::{
    DisableBreakScope, ExceptionBreakState, GetInspector, GetMessageFromPromise, NoBreakOnException,
    SideEffectCheckScope,
};
use crate::src::inspector::custom_preview::{CustomPreviewBudget, generateCustomPreview, kMaxCustomPreviewDepth};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::remote_object_id::{RemoteCallFrameId, RemoteObjectId, RemoteObjectIdBase};
use crate::src::inspector::string_16::{String16, op_add};
use crate::src::inspector::string_util::{toProtocolString, toV8String};
use crate::src::inspector::v8_console::{V8Console, V8Console_CommandLineAPIScope};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapOptions, WrapSerializationOptions, wrap_mode};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::{
    V8InspectorSessionImpl, V8InspectorSessionImpl_KeepSessionAliveScope,
};
use crate::src::inspector::v8_serialization_duplicate_tracker::V8SerializationDuplicateTracker;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::inspector::value_mirror::{
    PropertyMirror, ValueMirror, ValueMirrorBase, ValueMirror_PropertyAccumulator, ValueMirror_vtable,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::json::ConvertCBORToJSON_vector_u8_ptr;
use crate::third_party::inspector_protocol::crdtp::protocol_core::ProtocolObject;
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::SpanFrom_T;

pub static kGlobalHandleLabel: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"DevTools console"));

pub unsafe fn isResolvableNumberLike(query: *mut String16) -> bool {
    rt::temp!(t_1, String16);
    rt::temp!(t_2, String16);
    rt::temp!(t_3, String16);
    String16::ctor_i8_ptr(t_1.p(), c"Infinity".as_ptr());
    String16::op_eq(query, t_1.live())
        || String16::op_eq(query, {
            String16::ctor_i8_ptr(t_2.p(), c"-Infinity".as_ptr());
            t_2.live()
        })
        || String16::op_eq(query, {
            String16::ctor_i8_ptr(t_3.p(), c"NaN".as_ptr());
            t_3.live()
        })
}

impl EvaluateCallback {
    pub unsafe fn sendSuccess(
        mut callback: weak_ptr<Self>,
        injectedScript: *mut InjectedScript,
        mut result: __Cr_unique_ptr_RemoteObject_46b3c,
        mut exceptionDetails: unique_ptr_ExceptionDetails,
    ) {
        let _callback = rt::guard(&raw mut callback);
        let _result = rt::guard(&raw mut result);
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        let mut cb = weak_ptr::<Self>::lock(&raw const callback);
        let _cb = rt::guard(&raw mut cb);
        if !cb.__Cr_to_bool_const_8afed() {
            return;
        }
        InjectedScript::deleteEvaluateCallback(injectedScript, <shared_ptr<Self>>::__Cr_new_T_d58d3(cb));
        let _cmp = CmpEQImpl_isize_i32(cb.use_count(), 1);
        rt::check!(_cmp, V8_Fatal, c"cb.use_count() == 1");
        let this_1 = cb.op_arrow();
        ((**(this_1 as *const *const EvaluateCallback_vtable)).sendSuccess)(
            this_1,
            rt::same_bytes(__Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut result)),
            rt::same_bytes(unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails)),
        );
    }

    pub unsafe fn sendFailure(
        mut callback: weak_ptr<Self>,
        injectedScript: *mut InjectedScript,
        response: *const DispatchResponse,
    ) {
        let _callback = rt::guard(&raw mut callback);
        let mut cb = weak_ptr::<Self>::lock(&raw const callback);
        let _cb = rt::guard(&raw mut cb);
        if !cb.__Cr_to_bool_const_8afed() {
            return;
        }
        InjectedScript::deleteEvaluateCallback(injectedScript, <shared_ptr<Self>>::__Cr_new_T_d58d3(cb));
        let _cmp = CmpEQImpl_isize_i32(cb.use_count(), 1);
        rt::check!(_cmp, V8_Fatal, c"cb.use_count() == 1");
        let this_1 = cb.op_arrow();
        ((**(this_1 as *const *const EvaluateCallback_vtable)).sendFailure)(this_1, response);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript_ProtocolPromiseHandler {
    pub m_inspector: *mut V8InspectorImpl,
    pub m_sessionId: i32,
    pub m_contextGroupId: i32,
    pub m_executionContextId: i32,
    pub m_objectGroup: String16,
    pub m_wrapOptions: unique_ptr_WrapOptions,
    pub m_replMode: bool,
    pub m_isActive: bool,
    pub m_callback: weak_ptr<EvaluateCallback>,
    pub m_evaluationResult: Global<Promise>,
}

impl InjectedScript_ProtocolPromiseHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global::<Promise>::dtor(&raw mut (*this).m_evaluationResult);
        weak_ptr::<EvaluateCallback>::dtor(&raw mut (*this).m_callback);
        unique_ptr_WrapOptions::__Cr_dtor_d904d(&raw mut (*this).m_wrapOptions);
        String16::dtor(&raw mut (*this).m_objectGroup);
    }

    #[inline]
    pub unsafe fn add(
        mut session: *mut V8InspectorSessionImpl,
        context: Local<Context>,
        value: Local<Value>,
        mut executionContextId: i32,
        objectGroup: *const String16,
        mut wrapOptions: unique_ptr_WrapOptions,
        mut replMode: bool,
        mut callback: weak_ptr<EvaluateCallback>,
    ) {
        let _wrapOptions = rt::guard(&raw mut wrapOptions);
        let _callback = rt::guard(&raw mut callback);
        rt::local!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, session, executionContextId);
        let _scope = rt::guard(scope);
        rt::local!(response, DispatchResponse);
        InjectedScript_Scope::initialize(response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            return;
        }
        let mut resolver = Local::<Promise_Resolver>::new();
        let mut promise: Local<Promise> = if Value::IsPromise(Local::<Value>::op_arrow(&raw const value)) {
            // If value is a promise, we can chain the handlers directly onto `value`.
            value.v8_As_const_432_fa655::<Promise>()
        } else {
            // Otherwise we do `Promise.resolve(value)`.
            rt::check!(!replMode, V8_Fatal, c"!replMode");
            if !MaybeLocal::<Promise_Resolver>::v8_ToLocal_T_const_756_2b9e9(
                &Promise_Resolver::New(context),
                &raw mut resolver,
            ) {
                {
                    rt::temp!(t_1, DispatchResponse);
                    EvaluateCallback::sendFailure(
                        weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d(callback),
                        InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                        {
                            DispatchResponse::InternalError(t_1.p());
                            t_1.live()
                        },
                    );
                }
                return;
            }
            if !Promise_Resolver::Resolve(Local::<Promise_Resolver>::op_arrow(&raw const resolver), context, value)
                .FromMaybe(&false)
            {
                {
                    rt::temp!(t_2, DispatchResponse);
                    EvaluateCallback::sendFailure(
                        weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d(callback),
                        InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                        {
                            DispatchResponse::InternalError(t_2.p());
                            t_2.live()
                        },
                    );
                }
                return;
            }
            Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(&raw const resolver))
        };
        let inspector = V8InspectorSessionImpl::inspector(session);
        let handlerId = PromiseHandlerTracker::create_afaa(
            V8InspectorImpl::promiseHandlerTracker(inspector),
            &raw mut session,
            &raw mut executionContextId,
            objectGroup,
            &raw mut wrapOptions,
            &raw mut replMode,
            &raw mut callback,
            &raw mut promise,
        );
        let data = Number::New(V8InspectorImpl::isolate(inspector), handlerId as f64);
        let thenCallbackFunction = MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
            context,
            Some(Self::thenCallback_FunctionCallbackInfo_Value_ref),
            Local::<Data>::new_T_373::<Number>(data),
            0,
            constructor_behavior::kThrow,
            side_effect_type::kHasSideEffect,
        ));
        let catchCallbackFunction = MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
            context,
            Some(Self::catchCallback_FunctionCallbackInfo_Value_ref),
            Local::<Data>::new_T_373::<Number>(data),
            0,
            constructor_behavior::kThrow,
            side_effect_type::kHasSideEffect,
        ));
        if Promise::Then_Local_Function(
            Local::<Promise>::op_arrow(&raw const promise),
            context,
            thenCallbackFunction,
            catchCallbackFunction,
        )
        .IsEmpty()
        {
            // Re-initialize after returning from JS.
            rt::local!(new_response, DispatchResponse);
            InjectedScript_Scope::initialize(new_response, scope as *mut InjectedScript_Scope);
            let _new_response = rt::guard(new_response);
            if !DispatchResponse::IsSuccess(new_response) {
                return;
            }
            {
                rt::temp!(t_3, DispatchResponse);
                EvaluateCallback::sendFailure(
                    weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d(callback),
                    InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                    {
                        DispatchResponse::InternalError(t_3.p());
                        t_3.live()
                    },
                );
            }
        }
    }

    #[inline]
    pub unsafe fn GetDotReplResultString(isolate: *mut Isolate) -> Local<String_> {
        // TODO(szuend): Cache the string in a v8::Persistent handle.
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromOneByte(
            isolate,
            c".repl_result".as_ptr() as *const u8,
            new_string_type::kNormal,
            -1,
        ))
    }

    #[inline]
    pub unsafe fn thenCallback_FunctionCallbackInfo_Value_ref(info: *const FunctionCallbackInfo<Value>) {
        let handlerId: isize = rt::f64_to_isize(Number::Value(Local::<Number>::op_arrow(
            &FunctionCallbackInfo::<Value>::DataV2::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<Value>()
            .v8_As_const_432_fa655::<Number>(),
        )));
        let handlerTracker =
            V8InspectorImpl::promiseHandlerTracker(GetInspector(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)) as *mut V8InspectorImpl);
        // We currently store the handlers with the inspector. In rare cases the
        // inspector dies (discarding the handler) with the micro task queue
        // running after. Don't do anything in that case.
        let handler = PromiseHandlerTracker::get(handlerTracker, handlerId);
        if handler.is_null() {
            return;
        }
        let value: Local<Value> = if FunctionCallbackInfo::<Value>::Length(info) > 0 {
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
        } else {
            Undefined(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info))
            .v8_As_const_432_fa655::<Value>()
        };
        Self::thenCallback(handler, value);
        PromiseHandlerTracker::discard(handlerTracker, handlerId, promise_handler_tracker_discard_reason::kFulfilled);
    }

    #[inline]
    pub unsafe fn catchCallback_FunctionCallbackInfo_Value_ref(info: *const FunctionCallbackInfo<Value>) {
        let handlerId: isize = rt::f64_to_isize(Number::Value(Local::<Number>::op_arrow(
            &FunctionCallbackInfo::<Value>::DataV2::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
            .v8_As_const_432_fa655::<Value>()
            .v8_As_const_432_fa655::<Number>(),
        )));
        let handlerTracker =
            V8InspectorImpl::promiseHandlerTracker(GetInspector(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)) as *mut V8InspectorImpl);
        // We currently store the handlers with the inspector. In rare cases the
        // inspector dies (discarding the handler) with the micro task queue
        // running after. Don't do anything in that case.
        let handler = PromiseHandlerTracker::get(handlerTracker, handlerId);
        if handler.is_null() {
            return;
        }
        let value: Local<Value> = if FunctionCallbackInfo::<Value>::Length(info) > 0 {
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
        } else {
            Undefined(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info))
            .v8_As_const_432_fa655::<Value>()
        };
        Self::catchCallback(handler, value);
        PromiseHandlerTracker::discard(handlerTracker, handlerId, promise_handler_tracker_discard_reason::kFulfilled);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        executionContextId: i32,
        objectGroup: *const String16,
        mut wrapOptions: unique_ptr_WrapOptions,
        replMode: bool,
        mut callback: weak_ptr<EvaluateCallback>,
        evaluationResult: Local<Promise>,
    ) {
        let _wrapOptions = rt::guard(&raw mut wrapOptions);
        let _callback = rt::guard(&raw mut callback);
        (*this).m_inspector = V8InspectorSessionImpl::inspector(session);
        (*this).m_sessionId = V8InspectorSessionImpl::sessionId(session);
        (*this).m_contextGroupId = V8InspectorSessionImpl::contextGroupId(session);
        (*this).m_executionContextId = executionContextId;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_objectGroup, objectGroup);
        (*this).m_wrapOptions = unique_ptr_WrapOptions::new(&raw mut wrapOptions);
        (*this).m_replMode = replMode;
        (*this).m_isActive = false;
        (*this).m_callback = weak_ptr::<EvaluateCallback>::__Cr_new_T_c68df(&raw mut callback);
        (*this).m_evaluationResult =
            Global::<Promise>::new_Isolate_ptr_T_367(V8InspectorImpl::isolate((*this).m_inspector), evaluationResult);
    }

    #[inline]
    pub unsafe fn makeWeak(this: *mut Self, id: isize) {
        if (*this).m_isActive
            || (*this).m_evaluationResult.base.base.IsEmpty()
            || PersistentBase::<Promise>::IsWeak(&raw const (*this).m_evaluationResult.base)
        {
            return;
        }
        PersistentBase::<Promise>::SetWeak_T::<isize>(
            &raw mut (*this).m_evaluationResult.base,
            id as usize as *mut isize,
            Some(Self::cleanup),
            weak_callback_type::kParameter,
        );
    }

    #[inline]
    pub unsafe fn cleanup(data: *const WeakCallbackInfo<isize>) {
        let id = <WeakCallbackInfo<isize>>::GetParameter(data) as usize as isize;
        let handlerTracker = V8InspectorImpl::promiseHandlerTracker(
            GetInspector(<WeakCallbackInfo<isize>>::GetIsolate(data)) as *mut V8InspectorImpl,
        );
        // {discard} deletes the {ProtocolPromiseHandler} which resets the handle.
        PromiseHandlerTracker::discard(handlerTracker, id, promise_handler_tracker_discard_reason::kPromiseCollected);
    }

    #[inline]
    pub unsafe fn thenCallback(this: *mut Self, value: Local<Value>) {
        (*this).m_isActive = true;
        // We don't need the m_evaluationResult in the `thenCallback`, but we also
        // don't want `cleanup` running in case we re-enter JS.
        PersistentBase::<Promise>::Reset(&raw mut (*this).m_evaluationResult.base);
        let session = V8InspectorImpl::sessionById((*this).m_inspector, (*this).m_contextGroupId, (*this).m_sessionId);
        if session.is_null() {
            return;
        }
        let _keepAlive = rt::scoped(V8InspectorSessionImpl_KeepSessionAliveScope::new(session));
        rt::local!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, session, (*this).m_executionContextId);
        let _scope = rt::guard(scope);
        rt::local!(response, DispatchResponse);
        InjectedScript_Scope::initialize(response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            return;
        }
        // In REPL mode the result is additionally wrapped in an object.
        // The evaluation result can be found at ".repl_result".
        let mut result = value;
        if (*this).m_replMode {
            let mut object = Local::<Object>::new();
            if !MaybeLocal::<Object>::v8_ToLocal_T_const_756_2b9e9(
                &Value::ToObject(
                    Local::<Value>::op_arrow(&raw const result),
                    InjectedScript_Scope::context(scope as *const InjectedScript_Scope),
                ),
                &raw mut object,
            ) {
                EvaluateCallback::sendFailure(
                    weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*this).m_callback),
                    InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                    response,
                );
                return;
            }
            let name = Self::GetDotReplResultString(V8InspectorImpl::isolate((*this).m_inspector));
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const object),
                    InjectedScript_Scope::context(scope as *const InjectedScript_Scope),
                    Local::<Value>::new_T_373::<String_>(name),
                ),
                &raw mut result,
            ) {
                EvaluateCallback::sendFailure(
                    weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*this).m_callback),
                    InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                    response,
                );
                return;
            }
        }
        let mut wrappedValue = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        let _wrappedValue = rt::guard(&raw mut wrappedValue);
        let mut exceptionDetails = unique_ptr_ExceptionDetails::new_157();
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        // throwOnSideEffect
        {
            rt::temp!(t_1, DispatchResponse);
            InjectedScript::wrapEvaluateResult(
                t_1.p(),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                MaybeLocal::<Value>::v8_new_T_741_65e77(result),
                InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope),
                &raw const (*this).m_objectGroup,
                (*this).m_wrapOptions.op_deref(),
                false,
                &raw mut wrappedValue,
                &raw mut exceptionDetails,
            );
            DispatchResponse::op_assign(response, t_1.live());
        }
        if !DispatchResponse::IsSuccess(response) {
            EvaluateCallback::sendFailure(
                weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*this).m_callback),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                response,
            );
            return;
        }
        EvaluateCallback::sendSuccess(
            weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*this).m_callback),
            InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut wrappedValue),
            unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
        );
    }

    #[inline]
    pub unsafe fn catchCallback(this: *mut Self, result: Local<Value>) {
        (*this).m_isActive = true;
        // Hold strongly onto m_evaluationResult now to prevent `cleanup` from
        // running in case any code below triggers GC.
        if PersistentBase::<Promise>::IsWeak(&raw const (*this).m_evaluationResult.base) {
            PersistentBase::<Promise>::ClearWeak(&raw mut (*this).m_evaluationResult.base);
        }
        let session = V8InspectorImpl::sessionById((*this).m_inspector, (*this).m_contextGroupId, (*this).m_sessionId);
        if session.is_null() {
            return;
        }
        let _keepAlive = rt::scoped(V8InspectorSessionImpl_KeepSessionAliveScope::new(session));
        rt::local!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, session, (*this).m_executionContextId);
        let _scope = rt::guard(scope);
        rt::local!(response, DispatchResponse);
        InjectedScript_Scope::initialize(response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            return;
        }
        let mut wrappedValue = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        let _wrappedValue = rt::guard(&raw mut wrappedValue);
        {
            rt::temp!(t_1, DispatchResponse);
            InjectedScript::wrapObject(
                t_1.p(),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                result,
                &raw const (*this).m_objectGroup,
                (*this).m_wrapOptions.op_deref(),
                &raw mut wrappedValue,
            );
            DispatchResponse::op_assign(response, t_1.live());
        }
        if !DispatchResponse::IsSuccess(response) {
            EvaluateCallback::sendFailure(
                weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*this).m_callback),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                response,
            );
            return;
        }
        let isolate = V8InspectorImpl::isolate(V8InspectorSessionImpl::inspector(session));
        let maybeMessage: MaybeLocal<Message> = if (*this).m_evaluationResult.base.base.IsEmpty() {
            MaybeLocal::<Message>::new()
        } else {
            GetMessageFromPromise(PersistentBase::<Promise>::Get(&raw const (*this).m_evaluationResult.base, isolate))
        };
        let mut message = Local::<Message>::new();
        // In case a MessageObject was attached to the rejected promise, we
        // construct the exception details from the message object. Otherwise
        // we try to capture a fresh stack trace.
        if MaybeLocal::<Message>::v8_ToLocal_T_const_756_2b9e9(&raw const maybeMessage, &raw mut message) {
            let exception = result;
            let this_2 = V8InspectorImpl::client(V8InspectorSessionImpl::inspector(session));
            ((**(this_2 as *const *const V8InspectorClient_vtable)).dispatchError)(
                this_2,
                rt::same_bytes(InjectedScript_Scope::context(scope as *const InjectedScript_Scope)),
                rt::same_bytes(message),
                rt::same_bytes(exception),
            );
            let mut exceptionDetails = unique_ptr_ExceptionDetails::new_157();
            let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
            {
                rt::temp!(t_3, DispatchResponse);
                InjectedScript::createExceptionDetails_Local_Message(
                    t_3.p(),
                    InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                    message,
                    exception,
                    &raw const (*this).m_objectGroup,
                    &raw mut exceptionDetails,
                );
                DispatchResponse::op_assign(response, t_3.live());
            }
            if !DispatchResponse::IsSuccess(response) {
                EvaluateCallback::sendFailure(
                    weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*this).m_callback),
                    InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                    response,
                );
                return;
            }
            EvaluateCallback::sendSuccess(
                weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*this).m_callback),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut wrappedValue),
                unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
            );
            return;
        }
        rt::local!(messageString, String16);
        String16::ctor(messageString);
        let _messageString = rt::guard(messageString);
        let mut stack = unique_ptr_V8StackTraceImpl::new_157();
        let _stack = rt::guard(&raw mut stack);
        if Value::IsNativeError(Local::<Value>::op_arrow(&raw const result)) {
            let mut detail = Local::<String_>::new();
            if MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
                &Value::ToDetailString(
                    Local::<Value>::op_arrow(&raw const result),
                    Isolate::GetCurrentContext(isolate),
                ),
                &raw mut detail,
            ) {
                {
                    rt::temp!(t_5, String16);
                    rt::temp!(t_4, String16);
                    op_add(t_4.p(), c" ".as_ptr(), {
                        toProtocolString(t_5.p(), isolate, detail);
                        t_5.live()
                    });
                    String16::v8_inspector_op_assign_String16_ref_3cee2(messageString, t_4.live());
                }
            }
            let stackTrace = Exception::GetStackTrace(result);
            if !stackTrace.base.base.IsEmpty() {
                unique_ptr_V8StackTraceImpl::op_assign_unique_ptr_V8StackTraceImpl_ref(
                    &raw mut stack,
                    &mut rt::scoped(V8Debugger::createStackTrace(
                        V8InspectorImpl::debugger((*this).m_inspector),
                        stackTrace,
                    ))
                    .0,
                );
            }
        }
        if !stack.to_bool() {
            unique_ptr_V8StackTraceImpl::op_assign_unique_ptr_V8StackTraceImpl_ref(
                &raw mut stack,
                &mut rt::scoped(V8Debugger::captureStackTrace(V8InspectorImpl::debugger((*this).m_inspector), true)).0,
            );
        }
        // REPL mode implicitly handles the script like an async function.
        // Do not prepend the '(in promise)' prefix for these exceptions since that
        // would be confusing for the user. The stringified error is part of the
        // exception and does not need to be added in REPL mode, otherwise it would
        // be printed twice.
        let mut exceptionDetailsText = rt::room!(String16);
        if (*this).m_replMode {
            String16::ctor_i8_ptr(&raw mut exceptionDetailsText, c"Uncaught".as_ptr());
        } else {
            op_add(&raw mut exceptionDetailsText, c"Uncaught (in promise)".as_ptr(), messageString);
        }
        let _exceptionDetailsText = rt::guard(&raw mut exceptionDetailsText);
        let mut exceptionDetails = ExceptionDetails_ExceptionDetailsBuilder::<30>::build(
            ExceptionDetails_ExceptionDetailsBuilder::<14>::setColumnNumber(
                ExceptionDetails_ExceptionDetailsBuilder::<6>::setLineNumber(
                    ExceptionDetails_ExceptionDetailsBuilder::<2>::setText(
                        ExceptionDetails_ExceptionDetailsBuilder::<0>::setExceptionId(
                            &mut rt::scoped(ExceptionDetails::create()).0,
                            V8InspectorImpl::nextExceptionId((*this).m_inspector) as i32,
                        ),
                        &raw const exceptionDetailsText,
                    ),
                    if stack.to_bool()
                        && !{
                            let this_6 = stack.op_arrow() as *const V8StackTraceImpl;
                            V8StackTraceImpl::isEmpty(this_6)
                        }
                    {
                        let this_7 = stack.op_arrow() as *const V8StackTraceImpl;
                        V8StackTraceImpl::topLineNumber(this_7)
                    } else {
                        0
                    },
                ),
                if stack.to_bool()
                    && !{
                        let this_8 = stack.op_arrow() as *const V8StackTraceImpl;
                        V8StackTraceImpl::isEmpty(this_8)
                    }
                {
                    let this_9 = stack.op_arrow() as *const V8StackTraceImpl;
                    V8StackTraceImpl::topColumnNumber(this_9)
                } else {
                    0
                },
            ),
        );
        let _exceptionDetails_2 = rt::guard(&raw mut exceptionDetails);
        {
            rt::temp!(t_10, DispatchResponse);
            InjectedScript::addExceptionToDetails(
                t_10.p(),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                result,
                exceptionDetails.get(),
                &raw const (*this).m_objectGroup,
            );
            DispatchResponse::op_assign(response, t_10.live());
        }
        if !DispatchResponse::IsSuccess(response) {
            EvaluateCallback::sendFailure(
                weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*this).m_callback),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                response,
            );
            return;
        }
        if stack.to_bool() {
            ExceptionDetails::setStackTrace(
                exceptionDetails.op_arrow(),
                V8StackTraceImpl::buildInspectorObjectImpl(
                    stack.op_arrow(),
                    V8InspectorImpl::debugger((*this).m_inspector),
                ),
            );
        }
        if stack.to_bool()
            && !{
                let this_11 = stack.op_arrow() as *const V8StackTraceImpl;
                V8StackTraceImpl::isEmpty(this_11)
            }
        {
            {
                rt::temp!(t_12, String16);
                ExceptionDetails::setScriptId(exceptionDetails.op_arrow(), {
                    String16::fromInteger(t_12.p(), {
                        let this_13 = stack.op_arrow() as *const V8StackTraceImpl;
                        V8StackTraceImpl::topScriptId(this_13)
                    });
                    t_12.live()
                });
            }
        }
        EvaluateCallback::sendSuccess(
            weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*this).m_callback),
            InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut wrappedValue),
            unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
        );
    }
}

impl InjectedScript {
    pub unsafe fn ctor(this: *mut Self, context: *mut InspectedContext, sessionId: i32) {
        (*this).m_context = context;
        (*this).m_sessionId = sessionId;
        (*this).m_lastEvaluationResult = Global::<Value>::new();
        (*this).m_commandLineAPI = Global::<Object>::new();
        (*this).m_lastBoundObjectId = 1;
        (*this).m_idToWrappedObject = unordered_map_i32_Global_Value::new();
        (*this).m_idToObjectGroupName = unordered_map_i32_String16::new();
        (*this).m_nameToObjectGroup = unordered_map_String16_vector_i32::new();
        (*this).m_evaluateCallbacks = unordered_set_shared_ptr_EvaluateCallback::new();
        (*this).m_customPreviewEnabled = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::discardEvaluateCallbacks(this);
        unordered_set_shared_ptr_EvaluateCallback::__Cr_dtor_da333(&raw mut (*this).m_evaluateCallbacks);
        unordered_map_String16_vector_i32::__Cr_dtor_d7ded(&raw mut (*this).m_nameToObjectGroup);
        unordered_map_i32_String16::__Cr_dtor_5d598(&raw mut (*this).m_idToObjectGroupName);
        unordered_map_i32_Global_Value::__Cr_dtor_c2235(&raw mut (*this).m_idToWrappedObject);
        Global::<Object>::dtor(&raw mut (*this).m_commandLineAPI);
        Global::<Value>::dtor(&raw mut (*this).m_lastEvaluationResult);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccumulator {
    pub base: ValueMirror_PropertyAccumulator,
    pub m_mirrors: *mut vector_PropertyMirror,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccumulator_vtable {
    pub destroy: unsafe fn(*mut PropertyAccumulator),
    pub delete: unsafe fn(*mut PropertyAccumulator),
    pub Add: unsafe fn(*mut PropertyAccumulator, *mut PropertyMirror) -> bool,
}

pub static PropertyAccumulator_VTABLE: rt::Const<(rt::VTable<PropertyAccumulator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PropertyAccumulator_vtable {
            destroy: PropertyAccumulator::dtor,
            delete: |p0| unsafe {
                PropertyAccumulator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Add: PropertyAccumulator::Add,
        },
    },));

impl PropertyAccumulator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ValueMirror_PropertyAccumulator::dtor(this as *mut ValueMirror_PropertyAccumulator);
    }

    #[inline]
    pub unsafe fn new(mirrors: *mut vector_PropertyMirror) -> Self {
        let mut this = Self { base: ValueMirror_PropertyAccumulator::new(), m_mirrors: mirrors };
        this.base.vptr = &raw const PropertyAccumulator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, mirror: *mut PropertyMirror) -> bool {
        vector_PropertyMirror::push_back_PropertyMirror_ref((*this).m_mirrors, mirror);
        true
    }
}

impl InjectedScript {
    pub unsafe fn getProperties(
        ret: *mut DispatchResponse,
        this: *mut Self,
        object: Local<Object>,
        groupName: *const String16,
        ownProperties: bool,
        accessorPropertiesOnly: bool,
        nonIndexedPropertiesOnly: bool,
        wrapOptions: *const WrapOptions,
        properties: *mut unique_ptr_37ce,
        exceptionDetails: *mut unique_ptr_ExceptionDetails,
    ) {
        let _handles = rt::scoped(HandleScope::new(InspectedContext::isolate((*this).m_context)));
        let context = InspectedContext::context((*this).m_context);
        let isolate = InspectedContext::isolate((*this).m_context);
        let sessionId = (*this).m_sessionId;
        rt::local!(tryCatch, TryCatch);
        TryCatch::ctor(tryCatch, isolate);
        let _tryCatch = rt::guard(tryCatch);
        unique_ptr_37ce::op_assign_unique_ptr_37ce_ref(
            properties,
            &mut rt::scoped(make_unique_T_712::<vector_unique_ptr_PropertyDescriptor>(
                vector_unique_ptr_PropertyDescriptor::new(),
            ))
            .0,
        );
        let mut mirrors = vector_PropertyMirror::new();
        let _mirrors = rt::guard(&raw mut mirrors);
        let mut accumulator = PropertyAccumulator::new(&raw mut mirrors);
        if !ValueMirror::getProperties(
            context,
            object,
            ownProperties,
            accessorPropertiesOnly,
            nonIndexedPropertiesOnly,
            &raw mut accumulator as *mut ValueMirror_PropertyAccumulator,
        ) {
            if Isolate::IsExecutionTerminating(isolate) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"Execution was terminated".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_1.live());
                }
                return;
            }
            Self::createExceptionDetails(ret, this, tryCatch, groupName, exceptionDetails);
            return;
        }
        for mirror in rt::each(
            vector_PropertyMirror::begin(&raw mut mirrors).__i_,
            vector_PropertyMirror::end(&raw mut mirrors).__i_,
        ) {
            let mut descriptor = PropertyDescriptor_PropertyDescriptorBuilder::<14>::build(
                PropertyDescriptor_PropertyDescriptorBuilder::<14>::setIsOwn(
                    PropertyDescriptor_PropertyDescriptorBuilder::<6>::setEnumerable(
                        PropertyDescriptor_PropertyDescriptorBuilder::<2>::setConfigurable(
                            PropertyDescriptor_PropertyDescriptorBuilder::<0>::setName(
                                &mut rt::scoped(PropertyDescriptor::create()).0,
                                &raw const (*mirror).name,
                            ),
                            (*mirror).configurable,
                        ),
                        (*mirror).enumerable,
                    ),
                    (*mirror).isOwn,
                ),
            );
            let _descriptor = rt::guard(&raw mut descriptor);
            let mut remoteObject = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
            let _remoteObject = rt::guard(&raw mut remoteObject);
            if (*mirror).value.to_bool() {
                rt::local!(response, DispatchResponse);
                Self::wrapObjectMirror(
                    response,
                    this,
                    (*mirror).value.op_deref(),
                    groupName,
                    wrapOptions,
                    MaybeLocal::<Value>::new(),
                    kMaxCustomPreviewDepth,
                    std::ptr::null_mut::<CustomPreviewBudget>(),
                    &raw mut remoteObject,
                );
                let _response = rt::guard(response);
                if !DispatchResponse::IsSuccess(response) {
                    if Isolate::IsExecutionTerminating(isolate) {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                t_2.p(),
                                c"Execution was terminated".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            DispatchResponse::ServerError(ret, t_2.live());
                        }
                        return;
                    }
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                PropertyDescriptor::setValue(
                    descriptor.op_arrow(),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject),
                );
                PropertyDescriptor::setWritable(descriptor.op_arrow(), (*mirror).writable);
            }
            if (*mirror).getter.to_bool() {
                rt::local!(response, DispatchResponse);
                let this_3 = (*mirror).getter.op_arrow() as *const ValueMirror;
                ((**(this_3 as *const *const ValueMirror_vtable)).buildRemoteObject)(
                    response,
                    this_3,
                    rt::same_bytes(context),
                    wrapOptions,
                    &raw mut remoteObject,
                );
                let _response_2 = rt::guard(response);
                if Isolate::IsExecutionTerminating(isolate) {
                    {
                        rt::temp!(t_4, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_4.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_4.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                {
                    rt::temp!(t_5, DispatchResponse);
                    Self::bindRemoteObjectIfNeeded(
                        t_5.p(),
                        sessionId,
                        context,
                        {
                            let this_6 = (*mirror).getter.op_arrow() as *const ValueMirror;
                            ValueMirrorBase::v8Value(this_6 as *const ValueMirrorBase, isolate)
                        },
                        groupName,
                        remoteObject.get(),
                    );
                    DispatchResponse::op_assign(response, t_5.live());
                }
                if Isolate::IsExecutionTerminating(isolate) {
                    {
                        rt::temp!(t_7, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_7.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_7.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                PropertyDescriptor::setGet(
                    descriptor.op_arrow(),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject),
                );
            }
            if (*mirror).setter.to_bool() {
                rt::local!(response, DispatchResponse);
                let this_8 = (*mirror).setter.op_arrow() as *const ValueMirror;
                ((**(this_8 as *const *const ValueMirror_vtable)).buildRemoteObject)(
                    response,
                    this_8,
                    rt::same_bytes(context),
                    wrapOptions,
                    &raw mut remoteObject,
                );
                let _response_3 = rt::guard(response);
                if Isolate::IsExecutionTerminating(isolate) {
                    {
                        rt::temp!(t_9, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_9.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_9.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                {
                    rt::temp!(t_10, DispatchResponse);
                    Self::bindRemoteObjectIfNeeded(
                        t_10.p(),
                        sessionId,
                        context,
                        {
                            let this_11 = (*mirror).setter.op_arrow() as *const ValueMirror;
                            ValueMirrorBase::v8Value(this_11 as *const ValueMirrorBase, isolate)
                        },
                        groupName,
                        remoteObject.get(),
                    );
                    DispatchResponse::op_assign(response, t_10.live());
                }
                if Isolate::IsExecutionTerminating(isolate) {
                    {
                        rt::temp!(t_12, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_12.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_12.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                PropertyDescriptor::setSet(
                    descriptor.op_arrow(),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject),
                );
            }
            if (*mirror).symbol.to_bool() {
                rt::local!(response, DispatchResponse);
                let this_13 = (*mirror).symbol.op_arrow() as *const ValueMirror;
                ((**(this_13 as *const *const ValueMirror_vtable)).buildRemoteObject)(
                    response,
                    this_13,
                    rt::same_bytes(context),
                    wrapOptions,
                    &raw mut remoteObject,
                );
                let _response_4 = rt::guard(response);
                if Isolate::IsExecutionTerminating(isolate) {
                    {
                        rt::temp!(t_14, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_14.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_14.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                {
                    rt::temp!(t_15, DispatchResponse);
                    Self::bindRemoteObjectIfNeeded(
                        t_15.p(),
                        sessionId,
                        context,
                        {
                            let this_16 = (*mirror).symbol.op_arrow() as *const ValueMirror;
                            ValueMirrorBase::v8Value(this_16 as *const ValueMirrorBase, isolate)
                        },
                        groupName,
                        remoteObject.get(),
                    );
                    DispatchResponse::op_assign(response, t_15.live());
                }
                if Isolate::IsExecutionTerminating(isolate) {
                    {
                        rt::temp!(t_17, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_17.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_17.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                PropertyDescriptor::setSymbol(
                    descriptor.op_arrow(),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject),
                );
            }
            if (*mirror).exception.to_bool() {
                rt::local!(response, DispatchResponse);
                let this_18 = (*mirror).exception.op_arrow() as *const ValueMirror;
                ((**(this_18 as *const *const ValueMirror_vtable)).buildRemoteObject)(
                    response,
                    this_18,
                    rt::same_bytes(context),
                    wrapOptions,
                    &raw mut remoteObject,
                );
                let _response_5 = rt::guard(response);
                if Isolate::IsExecutionTerminating(isolate) {
                    {
                        rt::temp!(t_19, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_19.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_19.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                {
                    rt::temp!(t_20, DispatchResponse);
                    Self::bindRemoteObjectIfNeeded(
                        t_20.p(),
                        sessionId,
                        context,
                        {
                            let this_21 = (*mirror).exception.op_arrow() as *const ValueMirror;
                            ValueMirrorBase::v8Value(this_21 as *const ValueMirrorBase, isolate)
                        },
                        groupName,
                        remoteObject.get(),
                    );
                    DispatchResponse::op_assign(response, t_20.live());
                }
                if Isolate::IsExecutionTerminating(isolate) {
                    {
                        rt::temp!(t_22, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_22.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_22.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                PropertyDescriptor::setValue(
                    descriptor.op_arrow(),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject),
                );
                PropertyDescriptor::setWasThrown(descriptor.op_arrow(), true);
            }
            vector_unique_ptr_PropertyDescriptor::__Cr_emplace_back_T_1091_e9251(
                (*properties).op_arrow(),
                &raw mut descriptor,
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn getInternalAndPrivateProperties(
        ret: *mut DispatchResponse,
        this: *mut Self,
        value: Local<Value>,
        groupName: *const String16,
        accessorPropertiesOnly: bool,
        internalProperties: *mut unique_ptr_f3a3,
        privateProperties: *mut __Cr_unique_ptr_51e9_751e9,
    ) {
        unique_ptr_f3a3::op_assign_unique_ptr_f3a3_ref(
            internalProperties,
            &mut rt::scoped(make_unique_T_712::<vector_db6f>(vector_db6f::new())).0,
        );
        __Cr_unique_ptr_51e9_751e9::op_assign_unique_ptr_51e9_ref(
            privateProperties,
            &mut rt::scoped(make_unique_T_712::<vector_0004>(vector_0004::new())).0,
        );
        if !Value::IsObject(Local::<Value>::op_arrow(&raw const value)) {
            DispatchResponse::Success(ret);
            return;
        }
        let value_obj = value.v8_As_const_432_fa655::<Object>();
        let context = InspectedContext::context((*this).m_context);
        let sessionId = (*this).m_sessionId;
        if !accessorPropertiesOnly {
            if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"Execution was terminated".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_1.live());
                }
                return;
            }
            let mut internalPropertiesWrappers = vector_InternalPropertyMirror::new();
            let _internalPropertiesWrappers = rt::guard(&raw mut internalPropertiesWrappers);
            ValueMirror::getInternalProperties(
                InspectedContext::context((*this).m_context),
                value_obj,
                &raw mut internalPropertiesWrappers,
            );
            if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_2.p(),
                        c"Execution was terminated".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_2.live());
                }
                return;
            }
            for internalProperty in rt::each(
                vector_InternalPropertyMirror::begin(&raw mut internalPropertiesWrappers).__i_,
                vector_InternalPropertyMirror::end(&raw mut internalPropertiesWrappers).__i_,
            ) {
                let mut remoteObject = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
                let _remoteObject = rt::guard(&raw mut remoteObject);
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t_5, WrapOptions);
                    rt::temp!(t_4, WrapOptions);
                    let this_3 = (*internalProperty).value.op_arrow() as *const ValueMirror;
                    ((**(this_3 as *const *const ValueMirror_vtable)).buildRemoteObject)(
                        response,
                        this_3,
                        rt::same_bytes(InspectedContext::context((*this).m_context)),
                        {
                            WrapOptions::ctor(t_4.p(), {
                                *t_5.p() = WrapOptions {
                                    mode: wrap_mode::kIdOnly,
                                    serializationOptions: WrapSerializationOptions {
                                        maxDepth: kMaxInt,
                                        additionalParameters: Global::<Object>::new(),
                                    },
                                };
                                t_5.live()
                            });
                            t_4.live()
                        },
                        &raw mut remoteObject,
                    );
                }
                let _response = rt::guard(response);
                if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t_6, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_6.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_6.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                {
                    rt::temp!(t_7, DispatchResponse);
                    Self::bindRemoteObjectIfNeeded(
                        t_7.p(),
                        sessionId,
                        context,
                        {
                            let this_8 = (*internalProperty).value.op_arrow() as *const ValueMirror;
                            ValueMirrorBase::v8Value(this_8 as *const ValueMirrorBase, Isolate::GetCurrent())
                        },
                        groupName,
                        remoteObject.get(),
                    );
                    DispatchResponse::op_assign(response, t_7.live());
                }
                if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t_9, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_9.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_9.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                vector_db6f::__Cr_emplace_back_T_1091_e9251(
                    (*internalProperties).op_arrow(),
                    &mut rt::scoped(InternalPropertyDescriptor_InternalPropertyDescriptorBuilder::<2>::build(
                        InternalPropertyDescriptor_InternalPropertyDescriptorBuilder::<2>::setValue(
                            InternalPropertyDescriptor_InternalPropertyDescriptorBuilder::<0>::setName(
                                &mut rt::scoped(InternalPropertyDescriptor::create()).0,
                                &raw const (*internalProperty).name,
                            ),
                            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject),
                        ),
                    ))
                    .0,
                );
            }
        }
        if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
            {
                rt::temp!(t_10, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_10.p(), c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_10.live());
            }
            return;
        }
        rt::local!(privatePropertyWrappers, vector_PrivatePropertyMirror);
        ValueMirror::getPrivateProperties(privatePropertyWrappers, context, value_obj, accessorPropertiesOnly);
        let _privatePropertyWrappers = rt::guard(privatePropertyWrappers);
        if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
            {
                rt::temp!(t_11, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_11.p(), c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_11.live());
            }
            return;
        }
        for privateProperty in rt::each(
            vector_PrivatePropertyMirror::begin(privatePropertyWrappers).__i_,
            vector_PrivatePropertyMirror::end(privatePropertyWrappers).__i_,
        ) {
            let mut descriptor = PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder::<2>::build(
                PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder::<0>::setName(
                    &mut rt::scoped(PrivatePropertyDescriptor::create()).0,
                    &raw const (*privateProperty).name,
                ),
            );
            let _descriptor = rt::guard(&raw mut descriptor);
            let mut remoteObject = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
            let _remoteObject_2 = rt::guard(&raw mut remoteObject);
            if (*privateProperty).value.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t_14, WrapOptions);
                    rt::temp!(t_13, WrapOptions);
                    let this_12 = (*privateProperty).value.op_arrow() as *const ValueMirror;
                    ((**(this_12 as *const *const ValueMirror_vtable)).buildRemoteObject)(
                        response,
                        this_12,
                        rt::same_bytes(context),
                        {
                            WrapOptions::ctor(t_13.p(), {
                                *t_14.p() = WrapOptions {
                                    mode: wrap_mode::kIdOnly,
                                    serializationOptions: WrapSerializationOptions {
                                        maxDepth: kMaxInt,
                                        additionalParameters: Global::<Object>::new(),
                                    },
                                };
                                t_14.live()
                            });
                            t_13.live()
                        },
                        &raw mut remoteObject,
                    );
                }
                let _response_2 = rt::guard(response);
                if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t_15, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_15.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_15.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                {
                    rt::temp!(t_16, DispatchResponse);
                    Self::bindRemoteObjectIfNeeded(
                        t_16.p(),
                        sessionId,
                        context,
                        {
                            let this_17 = (*privateProperty).value.op_arrow() as *const ValueMirror;
                            ValueMirrorBase::v8Value(this_17 as *const ValueMirrorBase, Isolate::GetCurrent())
                        },
                        groupName,
                        remoteObject.get(),
                    );
                    DispatchResponse::op_assign(response, t_16.live());
                }
                if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t_18, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_18.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_18.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                PrivatePropertyDescriptor::setValue(
                    descriptor.op_arrow(),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject),
                );
            }
            if (*privateProperty).getter.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t_21, WrapOptions);
                    rt::temp!(t_20, WrapOptions);
                    let this_19 = (*privateProperty).getter.op_arrow() as *const ValueMirror;
                    ((**(this_19 as *const *const ValueMirror_vtable)).buildRemoteObject)(
                        response,
                        this_19,
                        rt::same_bytes(context),
                        {
                            WrapOptions::ctor(t_20.p(), {
                                *t_21.p() = WrapOptions {
                                    mode: wrap_mode::kIdOnly,
                                    serializationOptions: WrapSerializationOptions {
                                        maxDepth: kMaxInt,
                                        additionalParameters: Global::<Object>::new(),
                                    },
                                };
                                t_21.live()
                            });
                            t_20.live()
                        },
                        &raw mut remoteObject,
                    );
                }
                let _response_3 = rt::guard(response);
                if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t_22, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_22.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_22.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                {
                    rt::temp!(t_23, DispatchResponse);
                    Self::bindRemoteObjectIfNeeded(
                        t_23.p(),
                        sessionId,
                        context,
                        {
                            let this_24 = (*privateProperty).getter.op_arrow() as *const ValueMirror;
                            ValueMirrorBase::v8Value(this_24 as *const ValueMirrorBase, Isolate::GetCurrent())
                        },
                        groupName,
                        remoteObject.get(),
                    );
                    DispatchResponse::op_assign(response, t_23.live());
                }
                if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t_25, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_25.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_25.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                PrivatePropertyDescriptor::setGet(
                    descriptor.op_arrow(),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject),
                );
            }
            if (*privateProperty).setter.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t_28, WrapOptions);
                    rt::temp!(t_27, WrapOptions);
                    let this_26 = (*privateProperty).setter.op_arrow() as *const ValueMirror;
                    ((**(this_26 as *const *const ValueMirror_vtable)).buildRemoteObject)(
                        response,
                        this_26,
                        rt::same_bytes(context),
                        {
                            WrapOptions::ctor(t_27.p(), {
                                *t_28.p() = WrapOptions {
                                    mode: wrap_mode::kIdOnly,
                                    serializationOptions: WrapSerializationOptions {
                                        maxDepth: kMaxInt,
                                        additionalParameters: Global::<Object>::new(),
                                    },
                                };
                                t_28.live()
                            });
                            t_27.live()
                        },
                        &raw mut remoteObject,
                    );
                }
                let _response_4 = rt::guard(response);
                if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t_29, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_29.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_29.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                {
                    rt::temp!(t_30, DispatchResponse);
                    Self::bindRemoteObjectIfNeeded(
                        t_30.p(),
                        sessionId,
                        context,
                        {
                            let this_31 = (*privateProperty).setter.op_arrow() as *const ValueMirror;
                            ValueMirrorBase::v8Value(this_31 as *const ValueMirrorBase, Isolate::GetCurrent())
                        },
                        groupName,
                        remoteObject.get(),
                    );
                    DispatchResponse::op_assign(response, t_30.live());
                }
                if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t_32, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_32.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_32.live());
                    }
                    return;
                }
                if !DispatchResponse::IsSuccess(response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                    return;
                }
                PrivatePropertyDescriptor::setSet(
                    descriptor.op_arrow(),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject),
                );
            }
            vector_0004::__Cr_emplace_back_T_1091_e9251((*privateProperties).op_arrow(), &raw mut descriptor);
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn releaseObject(this: *mut Self, objectId: *const String16) {
        let mut remoteId = unique_ptr_RemoteObjectId::new_157();
        let _remoteId = rt::guard(&raw mut remoteId);
        rt::local!(response, DispatchResponse);
        RemoteObjectId::parse(response, objectId, &raw mut remoteId);
        let _response = rt::guard(response);
        if DispatchResponse::IsSuccess(response) {
            Self::unbindObject(this, (*remoteId.op_arrow()).id());
        }
    }

    pub unsafe fn wrapObject(
        ret: *mut DispatchResponse,
        this: *mut Self,
        value: Local<Value>,
        groupName: *const String16,
        wrapOptions: *const WrapOptions,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        Self::wrapObject_MaybeLocal_Value(
            ret,
            this,
            value,
            groupName,
            wrapOptions,
            MaybeLocal::<Value>::new(),
            kMaxCustomPreviewDepth,
            std::ptr::null_mut::<CustomPreviewBudget>(),
            result,
        );
    }

    pub unsafe fn wrapObject_MaybeLocal_Value(
        ret: *mut DispatchResponse,
        this: *mut Self,
        value: Local<Value>,
        groupName: *const String16,
        wrapOptions: *const WrapOptions,
        customPreviewConfig: MaybeLocal<Value>,
        maxCustomPreviewDepth: i32,
        budget: *mut CustomPreviewBudget,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let context = InspectedContext::context((*this).m_context);
        rt::local!(contextScope, Context_Scope);
        Context_Scope::ctor(contextScope, context);
        let _contextScope = rt::guard(contextScope);
        let isolate = InspectedContext::isolate((*this).m_context);
        DispatchResponse::InternalError(ret);
        let _response = rt::guard(ret);
        let terminated: bool = {
            rt::local!(tryCatch, TryCatch);
            TryCatch::ctor(tryCatch, isolate);
            let _tryCatch = rt::guard(tryCatch);
            let mut mirror = ValueMirror::create(context, value);
            let _mirror = rt::guard(&raw mut mirror);
            if mirror.to_bool() {
                {
                    rt::temp!(t_1, DispatchResponse);
                    Self::wrapObjectMirror(
                        t_1.p(),
                        this,
                        mirror.op_deref(),
                        groupName,
                        wrapOptions,
                        customPreviewConfig,
                        maxCustomPreviewDepth,
                        budget,
                        result,
                    );
                    DispatchResponse::op_assign(ret, t_1.live());
                }
            }
            TryCatch::HasTerminated(tryCatch)
        };
        if terminated && !Isolate::IsExecutionTerminating(isolate) {
            V8Debugger::reportTermination(V8InspectorImpl::debugger(InspectedContext::inspector((*this).m_context)));
        }
        core::mem::forget(_response);
    }

    pub unsafe fn wrapObjectMirror(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mirror: *const ValueMirror,
        groupName: *const String16,
        wrapOptions: *const WrapOptions,
        customPreviewConfig: MaybeLocal<Value>,
        maxCustomPreviewDepth: i32,
        budget: *mut CustomPreviewBudget,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let customPreviewEnabled = (*this).m_customPreviewEnabled as i32;
        let sessionId = (*this).m_sessionId;
        let context = InspectedContext::context((*this).m_context);
        rt::local!(contextScope, Context_Scope);
        Context_Scope::ctor(contextScope, context);
        let _contextScope = rt::guard(contextScope);
        rt::local!(response, DispatchResponse);
        ((**(mirror as *const *const ValueMirror_vtable)).buildRemoteObject)(
            response,
            mirror,
            rt::same_bytes(context),
            wrapOptions,
            result,
        );
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        // Building the remote object (i.e. the preview) can run JavaScript, which
        // might terminate execution. Don't call into V8 anymore in that case, since
        // the next V8 API call would clear the pending termination exception.
        if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context)) {
            DispatchResponse::InternalError(ret);
            return;
        }
        let value: Local<Value> = ValueMirrorBase::v8Value(mirror as *const ValueMirrorBase, Isolate::GetCurrent());
        {
            rt::temp!(t_1, DispatchResponse);
            Self::bindRemoteObjectIfNeeded(t_1.p(), sessionId, context, value, groupName, (*result).get());
            DispatchResponse::op_assign(response, t_1.live());
        }
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        if !budget.is_null() {
            let wrapperChars: usize = {
                rt::temp!(t_3, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_5, String16);
                rt::temp!(t_4, String16);
                rt::temp!(t_7, String16);
                rt::temp!(t_6, String16);
                RemoteObject::getClassName(t_2.p(), (*result).op_arrow(), {
                    String16::ctor(t_3.p());
                    t_3.live()
                });
                String16::length(t_2.live())
                    .wrapping_add(String16::length({
                        RemoteObject::getDescription(t_4.p(), (*result).op_arrow(), {
                            String16::ctor(t_5.p());
                            t_5.live()
                        });
                        t_4.live()
                    }))
                    .wrapping_add(String16::length({
                        RemoteObject::getUnserializableValue(t_6.p(), (*result).op_arrow(), {
                            String16::ctor(t_7.p());
                            t_7.live()
                        });
                        t_6.live()
                    }))
            };
            if !CustomPreviewBudget::takeCharacters(budget, wrapperChars) {
                DispatchResponse::InternalError(ret);
                return;
            }
        }
        // Only perform custom previews if either preview is requested or we're
        // already being recursively called from generateCustomPreview() (via
        // substituteObjectTags()).
        if customPreviewEnabled != 0
            && Value::IsObject(Local::<Value>::op_arrow(&raw const value))
            && ((*wrapOptions).mode == wrap_mode::kPreview || !customPreviewConfig.IsEmpty())
        {
            let mut customPreview = unique_ptr_CustomPreview::new_157();
            let _customPreview = rt::guard(&raw mut customPreview);
            generateCustomPreview(
                this,
                groupName,
                value.v8_As_const_432_fa655::<Object>(),
                customPreviewConfig,
                maxCustomPreviewDepth,
                budget,
                &raw mut customPreview,
            );
            // Custom formatters might terminate execution. Don't call into V8 anymore
            // in that case, since the next V8 API call would clear the pending
            // termination exception.
            if Isolate::IsExecutionTerminating(InspectedContext::isolate((*this).m_context))
                || (!budget.is_null() && (*budget).exhausted)
            {
                DispatchResponse::InternalError(ret);
                return;
            }
            if customPreview.to_bool() {
                RemoteObject::setCustomPreview(
                    (*result).op_arrow(),
                    unique_ptr_CustomPreview::new(&raw mut customPreview),
                );
            }
        }
        if (*wrapOptions).mode == wrap_mode::kDeep {
            rt::local!(duplicateTracker, V8SerializationDuplicateTracker);
            V8SerializationDuplicateTracker::ctor(duplicateTracker, context);
            let _duplicateTracker = rt::guard(duplicateTracker);
            let mut deepSerializedValueDict = unique_ptr_DictionaryValue::new_157();
            let _deepSerializedValueDict = rt::guard(&raw mut deepSerializedValueDict);
            {
                rt::temp!(t_8, DispatchResponse);
                ((**(mirror as *const *const ValueMirror_vtable)).buildDeepSerializedValue)(
                    t_8.p(),
                    mirror,
                    rt::same_bytes(context),
                    (*wrapOptions).serializationOptions.maxDepth,
                    rt::same_bytes(PersistentBase::<Object>::Get(
                        &raw const (*wrapOptions).serializationOptions.additionalParameters.base,
                        InspectedContext::isolate((*this).m_context),
                    )),
                    duplicateTracker,
                    &raw mut deepSerializedValueDict,
                );
                DispatchResponse::op_assign(response, t_8.live());
            }
            if !DispatchResponse::IsSuccess(response) {
                DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                return;
            }
            rt::local!(type_, String16);
            String16::ctor(type_);
            let _type = rt::guard(type_);
            {
                rt::temp!(t_9, String16);
                DictionaryValue::getString(
                    deepSerializedValueDict.op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_9.p(), c"type".as_ptr());
                        t_9.live()
                    },
                    type_,
                );
            }
            let mut deepSerializedValue = DeepSerializedValue_DeepSerializedValueBuilder::<2>::build(
                DeepSerializedValue_DeepSerializedValueBuilder::<0>::setType(
                    &mut rt::scoped(DeepSerializedValue::create()).0,
                    type_,
                ),
            );
            let _deepSerializedValue = rt::guard(&raw mut deepSerializedValue);
            let maybeValue: *mut crate::gen_::src::inspector::protocol::Protocol::Value = {
                rt::temp!(t_10, String16);
                DictionaryValue::get(deepSerializedValueDict.op_arrow(), {
                    String16::ctor_i8_ptr(t_10.p(), c"value".as_ptr());
                    t_10.live()
                })
            };
            if !maybeValue.is_null() {
                DeepSerializedValue::setValue(
                    deepSerializedValue.op_arrow(),
                    ((**(maybeValue as *const *const Value_vtable)).clone)(maybeValue),
                );
            }
            let mut weakLocalObjectReference: i32 = 0;
            if {
                rt::temp!(t_11, String16);
                DictionaryValue::getInteger(
                    deepSerializedValueDict.op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_11.p(), c"weakLocalObjectReference".as_ptr());
                        t_11.live()
                    },
                    &raw mut weakLocalObjectReference,
                )
            } {
                DeepSerializedValue::setWeakLocalObjectReference(
                    deepSerializedValue.op_arrow(),
                    weakLocalObjectReference,
                );
            }
            if !DispatchResponse::IsSuccess(response) {
                DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                return;
            }
            RemoteObject::setDeepSerializedValue(
                (*result).op_arrow(),
                __Cr_unique_ptr_DeepSerializedValue_2f7ec::new(&raw mut deepSerializedValue),
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn wrapTable(
        this: *mut Self,
        table: Local<Object>,
        maybeColumns: MaybeLocal<Array>,
    ) -> __Cr_unique_ptr_RemoteObject_46b3c {
        let isolate = InspectedContext::isolate((*this).m_context);
        let _handles = rt::scoped(HandleScope::new(isolate));
        let context = InspectedContext::context((*this).m_context);
        let mut remoteObject = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        let _remoteObject = rt::guard(&raw mut remoteObject);
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t_1, String16);
            rt::temp!(t_3, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            Self::wrapObject(
                response,
                this,
                Local::<Value>::new_T_373::<Object>(table),
                {
                    String16::ctor_i8_ptr(t_1.p(), c"console".as_ptr());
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
                &raw mut remoteObject,
            );
        }
        let _response = rt::guard(response);
        if !remoteObject.to_bool() || !DispatchResponse::IsSuccess(response) {
            return __Cr_unique_ptr_RemoteObject_46b3c::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut mirror = ValueMirror::create(context, Local::<Value>::new_T_373::<Object>(table));
        let _mirror = rt::guard(&raw mut mirror);
        if !mirror.to_bool() {
            return __Cr_unique_ptr_RemoteObject_46b3c::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut preview = unique_ptr_ObjectPreview::new_157();
        let _preview = rt::guard(&raw mut preview);
        let mut limit: i32 = 1000;
        // generatePreviewForTable
        let this_4 = mirror.op_arrow() as *const ValueMirror;
        ((**(this_4 as *const *const ValueMirror_vtable)).buildObjectPreview)(
            this_4,
            rt::same_bytes(context),
            true,
            &raw mut limit,
            &raw mut limit,
            &raw mut preview,
        );
        if !preview.to_bool() || Isolate::IsExecutionTerminating(isolate) {
            return __Cr_unique_ptr_RemoteObject_46b3c::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut selectedColumns = vector_String16::new();
        let _selectedColumns = rt::guard(&raw mut selectedColumns);
        let mut columnSet = unordered_set_String16::new();
        let _columnSet = rt::guard(&raw mut columnSet);
        let mut v8Columns = Local::<Array>::new();
        if MaybeLocal::<Array>::v8_ToLocal_T_const_756_2b9e9(&raw const maybeColumns, &raw mut v8Columns) {
            rt::local!(tryCatch, TryCatch);
            TryCatch::ctor(tryCatch, isolate);
            let _tryCatch = rt::guard(tryCatch);
            let mut i: u32 = 0;
            while i < Array::Length(Local::<Array>::op_arrow(&raw const v8Columns)) {
                let mut column = Local::<Value>::new();
                if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    &Object::Get(Local::<Array>::op_arrow(&raw const v8Columns) as *mut Object, context, i),
                    &raw mut column,
                ) && Value::IsString(Local::<Value>::op_arrow(&raw const column))
                {
                    rt::local!(name, String16);
                    toProtocolString(name, isolate, column.v8_As_const_432_fa655::<String_>());
                    let _name = rt::guard(name);
                    if __Cr_op_eq_T_T_6fbb5::<String16, String16>(
                        unordered_set_String16::find_String16_ref(&raw mut columnSet, name),
                        unordered_set_String16::__Cr_end_58833(&raw mut columnSet),
                    ) {
                        unordered_set_String16::insert_String16_ref(&raw mut columnSet, name);
                        vector_String16::__Cr_push_back_String16_ref_5dfd9(&raw mut selectedColumns, name);
                    }
                }
                if Isolate::IsExecutionTerminating(isolate) {
                    return __Cr_unique_ptr_RemoteObject_46b3c::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
                }
                i = i.wrapping_add(1);
            }
        }
        if !vector_String16::empty(&raw const selectedColumns) {
            let range_1 = ObjectPreview::getProperties(preview.op_arrow());
            for prop in rt::each(
                vector_unique_ptr_PropertyPreview::begin(range_1).__i_,
                vector_unique_ptr_PropertyPreview::end(range_1).__i_,
            ) {
                let columnPreview =
                    PropertyPreview::getValuePreview((*prop).op_arrow(), std::ptr::null_mut::<ObjectPreview>());
                if columnPreview.is_null() {
                    continue;
                }
                // Use raw pointer here since the lifetime of each PropertyPreview is
                // ensured by columnPreview. This saves an additional clone.
                let mut columnMap = unordered_map_String16_PropertyPreview_ptr::new();
                let _columnMap = rt::guard(&raw mut columnMap);
                let range_2 = ObjectPreview::getProperties(columnPreview);
                for property in rt::each(
                    vector_unique_ptr_PropertyPreview::begin(range_2).__i_,
                    vector_unique_ptr_PropertyPreview::end(range_2).__i_,
                ) {
                    if {
                        rt::temp!(t_5, String16);
                        PropertyPreview::getName(t_5.p(), (*property).op_arrow());
                        __Cr_op_eq_T_T_6fbb5::<String16, String16>(
                            unordered_set_String16::find_String16_ref(&raw mut columnSet, t_5.live()),
                            unordered_set_String16::__Cr_end_58833(&raw mut columnSet),
                        )
                    } {
                        continue;
                    }
                    {
                        rt::temp!(t_6, String16);
                        *unordered_map_String16_PropertyPreview_ptr::__Cr_op_index_String16_ref_2329e(
                            &raw mut columnMap,
                            {
                                PropertyPreview::getName(t_6.p(), (*property).op_arrow());
                                t_6.live()
                            },
                        ) = (*property).get();
                    }
                }
                let mut filtered =
                    make_unique_T_712::<vector_unique_ptr_PropertyPreview>(vector_unique_ptr_PropertyPreview::new());
                let _filtered = rt::guard(&raw mut filtered);
                for column in rt::each(
                    vector_String16::begin(&raw mut selectedColumns).__i_,
                    vector_String16::end(&raw mut selectedColumns).__i_,
                ) {
                    if __Cr_op_eq_T_T_95895::<String16, *mut PropertyPreview>(
                        unordered_map_String16_PropertyPreview_ptr::find_String16_ref(&raw mut columnMap, column),
                        unordered_map_String16_PropertyPreview_ptr::end(&raw mut columnMap),
                    ) {
                        continue;
                    }
                    vector_unique_ptr_PropertyPreview::__Cr_push_back_T_73067(
                        filtered.op_arrow(),
                        &mut rt::scoped(ProtocolObject::<PropertyPreview>::v8_crdtp_Clone__const_99fe9(
                            *unordered_map_String16_PropertyPreview_ptr::__Cr_op_index_String16_ref_567cd(
                                &raw mut columnMap,
                                column,
                            ) as *const ProtocolObject<PropertyPreview>,
                        ))
                        .0,
                    );
                }
                ObjectPreview::setProperties(columnPreview, unique_ptr_1129::new(&raw mut filtered));
            }
        }
        RemoteObject::setPreview(remoteObject.op_arrow(), unique_ptr_ObjectPreview::new(&raw mut preview));
        __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut remoteObject)
    }

    pub unsafe fn addPromiseCallback(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        mut value: MaybeLocal<Value>,
        objectGroup: *const String16,
        mut wrapOptions: unique_ptr_WrapOptions,
        replMode: bool,
        mut callback: shared_ptr<EvaluateCallback>,
    ) {
        let _wrapOptions = rt::guard(&raw mut wrapOptions);
        let _callback = rt::guard(&raw mut callback);
        unordered_set_shared_ptr_EvaluateCallback::__Cr_insert_T_e7eb7(
            &raw mut (*this).m_evaluateCallbacks,
            &raw const callback,
        );
        // After stashing the shared_ptr in `m_evaluateCallback`, we reset `callback`.
        // `ProtocolPromiseHandler:add` can take longer than the life time of this
        // `InjectedScript` and we don't want `callback` to survive that.
        let mut weak_callback = weak_ptr::<EvaluateCallback>::new_T_1172(callback);
        let _weak_callback = rt::guard(&raw mut weak_callback);
        <shared_ptr<EvaluateCallback>>::reset(&raw mut callback);
        let _cmp = CmpEQImpl_isize_i32(weak_callback.use_count(), 1);
        rt::check!(_cmp, V8_Fatal, c"weak_callback.use_count() == 1");
        if value.IsEmpty() {
            {
                rt::temp!(t_1, DispatchResponse);
                EvaluateCallback::sendFailure(weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d(weak_callback), this, {
                    DispatchResponse::InternalError(t_1.p());
                    t_1.live()
                });
            }
            return;
        }
        rt::local!(microtasksScope, MicrotasksScope);
        MicrotasksScope::ctor(
            microtasksScope,
            InspectedContext::context((*this).m_context),
            MicrotasksScope::kRunMicrotasks,
        );
        let _microtasksScope = rt::guard(microtasksScope);
        InjectedScript_ProtocolPromiseHandler::add(
            session,
            InspectedContext::context((*this).m_context),
            MaybeLocal::<Value>::ToLocalChecked(&raw mut value),
            InspectedContext::contextId((*this).m_context),
            objectGroup,
            unique_ptr_WrapOptions::new(&raw mut wrapOptions),
            replMode,
            weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d(weak_callback),
        );
        // Do not add any code here! `this` might be invalid.
        // `ProtocolPromiseHandler::add` calls into JS which could kill this
        // `InjectedScript`.
    }

    pub unsafe fn discardEvaluateCallbacks(this: *mut Self) {
        while !unordered_set_shared_ptr_EvaluateCallback::empty(&raw const (*this).m_evaluateCallbacks) {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, DispatchResponse);
                EvaluateCallback::sendFailure(
                    weak_ptr::<EvaluateCallback>::new_T_1172(
                        *unordered_set_shared_ptr_EvaluateCallback::__Cr_begin_aca29(
                            &raw mut (*this).m_evaluateCallbacks,
                        )
                        .op_deref(),
                    ),
                    this,
                    {
                        DispatchResponse::ServerError(t_1.p(), {
                            <basic_string<i8>>::ctor_0(
                                t_2.p(),
                                c"Execution context was destroyed.".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        });
                        t_1.live()
                    },
                );
            }
        }
        rt::check!(
            unordered_set_shared_ptr_EvaluateCallback::empty(&raw const (*this).m_evaluateCallbacks),
            V8_Fatal,
            c"m_evaluateCallbacks.empty()"
        );
    }

    pub unsafe fn deleteEvaluateCallback(this: *mut Self, mut callback: shared_ptr<EvaluateCallback>) {
        let _callback = rt::guard(&raw mut callback);
        let it = unordered_set_shared_ptr_EvaluateCallback::find_shared_ptr_EvaluateCallback_ref(
            &raw mut (*this).m_evaluateCallbacks,
            &raw const callback,
        );
        let _cmp = CmpNEImpl_dd16(
            it,
            unordered_set_shared_ptr_EvaluateCallback::__Cr_end_58833(&raw mut (*this).m_evaluateCallbacks),
        );
        rt::check!(_cmp, V8_Fatal, c"it != m_evaluateCallbacks.end()");
        unordered_set_shared_ptr_EvaluateCallback::__Cr_erase_T_f9d75(&raw mut (*this).m_evaluateCallbacks, it);
    }

    pub unsafe fn findObject(
        ret: *mut DispatchResponse,
        this: *const Self,
        objectId: *const RemoteObjectId,
        outObject: *mut Local<Value>,
    ) {
        let it = unordered_map_i32_Global_Value::__Cr_find_i32_ref_const_38bc7(
            &raw const (*this).m_idToWrappedObject,
            &(*objectId).id(),
        );
        if __Cr_op_eq_T_T_7a4cb::<i32, Global<Value>>(
            it,
            unordered_map_i32_Global_Value::end_const(&raw const (*this).m_idToWrappedObject),
        ) {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Could not find object with given id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        *outObject = PersistentBase::<Value>::Get(
            &raw const (*it.op_arrow()).second as *const PersistentBase<Value>,
            InspectedContext::isolate((*this).m_context),
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn objectGroupName(ret: *mut String16, this: *const Self, objectId: *const RemoteObjectId) {
        if (*objectId).id() <= 0 {
            String16::ctor(ret);
            return;
        }
        let it = unordered_map_i32_String16::__Cr_find_i32_ref_const_38bc7(
            &raw const (*this).m_idToObjectGroupName,
            &(*objectId).id(),
        );
        if !__Cr_op_eq_T_T_7a4cb::<i32, String16>(
            it,
            unordered_map_i32_String16::end_const(&raw const (*this).m_idToObjectGroupName),
        ) {
            String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*it.op_arrow()).second);
        } else {
            String16::ctor(ret);
        }
    }

    pub unsafe fn releaseObjectGroup(this: *mut Self, objectGroup: *const String16) {
        if {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"console".as_ptr());
            String16::op_eq(objectGroup, t_1.live())
        } {
            PersistentBase::<Value>::Reset(&raw mut (*this).m_lastEvaluationResult.base);
        }
        if String16::isEmpty(objectGroup) {
            return;
        }
        let it =
            unordered_map_String16_vector_i32::find_String16_ref(&raw mut (*this).m_nameToObjectGroup, objectGroup);
        if __Cr_op_eq_T_T_95895::<String16, vector_i32>(
            it,
            unordered_map_String16_vector_i32::end(&raw mut (*this).m_nameToObjectGroup),
        ) {
            return;
        }
        let range_1 = &raw mut (*it.op_arrow()).second;
        for id in rt::values(vector_i32::begin(range_1).__i_, vector_i32::end(range_1).__i_) {
            Self::unbindObject(this, id);
        }
        unordered_map_String16_vector_i32::__Cr_erase_T_d10a5(&raw mut (*this).m_nameToObjectGroup, it);
    }

    pub unsafe fn setCustomObjectFormatterEnabled(this: *mut Self, enabled: bool) {
        (*this).m_customPreviewEnabled = enabled;
    }

    pub unsafe fn lastEvaluationResult(this: *const Self) -> Local<Value> {
        if (*this).m_lastEvaluationResult.base.base.IsEmpty() {
            return Local::<Value>::new_T_373::<Primitive>(Undefined(InspectedContext::isolate((*this).m_context)));
        }
        PersistentBase::<Value>::Get(
            &raw const (*this).m_lastEvaluationResult.base,
            InspectedContext::isolate((*this).m_context),
        )
    }

    pub unsafe fn resolveCallArgument(
        ret: *mut DispatchResponse,
        this: *mut Self,
        callArgument: *mut CallArgument,
        result: *mut Local<Value>,
    ) {
        if CallArgument::hasObjectId(callArgument) {
            let mut remoteObjectId = unique_ptr_RemoteObjectId::new_157();
            let _remoteObjectId = rt::guard(&raw mut remoteObjectId);
            rt::local!(response, DispatchResponse);
            {
                rt::temp!(t_2, String16);
                rt::temp!(t_1, String16);
                CallArgument::getObjectId(t_1.p(), callArgument, {
                    String16::ctor_i8_ptr(t_2.p(), rt::EMPTY.as_ptr());
                    t_2.live()
                });
                RemoteObjectId::parse(response, t_1.live(), &raw mut remoteObjectId);
            }
            let _response = rt::guard(response);
            if !DispatchResponse::IsSuccess(response) {
                DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                return;
            }
            if (*remoteObjectId.op_arrow()).base.contextId() != InspectedContext::contextId((*this).m_context)
                || (*remoteObjectId.op_arrow()).base.isolateId() != Self::isolateId(this)
            {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_3.p(),
                        c"Argument should belong to the same JavaScript world as target object".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_3.live());
                }
                return;
            }
            Self::findObject(ret, this, remoteObjectId.op_deref(), result);
            return;
        }
        if CallArgument::hasValue(callArgument) || CallArgument::hasUnserializableValue(callArgument) {
            rt::local!(value, String16);
            String16::ctor(value);
            let _value = rt::guard(value);
            if CallArgument::hasValue(callArgument) {
                let mut json = vector_JsType::new();
                let _json = rt::guard(&raw mut json);
                {
                    rt::temp!(t_4, vector_JsType);
                    Serializable::Serialize(
                        t_4.p(),
                        CallArgument::getValue(
                            callArgument,
                            std::ptr::null_mut::<crate::gen_::src::inspector::protocol::Protocol::Value>(),
                        ) as *const Serializable,
                    );
                    ConvertCBORToJSON_vector_u8_ptr(SpanFrom_T::<u8>(t_4.live()), &raw mut json);
                }
                {
                    rt::temp!(t_7, String16);
                    rt::temp!(t_6, String16);
                    rt::temp!(t_8, String16);
                    rt::temp!(t_5, String16);
                    String16::op_add(
                        t_5.p(),
                        {
                            op_add(t_6.p(), c"(".as_ptr(), {
                                String16::ctor_i8_ptr_usize(
                                    t_7.p(),
                                    vector_JsType::data(&raw mut json) as *const i8,
                                    vector_JsType::size(&raw const json),
                                );
                                t_7.live()
                            });
                            t_6.live()
                        },
                        {
                            String16::ctor_i8_ptr(t_8.p(), c")".as_ptr());
                            t_8.live()
                        },
                    );
                    String16::v8_inspector_op_assign_String16_ref_3cee2(value, t_5.live());
                }
            } else {
                let mut unserializableValue = rt::room!(String16);
                {
                    rt::temp!(t_9, String16);
                    String16::ctor_i8_ptr(t_9.p(), rt::EMPTY.as_ptr());
                    CallArgument::getUnserializableValue(&raw mut unserializableValue, callArgument, t_9.live());
                }
                let _unserializableValue = rt::guard(&raw mut unserializableValue);
                // Protect against potential identifier resolution for NaN and Infinity.
                if {
                    rt::temp!(t_10, String16);
                    String16::v8_inspector_ctor_String16_ref_58ce5(t_10.p(), &raw const unserializableValue);
                    isResolvableNumberLike(t_10.live())
                } {
                    {
                        rt::temp!(t_12, String16);
                        rt::temp!(t_13, String16);
                        rt::temp!(t_11, String16);
                        String16::op_add(
                            t_11.p(),
                            {
                                op_add(t_12.p(), c"Number(\"".as_ptr(), &raw const unserializableValue);
                                t_12.live()
                            },
                            {
                                String16::ctor_i8_ptr(t_13.p(), c"\")".as_ptr());
                                t_13.live()
                            },
                        );
                        String16::v8_inspector_op_assign_String16_ref_3cee2(value, t_11.live());
                    }
                } else {
                    String16::v8_inspector_op_assign_String16_ref_1bcf5(value, &raw const unserializableValue);
                }
            }
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &V8InspectorImpl::compileAndRunInternalScript(
                    InspectedContext::inspector((*this).m_context),
                    InspectedContext::context((*this).m_context),
                    toV8String(InspectedContext::isolate((*this).m_context), value),
                ),
                result,
            ) {
                {
                    rt::temp!(t_14, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_14.p(),
                        c"Couldn't parse value object in call argument".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_14.live());
                }
                return;
            }
            DispatchResponse::Success(ret);
            return;
        }
        *result = Local::<Value>::new_T_373::<Primitive>(Undefined(InspectedContext::isolate((*this).m_context)));
        DispatchResponse::Success(ret);
    }

    pub unsafe fn addExceptionToDetails(
        ret: *mut DispatchResponse,
        this: *mut Self,
        exception: Local<Value>,
        exceptionDetails: *mut ExceptionDetails,
        objectGroup: *const String16,
    ) {
        if exception.base.base.IsEmpty() {
            DispatchResponse::Success(ret);
            return;
        }
        let mut wrapped = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        let _wrapped = rt::guard(&raw mut wrapped);
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t_2, WrapOptions);
            rt::temp!(t_3, WrapOptions);
            rt::temp!(t_1, WrapOptions);
            if Value::IsNativeError(Local::<Value>::op_arrow(&raw const exception)) {
                WrapOptions::ctor(t_1.p(), {
                    *t_2.p() = WrapOptions {
                        mode: wrap_mode::kIdOnly,
                        serializationOptions: WrapSerializationOptions {
                            maxDepth: kMaxInt,
                            additionalParameters: Global::<Object>::new(),
                        },
                    };
                    t_2.live()
                });
            } else {
                WrapOptions::ctor(t_1.p(), {
                    *t_3.p() = WrapOptions {
                        mode: wrap_mode::kPreview,
                        serializationOptions: WrapSerializationOptions {
                            maxDepth: kMaxInt,
                            additionalParameters: Global::<Object>::new(),
                        },
                    };
                    t_3.live()
                });
            }
            Self::wrapObject(response, this, exception, objectGroup, t_1.live(), &raw mut wrapped);
        }
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        ExceptionDetails::setException(exceptionDetails, __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut wrapped));
        DispatchResponse::Success(ret);
    }

    pub unsafe fn createExceptionDetails(
        ret: *mut DispatchResponse,
        this: *mut Self,
        tryCatch: *const TryCatch,
        objectGroup: *const String16,
        result: *mut unique_ptr_ExceptionDetails,
    ) {
        if !TryCatch::HasCaught(tryCatch) {
            DispatchResponse::InternalError(ret);
            return;
        }
        let message = TryCatch::Message(tryCatch);
        let exception = TryCatch::Exception(tryCatch);
        Self::createExceptionDetails_Local_Message(ret, this, message, exception, objectGroup, result);
    }

    pub unsafe fn createExceptionDetails_Local_Message(
        ret: *mut DispatchResponse,
        this: *mut Self,
        message: Local<Message>,
        exception: Local<Value>,
        objectGroup: *const String16,
        result: *mut unique_ptr_ExceptionDetails,
    ) {
        let mut messageText = rt::room!(String16);
        if message.base.base.IsEmpty() {
            String16::ctor(&raw mut messageText);
        } else {
            toProtocolString(
                &raw mut messageText,
                InspectedContext::isolate((*this).m_context),
                Message::Get(Local::<Message>::op_arrow(&raw const message)),
            );
        }
        let _messageText = rt::guard(&raw mut messageText);
        let mut exceptionDetails: unique_ptr_ExceptionDetails = {
            rt::temp!(t_2, ExceptionDetails_ExceptionDetailsBuilder<0>);
            rt::temp!(t_1, String16);
            *t_2.p() = ExceptionDetails::create();
            ExceptionDetails_ExceptionDetailsBuilder::<30>::build(
                ExceptionDetails_ExceptionDetailsBuilder::<14>::setColumnNumber(
                    ExceptionDetails_ExceptionDetailsBuilder::<6>::setLineNumber(
                        ExceptionDetails_ExceptionDetailsBuilder::<2>::setText(
                            ExceptionDetails_ExceptionDetailsBuilder::<0>::setExceptionId(
                                t_2.live(),
                                V8InspectorImpl::nextExceptionId(InspectedContext::inspector((*this).m_context)) as i32,
                            ),
                            {
                                if exception.base.base.IsEmpty() {
                                    String16::v8_inspector_ctor_String16_ref_58ce5(t_1.p(), &raw const messageText);
                                } else {
                                    String16::ctor_i8_ptr(t_1.p(), c"Uncaught".as_ptr());
                                }
                                t_1.live()
                            },
                        ),
                        if message.base.base.IsEmpty() {
                            0
                        } else {
                            Message::GetLineNumber(
                                Local::<Message>::op_arrow(&raw const message),
                                InspectedContext::context((*this).m_context),
                            )
                            .FromMaybe(&1)
                            .wrapping_sub(1)
                        },
                    ),
                    if message.base.base.IsEmpty() {
                        0
                    } else {
                        Message::GetStartColumn_Local_Context(
                            Local::<Message>::op_arrow(&raw const message),
                            InspectedContext::context((*this).m_context),
                        )
                        .FromMaybe(&0)
                    },
                ),
            )
        };
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        if !message.base.base.IsEmpty() {
            {
                let mut t_4 = rt::room!(ScriptOrigin);
                rt::temp!(t_3, String16);
                ExceptionDetails::setScriptId(exceptionDetails.op_arrow(), {
                    String16::fromInteger(
                        t_3.p(),
                        ScriptOrigin::ScriptId({
                            t_4 = Message::GetScriptOrigin(Local::<Message>::op_arrow(&raw const message));
                            &raw const t_4
                        }),
                    );
                    t_3.live()
                });
            }
            let stackTrace = Message::GetStackTrace(Local::<Message>::op_arrow(&raw const message));
            if !stackTrace.base.base.IsEmpty()
                && StackTrace::GetFrameCount(Local::<StackTrace>::op_arrow(&raw const stackTrace)) > 0
            {
                let mut v8StackTrace = V8Debugger::createStackTrace(
                    V8InspectorImpl::debugger(InspectedContext::inspector((*this).m_context)),
                    stackTrace,
                );
                let _v8StackTrace = rt::guard(&raw mut v8StackTrace);
                if v8StackTrace.to_bool() {
                    ExceptionDetails::setStackTrace(
                        exceptionDetails.op_arrow(),
                        V8StackTraceImpl::buildInspectorObjectImpl(
                            v8StackTrace.op_arrow(),
                            V8InspectorImpl::debugger(InspectedContext::inspector((*this).m_context)),
                        ),
                    );
                }
            }
        }
        rt::local!(response, DispatchResponse);
        Self::addExceptionToDetails(response, this, exception, exceptionDetails.get(), objectGroup);
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        unique_ptr_ExceptionDetails::op_assign_unique_ptr_ExceptionDetails_ref(result, &raw mut exceptionDetails);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn wrapEvaluateResult(
        ret: *mut DispatchResponse,
        this: *mut Self,
        maybeResultValue: MaybeLocal<Value>,
        tryCatch: *const TryCatch,
        objectGroup: *const String16,
        wrapOptions: *const WrapOptions,
        throwOnSideEffect: bool,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
        exceptionDetails: *mut unique_ptr_ExceptionDetails,
    ) {
        let mut resultValue = Local::<Value>::new();
        if !TryCatch::HasCaught(tryCatch) {
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(&raw const maybeResultValue, &raw mut resultValue) {
                if !TryCatch::CanContinue(tryCatch) {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_1.live());
                    }
                    return;
                }
                DispatchResponse::InternalError(ret);
                return;
            }
            rt::local!(response, DispatchResponse);
            DispatchResponse::Success(response);
            let _response = rt::guard(response);
            {
                let mut sideEffectCheckScope = __Cr_optional_695cf::<
                    SideEffectCheckScope,
                    __optional_move_base_SideEffectCheckScope_0,
                >::__Cr_new_5e35f();
                let _sideEffectCheckScope = rt::guard(&raw mut sideEffectCheckScope);
                if throwOnSideEffect {
                    __Cr_optional_695cf::<SideEffectCheckScope, __optional_move_base_SideEffectCheckScope_0>::__Cr_emplace_Isolate_ptr_0_Isolate_ptr_ref_467_aa436(&raw mut sideEffectCheckScope, &mut InspectedContext::isolate((*this).m_context));
                }
                {
                    rt::temp!(t_2, DispatchResponse);
                    Self::wrapObject(t_2.p(), this, resultValue, objectGroup, wrapOptions, result);
                    DispatchResponse::op_assign(response, t_2.live());
                }
            }
            if DispatchResponse::IsSuccess(response) {
                if {
                    rt::temp!(t_3, String16);
                    String16::ctor_i8_ptr(t_3.p(), c"console".as_ptr());
                    String16::op_eq(objectGroup, t_3.live())
                } {
                    PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
                        &raw mut (*this).m_lastEvaluationResult.base,
                        InspectedContext::isolate((*this).m_context),
                        &raw const resultValue,
                    );
                    PersistentBase::<Value>::AnnotateStrongRetainer(
                        &raw mut (*this).m_lastEvaluationResult.base,
                        kGlobalHandleLabel.p() as *const i8,
                    );
                }
                DispatchResponse::Success(ret);
                return;
            }
            if !TryCatch::HasTerminated(tryCatch) && (!throwOnSideEffect || !TryCatch::HasCaught(tryCatch)) {
                DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                return;
            }
        }
        if TryCatch::HasTerminated(tryCatch) || !TryCatch::CanContinue(tryCatch) {
            {
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_4.p(), c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_4.live());
            }
            return;
        }
        let exception = TryCatch::Exception(tryCatch);
        if !throwOnSideEffect {
            let this_5 = V8InspectorImpl::client(InspectedContext::inspector((*this).m_context));
            ((**(this_5 as *const *const V8InspectorClient_vtable)).dispatchError)(
                this_5,
                rt::same_bytes(InspectedContext::context((*this).m_context)),
                rt::same_bytes(TryCatch::Message(tryCatch)),
                rt::same_bytes(exception),
            );
        }
        rt::local!(response, DispatchResponse);
        DispatchResponse::Success(response);
        let _response_2 = rt::guard(response);
        if throwOnSideEffect {
            rt::local!(sideEffectTryCatch, TryCatch);
            TryCatch::ctor(sideEffectTryCatch, InspectedContext::isolate((*this).m_context));
            let _sideEffectTryCatch = rt::guard(sideEffectTryCatch);
            {
                rt::local!(sideEffectCheckScope, SideEffectCheckScope);
                SideEffectCheckScope::ctor(sideEffectCheckScope, InspectedContext::isolate((*this).m_context));
                let _sideEffectCheckScope_2 = rt::guard(sideEffectCheckScope);
                {
                    rt::temp!(t_8, WrapOptions);
                    rt::temp!(t_9, WrapOptions);
                    rt::temp!(t_7, WrapOptions);
                    rt::temp!(t_6, DispatchResponse);
                    Self::wrapObject(
                        t_6.p(),
                        this,
                        exception,
                        objectGroup,
                        {
                            if Value::IsNativeError(Local::<Value>::op_arrow(&raw const exception)) {
                                WrapOptions::ctor(t_7.p(), {
                                    *t_8.p() = WrapOptions {
                                        mode: wrap_mode::kIdOnly,
                                        serializationOptions: WrapSerializationOptions {
                                            maxDepth: kMaxInt,
                                            additionalParameters: Global::<Object>::new(),
                                        },
                                    };
                                    t_8.live()
                                });
                            } else {
                                WrapOptions::ctor(t_7.p(), {
                                    *t_9.p() = WrapOptions {
                                        mode: wrap_mode::kPreview,
                                        serializationOptions: WrapSerializationOptions {
                                            maxDepth: kMaxInt,
                                            additionalParameters: Global::<Object>::new(),
                                        },
                                    };
                                    t_9.live()
                                });
                            }
                            t_7.live()
                        },
                        result,
                    );
                    DispatchResponse::op_assign(response, t_6.live());
                }
            }
            if !DispatchResponse::IsSuccess(response) {
                if TryCatch::HasCaught(sideEffectTryCatch) {
                    rt::local!(sideEffectCheckScope, SideEffectCheckScope);
                    SideEffectCheckScope::ctor(sideEffectCheckScope, InspectedContext::isolate((*this).m_context));
                    let _sideEffectCheckScope_3 = rt::guard(sideEffectCheckScope);
                    {
                        rt::temp!(t_12, WrapOptions);
                        rt::temp!(t_11, WrapOptions);
                        rt::temp!(t_10, DispatchResponse);
                        Self::wrapObject(
                            t_10.p(),
                            this,
                            TryCatch::Exception(sideEffectTryCatch),
                            objectGroup,
                            {
                                WrapOptions::ctor(t_11.p(), {
                                    *t_12.p() = WrapOptions {
                                        mode: wrap_mode::kIdOnly,
                                        serializationOptions: WrapSerializationOptions {
                                            maxDepth: kMaxInt,
                                            additionalParameters: Global::<Object>::new(),
                                        },
                                    };
                                    t_12.live()
                                });
                                t_11.live()
                            },
                            result,
                        );
                        DispatchResponse::op_assign(response, t_10.live());
                    }
                    if !DispatchResponse::IsSuccess(response) {
                        DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                        return;
                    }
                    Self::createExceptionDetails(ret, this, sideEffectTryCatch, objectGroup, exceptionDetails);
                    return;
                }
                if TryCatch::HasTerminated(sideEffectTryCatch) || !TryCatch::CanContinue(sideEffectTryCatch) {
                    {
                        rt::temp!(t_13, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_13.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::ServerError(ret, t_13.live());
                    }
                    return;
                }
                DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                return;
            }
        } else {
            {
                rt::temp!(t_16, WrapOptions);
                rt::temp!(t_17, WrapOptions);
                rt::temp!(t_15, WrapOptions);
                rt::temp!(t_14, DispatchResponse);
                Self::wrapObject(
                    t_14.p(),
                    this,
                    exception,
                    objectGroup,
                    {
                        if Value::IsNativeError(Local::<Value>::op_arrow(&raw const exception)) {
                            WrapOptions::ctor(t_15.p(), {
                                *t_16.p() = WrapOptions {
                                    mode: wrap_mode::kIdOnly,
                                    serializationOptions: WrapSerializationOptions {
                                        maxDepth: kMaxInt,
                                        additionalParameters: Global::<Object>::new(),
                                    },
                                };
                                t_16.live()
                            });
                        } else {
                            WrapOptions::ctor(t_15.p(), {
                                *t_17.p() = WrapOptions {
                                    mode: wrap_mode::kPreview,
                                    serializationOptions: WrapSerializationOptions {
                                        maxDepth: kMaxInt,
                                        additionalParameters: Global::<Object>::new(),
                                    },
                                };
                                t_17.live()
                            });
                        }
                        t_15.live()
                    },
                    result,
                );
                DispatchResponse::op_assign(response, t_14.live());
            }
            if !DispatchResponse::IsSuccess(response) {
                DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
                return;
            }
        }
        {
            rt::temp!(t_18, DispatchResponse);
            Self::createExceptionDetails(t_18.p(), this, tryCatch, objectGroup, exceptionDetails);
            DispatchResponse::op_assign(response, t_18.live());
        }
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn commandLineAPI(this: *mut Self) -> Local<Object> {
        if (*this).m_commandLineAPI.base.base.IsEmpty() {
            rt::local!(disable_break, DisableBreakScope);
            DisableBreakScope::ctor(disable_break, InspectedContext::isolate((*this).m_context));
            let _disable_break = rt::guard(disable_break);
            PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut (*this).m_commandLineAPI.base,
                InspectedContext::isolate((*this).m_context),
                &V8Console::createCommandLineAPI(
                    V8InspectorImpl::console(InspectedContext::inspector((*this).m_context)),
                    InspectedContext::context((*this).m_context),
                    (*this).m_sessionId,
                ),
            );
            PersistentBase::<Object>::AnnotateStrongRetainer(
                &raw mut (*this).m_commandLineAPI.base,
                kGlobalHandleLabel.p() as *const i8,
            );
        }
        PersistentBase::<Object>::Get(
            &raw const (*this).m_commandLineAPI.base,
            InspectedContext::isolate((*this).m_context),
        )
    }
}

impl InjectedScript_Scope {
    pub unsafe fn ctor(this: *mut Self, session: *mut V8InspectorSessionImpl) {
        (*this).vptr = &raw const InjectedScript_Scope_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_inspector = V8InspectorSessionImpl::inspector(session);
        (*this).m_injectedScript =
            <shared_ptr<InjectedScript>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>());
        (*this).m_inspectedContext = <shared_ptr<InspectedContext>>::__Cr_new_2f63b();
        (*this).m_handleScope = HandleScope::new(V8InspectorImpl::isolate((*this).m_inspector));
        TryCatch::ctor(&raw mut (*this).m_tryCatch, V8InspectorImpl::isolate((*this).m_inspector));
        (*this).m_context = Local::<Context>::new();
        (*this).m_commandLineAPIScope = unique_ptr_CommandLineAPIScope::new_157();
        (*this).m_ignoreExceptionsAndMuteConsole = false;
        (*this).m_previousPauseOnExceptionsState = NoBreakOnException;
        (*this).m_userGesture = false;
        (*this).m_allowEval = false;
        (*this).m_contextGroupId = V8InspectorSessionImpl::contextGroupId(session);
        (*this).m_sessionId = V8InspectorSessionImpl::sessionId(session);
    }

    pub unsafe fn initialize(ret: *mut DispatchResponse, this: *mut Self) {
        Self::cleanup(this);
        let session = V8InspectorImpl::sessionById((*this).m_inspector, (*this).m_contextGroupId, (*this).m_sessionId);
        if session.is_null() {
            DispatchResponse::InternalError(ret);
            return;
        }
        rt::local!(response, DispatchResponse);
        ((**(this as *const *const InjectedScript_Scope_vtable)).findInjectedScript)(response, this, session);
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        (*this).m_context = InspectedContext::context(InjectedScript::context((*this).m_injectedScript.op_arrow()));
        Context::Enter(Local::<Context>::op_arrow(&raw const (*this).m_context));
        if (*this).m_allowEval {
            Context::AllowCodeGenerationFromStrings(Local::<Context>::op_arrow(&raw const (*this).m_context), true);
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn installCommandLineAPI(this: *mut Self) {
        let session = V8InspectorImpl::sessionById((*this).m_inspector, (*this).m_contextGroupId, (*this).m_sessionId);
        if V8InspectorSessionImpl::clientTrustLevel(session) != V8Inspector::kFullyTrusted {
            return;
        }
        let p_1 = rt::operator_new(size_of::<V8Console_CommandLineAPIScope>()) as *mut V8Console_CommandLineAPIScope;
        V8Console_CommandLineAPIScope::ctor(
            p_1,
            (*this).m_context,
            InjectedScript::commandLineAPI((*this).m_injectedScript.op_arrow()),
            Context::Global(Local::<Context>::op_arrow(&raw const (*this).m_context)),
        );
        unique_ptr_CommandLineAPIScope::reset_CommandLineAPIScope_ptr(&raw mut (*this).m_commandLineAPIScope, p_1);
    }

    pub unsafe fn ignoreExceptionsAndMuteConsole(this: *mut Self) {
        (*this).m_ignoreExceptionsAndMuteConsole = true;
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_1 as *const *const V8InspectorClient_vtable)).muteMetrics)(this_1, (*this).m_contextGroupId);
        V8InspectorImpl::muteExceptions((*this).m_inspector, (*this).m_contextGroupId);
        (*this).m_previousPauseOnExceptionsState = Self::setPauseOnExceptionsState(this, NoBreakOnException);
    }

    pub unsafe fn setPauseOnExceptionsState(this: *mut Self, newState: ExceptionBreakState) -> ExceptionBreakState {
        if !V8Debugger::enabled(V8InspectorImpl::debugger((*this).m_inspector)) {
            return newState;
        }
        let presentState = V8Debugger::getPauseOnExceptionsState(V8InspectorImpl::debugger((*this).m_inspector));
        if presentState != newState {
            V8Debugger::setPauseOnExceptionsState(V8InspectorImpl::debugger((*this).m_inspector), newState);
        }
        presentState
    }

    pub unsafe fn pretendUserGesture(this: *mut Self) {
        (*this).m_userGesture = true;
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_1 as *const *const V8InspectorClient_vtable)).beginUserGesture)(this_1);
    }

    pub unsafe fn allowCodeGenerationFromStrings(this: *mut Self) {
        if Context::IsCodeGenerationFromStringsAllowed(Local::<Context>::op_arrow(&raw const (*this).m_context)) {
            return;
        }
        (*this).m_allowEval = true;
        Context::AllowCodeGenerationFromStrings(Local::<Context>::op_arrow(&raw const (*this).m_context), true);
    }

    pub unsafe fn setTryCatchVerbose(this: *mut Self) { TryCatch::SetVerbose(&raw mut (*this).m_tryCatch, true); }

    pub unsafe fn cleanup(this: *mut Self) {
        unique_ptr_CommandLineAPIScope::reset_CommandLineAPIScope_ptr(
            &raw mut (*this).m_commandLineAPIScope,
            std::ptr::null_mut::<V8Console_CommandLineAPIScope>(),
        );
        if !(*this).m_context.base.base.IsEmpty() {
            if (*this).m_allowEval {
                Context::AllowCodeGenerationFromStrings(
                    Local::<Context>::op_arrow(&raw const (*this).m_context),
                    false,
                );
            }
            Context::Exit(Local::<Context>::op_arrow(&raw const (*this).m_context));
            IndirectHandleBase::Clear(&raw mut (*this).m_context.base.base);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const InjectedScript_Scope_VTABLE.0.0.slots as *const rt::Table;
        if TryCatch::HasTerminated(&raw const (*this).m_tryCatch) {
            V8Debugger::reportTermination(V8InspectorImpl::debugger((*this).m_inspector));
        }
        if (*this).m_ignoreExceptionsAndMuteConsole {
            Self::setPauseOnExceptionsState(this, (*this).m_previousPauseOnExceptionsState);
            let this_1 = V8InspectorImpl::client((*this).m_inspector);
            ((**(this_1 as *const *const V8InspectorClient_vtable)).unmuteMetrics)(this_1, (*this).m_contextGroupId);
            V8InspectorImpl::unmuteExceptions((*this).m_inspector, (*this).m_contextGroupId);
        }
        if (*this).m_userGesture {
            let this_2 = V8InspectorImpl::client((*this).m_inspector);
            ((**(this_2 as *const *const V8InspectorClient_vtable)).endUserGesture)(this_2);
        }
        Self::cleanup(this);
        unique_ptr_CommandLineAPIScope::__Cr_dtor_99992(&raw mut (*this).m_commandLineAPIScope);
        TryCatch::dtor(&raw mut (*this).m_tryCatch);
        HandleScope::dtor(&raw mut (*this).m_handleScope);
        <shared_ptr<InspectedContext>>::dtor(&raw mut (*this).m_inspectedContext);
        <shared_ptr<InjectedScript>>::dtor(&raw mut (*this).m_injectedScript);
    }
}

impl InjectedScript_ContextScope {
    pub unsafe fn ctor(this: *mut Self, session: *mut V8InspectorSessionImpl, executionContextId: i32) {
        InjectedScript_Scope::ctor(this as *mut InjectedScript_Scope, session);
        (*this).vptr = &raw const InjectedScript_ContextScope_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_executionContextId = executionContextId;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const InjectedScript_ContextScope_VTABLE.0.0.slots as *const rt::Table;
        InjectedScript_Scope::dtor(this as *mut InjectedScript_Scope);
    }

    pub unsafe fn findInjectedScript(
        ret: *mut DispatchResponse,
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
    ) {
        V8InspectorSessionImpl::findInjectedScript(
            ret,
            session,
            (*this).m_executionContextId,
            &raw mut (*this).m_injectedScript,
            &raw mut (*this).m_inspectedContext,
        );
    }
}

impl InjectedScript_ObjectScope {
    pub unsafe fn ctor(this: *mut Self, session: *mut V8InspectorSessionImpl, remoteObjectId: *const String16) {
        InjectedScript_Scope::ctor(this as *mut InjectedScript_Scope, session);
        (*this).base.vptr = &raw const InjectedScript_ObjectScope_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_remoteObjectId, remoteObjectId);
        String16::ctor(&raw mut (*this).m_objectGroupName);
        (*this).m_object = Local::<Value>::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const InjectedScript_ObjectScope_VTABLE.0.0.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).m_objectGroupName);
        String16::dtor(&raw mut (*this).m_remoteObjectId);
        InjectedScript_Scope::dtor(this as *mut InjectedScript_Scope);
    }

    pub unsafe fn findInjectedScript(
        ret: *mut DispatchResponse,
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
    ) {
        let mut remoteId = unique_ptr_RemoteObjectId::new_157();
        let _remoteId = rt::guard(&raw mut remoteId);
        rt::local!(response, DispatchResponse);
        RemoteObjectId::parse(response, &raw const (*this).m_remoteObjectId, &raw mut remoteId);
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        let mut injectedScript = <shared_ptr<InjectedScript>>::__Cr_new_2f63b();
        let _injectedScript = rt::guard(&raw mut injectedScript);
        {
            rt::temp!(t_1, DispatchResponse);
            V8InspectorSessionImpl::findInjectedScript_RemoteObjectIdBase_ptr(
                t_1.p(),
                session,
                remoteId.get() as *mut RemoteObjectIdBase,
                &raw mut injectedScript,
                &raw mut (*this).base.m_inspectedContext,
            );
            DispatchResponse::op_assign(response, t_1.live());
        }
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        {
            rt::temp!(t_2, String16);
            InjectedScript::objectGroupName(t_2.p(), injectedScript.op_arrow(), remoteId.op_deref());
            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_objectGroupName, t_2.live());
        }
        {
            rt::temp!(t_3, DispatchResponse);
            InjectedScript::findObject(
                t_3.p(),
                injectedScript.op_arrow(),
                remoteId.op_deref(),
                &raw mut (*this).m_object,
            );
            DispatchResponse::op_assign(response, t_3.live());
        }
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        <shared_ptr<InjectedScript>>::__Cr_op_assign_T_ad9e7(&raw mut (*this).base.m_injectedScript, injectedScript);
        DispatchResponse::Success(ret);
    }
}

impl InjectedScript_CallFrameScope {
    pub unsafe fn ctor(this: *mut Self, session: *mut V8InspectorSessionImpl, remoteObjectId: *const String16) {
        InjectedScript_Scope::ctor(this as *mut InjectedScript_Scope, session);
        (*this).base.vptr = &raw const InjectedScript_CallFrameScope_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_remoteCallFrameId, remoteObjectId);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const InjectedScript_CallFrameScope_VTABLE.0.0.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).m_remoteCallFrameId);
        InjectedScript_Scope::dtor(this as *mut InjectedScript_Scope);
    }

    pub unsafe fn findInjectedScript(
        ret: *mut DispatchResponse,
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
    ) {
        let mut remoteId = unique_ptr_RemoteCallFrameId::new_157();
        let _remoteId = rt::guard(&raw mut remoteId);
        rt::local!(response, DispatchResponse);
        RemoteCallFrameId::parse(response, &raw const (*this).m_remoteCallFrameId, &raw mut remoteId);
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        (*this).m_frameOrdinal = (*remoteId.op_arrow()).frameOrdinal() as usize;
        V8InspectorSessionImpl::findInjectedScript_RemoteObjectIdBase_ptr(
            ret,
            session,
            remoteId.get() as *mut RemoteObjectIdBase,
            &raw mut (*this).base.m_injectedScript,
            &raw mut (*this).base.m_inspectedContext,
        );
    }
}

impl InjectedScript {
    pub unsafe fn isolateId(this: *const Self) -> usize {
        let session = V8InspectorImpl::sessionById(
            InspectedContext::inspector((*this).m_context),
            InspectedContext::contextGroupId((*this).m_context),
            (*this).m_sessionId,
        );
        if !session.is_null() { V8InspectorSessionImpl::isolateId(session) } else { 0 }
    }

    pub unsafe fn bindObject(ret: *mut String16, this: *mut Self, value: Local<Value>, groupName: *const String16) {
        if (*this).m_lastBoundObjectId <= 0 {
            (*this).m_lastBoundObjectId = 1;
        }
        let id = (*this).m_lastBoundObjectId;
        (*this).m_lastBoundObjectId = id.wrapping_add(1);
        PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
            unordered_map_i32_Global_Value::__Cr_op_index_i32_ref_f7585(
                &raw mut (*this).m_idToWrappedObject,
                &raw const id,
            ) as *mut PersistentBase<Value>,
            InspectedContext::isolate((*this).m_context),
            &raw const value,
        );
        PersistentBase::<Value>::AnnotateStrongRetainer(
            unordered_map_i32_Global_Value::__Cr_op_index_i32_ref_f7585(
                &raw mut (*this).m_idToWrappedObject,
                &raw const id,
            ) as *mut PersistentBase<Value>,
            kGlobalHandleLabel.p() as *const i8,
        );
        if !String16::isEmpty(groupName) && id > 0 {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                unordered_map_i32_String16::__Cr_op_index_i32_ref_5b452(
                    &raw mut (*this).m_idToObjectGroupName,
                    &raw const id,
                ),
                groupName,
            );
            vector_i32::__Cr_push_back_T_7444b(
                unordered_map_String16_vector_i32::__Cr_op_index_String16_ref_d8241(
                    &raw mut (*this).m_nameToObjectGroup,
                    groupName,
                ),
                id,
            );
        }
        RemoteObjectId::serialize(ret, Self::isolateId(this), InspectedContext::contextId((*this).m_context), id);
    }

    pub unsafe fn bindRemoteObjectIfNeeded(
        ret: *mut DispatchResponse,
        sessionId: i32,
        context: Local<Context>,
        value: Local<Value>,
        groupName: *const String16,
        remoteObject: *mut RemoteObject,
    ) {
        if remoteObject.is_null() {
            DispatchResponse::Success(ret);
            return;
        }
        if RemoteObject::hasValue(remoteObject) {
            DispatchResponse::Success(ret);
            return;
        }
        if RemoteObject::hasUnserializableValue(remoteObject) {
            DispatchResponse::Success(ret);
            return;
        }
        if {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            RemoteObject::getType(t_1.p(), remoteObject);
            String16::op_ne(t_1.live(), {
                String16::ctor_i8_ptr(t_2.p(), *RemoteObject_TypeEnum_Undefined.p());
                t_2.live()
            })
        } {
            let isolate = Isolate::GetCurrent();
            let inspector = GetInspector(isolate) as *mut V8InspectorImpl;
            let mut inspectedContext =
                V8InspectorImpl::getContext(inspector, InspectedContext::contextId_Local_Context(context));
            let _inspectedContext = rt::guard(&raw mut inspectedContext);
            let mut injectedScript: shared_ptr<Self> = if inspectedContext.__Cr_to_bool_const_8afed() {
                InspectedContext::getInjectedScript(inspectedContext.op_arrow(), sessionId)
            } else {
                <shared_ptr<Self>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>())
            };
            let _injectedScript = rt::guard(&raw mut injectedScript);
            if !injectedScript.__Cr_to_bool_const_8afed() {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_3.p(),
                        c"Cannot find context with specified id".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::ServerError(ret, t_3.live());
                }
                return;
            }
            {
                rt::temp!(t_4, String16);
                Self::bindObject(t_4.p(), injectedScript.op_arrow(), value, groupName);
                RemoteObject::setObjectId(remoteObject, t_4.live());
            }
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn unbindObject(this: *mut Self, id: i32) {
        unordered_map_i32_Global_Value::__Cr_erase_i32_ref_04f3d(&raw mut (*this).m_idToWrappedObject, &raw const id);
        unordered_map_i32_String16::__Cr_erase_i32_ref_04f3d(&raw mut (*this).m_idToObjectGroupName, &raw const id);
    }
}

impl PromiseHandlerTracker {
    pub unsafe fn ctor(this: *mut Self) {
        map_isize_6e5c::ctor(&raw mut (*this).m_promiseHandlers);
        (*this).m_lastUsedId = 1;
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::discardAll(this);
        map_isize_6e5c::__Cr_dtor_2a842(&raw mut (*this).m_promiseHandlers);
    }

    pub unsafe fn create_afaa(
        this: *mut Self,
        args: *mut *mut V8InspectorSessionImpl,
        args_2: *mut i32,
        args_3: *const String16,
        args_4: *mut unique_ptr_WrapOptions,
        args_5: *mut bool,
        args_6: *mut weak_ptr<EvaluateCallback>,
        args_7: *mut Local<Promise>,
    ) -> isize {
        let v_1 = (*this).m_lastUsedId;
        (*this).m_lastUsedId = v_1.wrapping_add(1);
        let mut id = v_1;
        let p_2 = rt::operator_new(size_of::<InjectedScript_ProtocolPromiseHandler>())
            as *mut InjectedScript_ProtocolPromiseHandler;
        InjectedScript_ProtocolPromiseHandler::ctor(
            p_2,
            *args,
            *args_2,
            args_3,
            unique_ptr_WrapOptions::new(args_4),
            *args_5,
            weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d(*args_6),
            *args_7,
        );
        let mut handler = p_2;
        map_isize_6e5c::emplace_isize_ref_73b4(&raw mut (*this).m_promiseHandlers, &raw mut id, &raw mut handler);
        id
    }

    pub unsafe fn discard(this: *mut Self, id: isize, reason: PromiseHandlerTracker_DiscardReason) {
        let iter = map_isize_6e5c::find_isize_ref(&raw mut (*this).m_promiseHandlers, &raw const id);
        let _cmp = CmpNEImpl_8afe(iter, map_isize_6e5c::end::<__tree_node_05fb>(&raw mut (*this).m_promiseHandlers));
        rt::check!(_cmp, V8_Fatal, c"iter != m_promiseHandlers.end()");
        let handler =
            (*__map_iterator::<__tree_iterator_a7fc>::__Cr_op_arrow_const_f7497(&raw const iter)).second.get();
        match reason {
            promise_handler_tracker_discard_reason::kPromiseCollected => {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, DispatchResponse);
                DispatchResponse::ServerError(t_1.p(), {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"Promise was collected".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                });
                Self::sendFailure(this, handler, t_1.live());
            }
            promise_handler_tracker_discard_reason::kTearDown => {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, DispatchResponse);
                DispatchResponse::ServerError(t_3.p(), {
                    <basic_string<i8>>::ctor_0(
                        t_4.p(),
                        c"Tearing down inspector/session/context".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_4.live()
                });
                Self::sendFailure(this, handler, t_3.live());
            }
            promise_handler_tracker_discard_reason::kFulfilled => {
                // Do nothing.
            }
            _ => {}
        }
        map_isize_6e5c::erase_isize_ref(&raw mut (*this).m_promiseHandlers, &raw const id);
    }

    pub unsafe fn get(this: *const Self, id: isize) -> *mut InjectedScript_ProtocolPromiseHandler {
        let iter = map_isize_6e5c::find_isize_ref_const(&raw const (*this).m_promiseHandlers, &raw const id);
        if __Cr_op_eq_T_T_70eaf::<isize, unique_ptr_ProtocolPromiseHandler, __tree_node_05fb>(
            iter,
            map_isize_6e5c::end_const::<__tree_node_05fb>(&raw const (*this).m_promiseHandlers),
        ) {
            return std::ptr::null_mut::<InjectedScript_ProtocolPromiseHandler>();
        }
        (*__map_const_iterator::<__tree_const_iterator_055c>::__Cr_op_arrow_const_d574b(&raw const iter)).second.get()
    }

    pub unsafe fn makeWeakForContext(this: *mut Self, executionContextId: i32) {
        let mut begin_1 = map_isize_6e5c::begin::<__tree_node_05fb>(&raw mut (*this).m_promiseHandlers);
        let end_1 = map_isize_6e5c::end::<__tree_node_05fb>(&raw mut (*this).m_promiseHandlers);
        while __Cr_op_ne_T_T_c0603::<isize, unique_ptr_ProtocolPromiseHandler, __tree_node_05fb>(begin_1, end_1) {
            let parts = __map_iterator::<__tree_iterator_a7fc>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
            let id = __Cr_get_T_598_adfe9::<isize, unique_ptr_ProtocolPromiseHandler>(parts);
            let handler = __Cr_get_T_598_ee0ff::<isize, unique_ptr_ProtocolPromiseHandler>(parts);
            if (*(*handler).op_arrow()).m_executionContextId == executionContextId {
                InjectedScript_ProtocolPromiseHandler::makeWeak((*handler).op_arrow(), *id);
            }
            __map_iterator::<__tree_iterator_a7fc>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn makeWeakForObjectGroup(this: *mut Self, sessionId: i32, objectGroup: *const String16) {
        let mut begin_1 = map_isize_6e5c::begin::<__tree_node_05fb>(&raw mut (*this).m_promiseHandlers);
        let end_1 = map_isize_6e5c::end::<__tree_node_05fb>(&raw mut (*this).m_promiseHandlers);
        while __Cr_op_ne_T_T_c0603::<isize, unique_ptr_ProtocolPromiseHandler, __tree_node_05fb>(begin_1, end_1) {
            let parts = __map_iterator::<__tree_iterator_a7fc>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
            let id = __Cr_get_T_598_adfe9::<isize, unique_ptr_ProtocolPromiseHandler>(parts);
            let handler = __Cr_get_T_598_ee0ff::<isize, unique_ptr_ProtocolPromiseHandler>(parts);
            if (*(*handler).op_arrow()).m_sessionId == sessionId
                && String16::op_eq(&raw const (*(*handler).op_arrow()).m_objectGroup, objectGroup)
            {
                InjectedScript_ProtocolPromiseHandler::makeWeak((*handler).op_arrow(), *id);
            }
            __map_iterator::<__tree_iterator_a7fc>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn makeWeakForSession(this: *mut Self, sessionId: i32) {
        let mut begin_1 = map_isize_6e5c::begin::<__tree_node_05fb>(&raw mut (*this).m_promiseHandlers);
        let end_1 = map_isize_6e5c::end::<__tree_node_05fb>(&raw mut (*this).m_promiseHandlers);
        while __Cr_op_ne_T_T_c0603::<isize, unique_ptr_ProtocolPromiseHandler, __tree_node_05fb>(begin_1, end_1) {
            let parts = __map_iterator::<__tree_iterator_a7fc>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
            let id = __Cr_get_T_598_adfe9::<isize, unique_ptr_ProtocolPromiseHandler>(parts);
            let handler = __Cr_get_T_598_ee0ff::<isize, unique_ptr_ProtocolPromiseHandler>(parts);
            if (*(*handler).op_arrow()).m_sessionId == sessionId {
                InjectedScript_ProtocolPromiseHandler::makeWeak((*handler).op_arrow(), *id);
            }
            __map_iterator::<__tree_iterator_a7fc>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn sendFailure(
        this: *const Self,
        handler: *mut InjectedScript_ProtocolPromiseHandler,
        response: *const DispatchResponse,
    ) {
        let inspector = (*handler).m_inspector;
        let session = V8InspectorImpl::sessionById(inspector, (*handler).m_contextGroupId, (*handler).m_sessionId);
        if session.is_null() {
            return;
        }
        rt::local!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, session, (*handler).m_executionContextId);
        let _scope = rt::guard(scope);
        rt::local!(res, DispatchResponse);
        InjectedScript_Scope::initialize(res, scope as *mut InjectedScript_Scope);
        let _res = rt::guard(res);
        if !DispatchResponse::IsSuccess(res) {
            return;
        }
        EvaluateCallback::sendFailure(
            weak_ptr::<EvaluateCallback>::__Cr_new_T_fe45d((*handler).m_callback),
            InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
            response,
        );
    }

    pub unsafe fn discardAll(this: *mut Self) {
        while !map_isize_6e5c::empty(&raw const (*this).m_promiseHandlers) {
            Self::discard(
                this,
                (*__map_iterator::<__tree_iterator_a7fc>::__Cr_op_arrow_const_f7497(&map_isize_6e5c::begin::<
                    __tree_node_05fb,
                >(
                    &raw mut (*this).m_promiseHandlers,
                )))
                .first,
                promise_handler_tracker_discard_reason::kTearDown,
            );
        }
        rt::check!(map_isize_6e5c::empty(&raw const (*this).m_promiseHandlers), V8_Fatal, c"m_promiseHandlers.empty()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallback_vtable {
    pub destroy: unsafe fn(*mut EvaluateCallback),
    pub delete: unsafe fn(*mut EvaluateCallback),
    pub sendSuccess: unsafe fn(*mut EvaluateCallback, usize, usize),
    pub sendFailure: unsafe fn(*mut EvaluateCallback, *const DispatchResponse),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallback {
    pub vptr: *const rt::Table,
}

pub static EvaluateCallback_VTABLE: rt::Const<(rt::VTable<EvaluateCallback_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvaluateCallback_vtable {
        destroy: EvaluateCallback::dtor,
        delete: |p0| unsafe {
            EvaluateCallback::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sendSuccess: |p0, p1, p2| rt::pure_virtual(),
        sendFailure: |p0, p1| rt::pure_virtual(),
    },
},));

impl EvaluateCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const EvaluateCallback_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript {
    pub m_context: *mut InspectedContext,
    pub m_sessionId: i32,
    pub m_lastEvaluationResult: Global<Value>,
    pub m_commandLineAPI: Global<Object>,
    pub m_lastBoundObjectId: i32,
    pub m_idToWrappedObject: unordered_map_i32_Global_Value,
    pub m_idToObjectGroupName: unordered_map_i32_String16,
    pub m_nameToObjectGroup: unordered_map_String16_vector_i32,
    pub m_evaluateCallbacks: unordered_set_shared_ptr_EvaluateCallback,
    pub m_customPreviewEnabled: bool,
}

impl InjectedScript {
    #[inline]
    pub unsafe fn context(this: *const Self) -> *mut InspectedContext { (*this).m_context }

    #[inline]
    pub unsafe fn sessionId(this: *const Self) -> i32 { (*this).m_sessionId }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript_Scope_vtable {
    pub destroy: unsafe fn(*mut InjectedScript_Scope),
    pub delete: unsafe fn(*mut InjectedScript_Scope),
    pub findInjectedScript: unsafe fn(*mut DispatchResponse, *mut InjectedScript_Scope, *mut V8InspectorSessionImpl),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript_Scope {
    pub vptr: *const rt::Table,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_injectedScript: shared_ptr<InjectedScript>,
    pub m_inspectedContext: shared_ptr<InspectedContext>,
    pub m_handleScope: HandleScope,
    pub m_tryCatch: TryCatch,
    pub m_context: Local<Context>,
    pub m_commandLineAPIScope: unique_ptr_CommandLineAPIScope,
    pub m_ignoreExceptionsAndMuteConsole: bool,
    pub m_previousPauseOnExceptionsState: ExceptionBreakState,
    pub m_userGesture: bool,
    pub m_allowEval: bool,
    pub m_contextGroupId: i32,
    pub m_sessionId: i32,
}

pub static InjectedScript_Scope_VTABLE: rt::Const<(rt::VTable<InjectedScript_Scope_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InjectedScript_Scope_vtable {
            destroy: InjectedScript_Scope::dtor,
            delete: |p0| unsafe {
                InjectedScript_Scope::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            findInjectedScript: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl InjectedScript_Scope {
    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> { (*this).m_context }

    #[inline]
    pub unsafe fn injectedScript(this: *const Self) -> *mut InjectedScript { (*this).m_injectedScript.get() }

    #[inline]
    pub unsafe fn tryCatch(this: *const Self) -> *const TryCatch { &raw const (*this).m_tryCatch }

    #[inline]
    pub unsafe fn inspector(this: *const Self) -> *mut V8InspectorImpl { (*this).m_inspector }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript_ContextScope_vtable {
    pub destroy: unsafe fn(*mut InjectedScript_ContextScope),
    pub delete: unsafe fn(*mut InjectedScript_ContextScope),
    pub findInjectedScript:
        unsafe fn(*mut DispatchResponse, *mut InjectedScript_ContextScope, *mut V8InspectorSessionImpl),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript_ContextScope {
    pub vptr: *const rt::Table,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_injectedScript: shared_ptr<InjectedScript>,
    pub m_inspectedContext: shared_ptr<InspectedContext>,
    pub m_handleScope: HandleScope,
    pub m_tryCatch: TryCatch,
    pub m_context: Local<Context>,
    pub m_commandLineAPIScope: unique_ptr_CommandLineAPIScope,
    pub m_ignoreExceptionsAndMuteConsole: bool,
    pub m_previousPauseOnExceptionsState: ExceptionBreakState,
    pub m_userGesture: bool,
    pub m_allowEval: bool,
    pub m_contextGroupId: i32,
    pub m_sessionId: i32,
    pub m_executionContextId: i32,
}

impl rt::Destroy for InjectedScript_ContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InjectedScript_ContextScope) { InjectedScript_ContextScope::dtor(this) }
}

pub static InjectedScript_ContextScope_VTABLE: rt::Const<(rt::VTable<InjectedScript_ContextScope_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InjectedScript_ContextScope_vtable {
            destroy: InjectedScript_ContextScope::dtor,
            delete: |p0| unsafe {
                InjectedScript_ContextScope::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            findInjectedScript: InjectedScript_ContextScope::findInjectedScript,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript_ObjectScope {
    pub base: InjectedScript_Scope,
    pub m_remoteObjectId: String16,
    pub m_objectGroupName: String16,
    pub m_object: Local<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript_ObjectScope_vtable {
    pub destroy: unsafe fn(*mut InjectedScript_ObjectScope),
    pub delete: unsafe fn(*mut InjectedScript_ObjectScope),
    pub findInjectedScript:
        unsafe fn(*mut DispatchResponse, *mut InjectedScript_ObjectScope, *mut V8InspectorSessionImpl),
}

impl rt::Destroy for InjectedScript_ObjectScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InjectedScript_ObjectScope) { InjectedScript_ObjectScope::dtor(this) }
}

pub static InjectedScript_ObjectScope_VTABLE: rt::Const<(rt::VTable<InjectedScript_ObjectScope_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InjectedScript_ObjectScope_vtable {
            destroy: InjectedScript_ObjectScope::dtor,
            delete: |p0| unsafe {
                InjectedScript_ObjectScope::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            findInjectedScript: InjectedScript_ObjectScope::findInjectedScript,
        },
    },));

impl InjectedScript_ObjectScope {
    #[inline]
    pub unsafe fn objectGroupName(this: *const Self) -> *const String16 { &raw const (*this).m_objectGroupName }

    #[inline]
    pub unsafe fn object(this: *const Self) -> Local<Value> { (*this).m_object }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript_CallFrameScope {
    pub base: InjectedScript_Scope,
    pub m_remoteCallFrameId: String16,
    pub m_frameOrdinal: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript_CallFrameScope_vtable {
    pub destroy: unsafe fn(*mut InjectedScript_CallFrameScope),
    pub delete: unsafe fn(*mut InjectedScript_CallFrameScope),
    pub findInjectedScript:
        unsafe fn(*mut DispatchResponse, *mut InjectedScript_CallFrameScope, *mut V8InspectorSessionImpl),
}

impl rt::Destroy for InjectedScript_CallFrameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InjectedScript_CallFrameScope) { InjectedScript_CallFrameScope::dtor(this) }
}

pub static InjectedScript_CallFrameScope_VTABLE: rt::Const<(rt::VTable<InjectedScript_CallFrameScope_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InjectedScript_CallFrameScope_vtable {
            destroy: InjectedScript_CallFrameScope::dtor,
            delete: |p0| unsafe {
                InjectedScript_CallFrameScope::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            findInjectedScript: InjectedScript_CallFrameScope::findInjectedScript,
        },
    },));

impl InjectedScript_CallFrameScope {
    #[inline]
    pub unsafe fn frameOrdinal(this: *const Self) -> usize { (*this).m_frameOrdinal }
}

/// Owns and tracks the life-time of {ProtocolPromiseHandler} instances.
/// Each Runtime#evaluate, Runtime#awaitPromise or Runtime#callFunctionOn
/// can create a {ProtocolPromiseHandler} to send the CDP response once it's
/// ready.
///
/// A {ProtocolPromiseHandler} can be destroyed by various events:
///
///   1) The evaluation promise fulfills (and we send the CDP response).
///   2) The evaluation promise gets GC'ed
///   3) The {PromiseHandlerTracker} owning the {ProtocolPromiseHandler} dies.
///
/// We keep the logic of {PromiseHandlerTracker} separate so it's
/// easier to move it. E.g. we could keep it on the inspector, session or
/// inspected context level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseHandlerTracker {
    pub m_promiseHandlers: map_isize_6e5c,
    pub m_lastUsedId: isize,
}

/// Any reason other then kFulfilled will send a CDP error response as to
/// not keep the request pending forever. Depending on when the
/// {PromiseHandlerTracker} is destructed, the {EvaluateCallback} might
/// already be dead and we can't send the error response (but that's fine).
pub type PromiseHandlerTracker_DiscardReason = i32;
pub mod promise_handler_tracker_discard_reason {
    pub const kFulfilled: i32 = 0;
    pub const kPromiseCollected: i32 = 1;
    pub const kTearDown: i32 = 2;
}
