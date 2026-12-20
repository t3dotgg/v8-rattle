// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/isolate-data.cc, test/inspector/isolate-data.h

use crate::imports::{fwrite, stdout};
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_exception::Exception;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_inspector::{
    StringBuffer, StringBuffer_vtable, StringView, V8ContextInfo, V8EmbedderState, V8Inspector, V8InspectorClient,
    V8InspectorSession_Inspectable, V8StackTrace, V8StackTraceId,
};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_MessageErrorLevel, Isolate_Scope};
use crate::include::v8_local_handle::{
    HandleScope, LocalVector_Value, Local_Context, Local_Data, Local_FixedArray, Local_FunctionTemplate, Local_Int32,
    Local_Message, Local_Module, Local_Name, Local_Object, Local_Promise, Local_StackFrame, Local_StackTrace,
    Local_String_, Local_Value, MaybeLocal_Function, MaybeLocal_Module, MaybeLocal_ObjectTemplate, MaybeLocal_Promise,
    MaybeLocal_Value, SealHandleScope, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::Maybe_i32;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask::microtasks_policy;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope};
use crate::include::v8_object::{Object, Private, side_effect_type};
use crate::include::v8_persistent_handle::{
    Global_Module, Global_String_, Global_Value, PersistentBase_Context, PersistentBase_Module, PersistentBase_Private,
    PersistentBase_String_, PersistentBase_Value,
};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{Int32, Integer, String_, String__Utf8Value, new_string_type};
use crate::include::v8_promise::{PromiseRejectMessage, kPromiseHandlerAddedAfterReject};
use crate::include::v8_script::{
    Module, Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask,
    ScriptCompiler_Source,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback, StartupData,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ObjectTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::logging::base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Allocator, unique_ptr_DeepSerializationResult, unique_ptr_StringBuffer, unique_ptr_V8Inspector,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u8};
use crate::src::flags::flags::v8_flags;
use crate::src::heap::heap::{EmbedderStackStateScope, embedder_stack_state_origin};
use crate::src::init::v8::V8;
use crate::src::inspector::test_interface::{DumpAsyncTaskStacksStateForTest, SetMaxAsyncTaskStacksForTest};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::libplatform::default_platform::NotifyIsolateShutdown;
use crate::test_::common::copies::include::cppgc::persistent::BasicPersistent_DevToolsSession_1dd3;
use crate::test_::common::copies::include::v8_persistent_handle::Global_Private;
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_unique_ptr_SetupGlobalTask_ptr, op_eq___wrap_iter_unique_ptr_SetupGlobalTask_ptr_ref,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_Channel;
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    make_unique_StringBufferImpl_2817, unique_ptr_Inspectable, unique_ptr_Isolate_IsolateDeleter,
};
use crate::test_::common::copies::lib::__optional::optional::optional_Locker;
use crate::test_::common::copies::lib::__utility::pair::pair_const_i32_deb7;
use crate::test_::common::copies::lib::__vector::erase::erase_Global_Context_3ca8;
use crate::test_::common::copies::lib::__vector::vector::{vector_Global_Context, vector_unique_ptr_SetupGlobalTask};
use crate::test_::common::copies::lib::map::{
    __map_iterator_b4e1, __map_iterator_b925, map_i32_51f1, map_i32_vector_Global_Context,
    map_vector_u16_Global_Module, op_eq, op_eq___map_iterator_b925_ref, op_ne___map_iterator_b925_ref,
};
use crate::test_::common::copies::lib::source_location::__Cr_source_location___impl_value_e367a;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::test_::inspector::task_runner::TaskRunner;
use crate::test_::inspector::utils::{ToV8String, ToV8String_StringView_ref, ToVector};

pub const kInspectorIsolateDataTag: u16 = 1;

pub const kContextGroupIdTag: u16 = 2;

pub const kIsolateDataIndex: i32 = 2;

pub const kContextGroupIdIndex: i32 = 3;

pub unsafe fn Print(isolate: *mut Isolate, string: *const StringView) {
    let v8_string = ToV8String_StringView_ref(isolate, string);
    let mut utf8_string = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(&raw mut utf8_string, isolate, Local_Value::new_String_(v8_string));
    let _utf8_string = rt::guard(&raw mut utf8_string);
    fwrite(
        String__Utf8Value::op_deref(&raw mut utf8_string) as *const rt::c_void,
        size_of::<i8>(),
        String__Utf8Value::length(&raw const utf8_string),
        *stdout.p(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Inspectable {
    pub base: V8InspectorSession_Inspectable,
    pub object_: Global_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Inspectable_vtable {
    pub get: unsafe fn(*mut Inspectable, usize) -> Local_Value,
    pub destroy: unsafe fn(*mut Inspectable),
    pub delete: unsafe fn(*mut Inspectable),
}

pub static Inspectable_VTABLE: rt::Const<(rt::VTable<Inspectable_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Inspectable_vtable {
        get: |p0, p1| unsafe { Inspectable::get(p0, rt::same_bytes(p1)) },
        destroy: Inspectable::dtor,
        delete: |p0| unsafe {
            Inspectable::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Inspectable {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, object: Local_Value) -> Self {
        let mut this =
            Self { base: V8InspectorSession_Inspectable::new(), object_: Global_Value::new_Value(isolate, object) };
        this.base.vptr = &raw const Inspectable_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Inspectable_VTABLE.0.0.slots as *const rt::Table;
        Global_Value::dtor(&raw mut (*this).object_);
        V8InspectorSession_Inspectable::dtor(this as *mut V8InspectorSession_Inspectable);
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, context: Local_Context) -> Local_Value {
        PersistentBase_Value::Get(&raw const (*this).object_.base, Isolate::GetCurrent())
    }
}

impl InspectorIsolateData {
    pub unsafe fn ctor(
        this: *mut Self,
        task_runner: *mut TaskRunner,
        setup_global_tasks: *mut vector_unique_ptr_SetupGlobalTask,
        startup_data: *mut StartupData,
        with_inspector: WithInspector,
    ) {
        *(this as *mut V8InspectorClient) = V8InspectorClient::new();
        (*this).base.vptr = &raw const InspectorIsolateData_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_runner_ = task_runner;
        (*this).setup_global_tasks_ =
            vector_unique_ptr_SetupGlobalTask::new_vector_unique_ptr_SetupGlobalTask_ref(setup_global_tasks);
        (*this).array_buffer_allocator_ = unique_ptr_Allocator::new_default_delete_Allocator_0();
        (*this).isolate_ = unique_ptr_Isolate_IsolateDeleter::new_IsolateDeleter_0();
        (*this).locker_ = optional_Locker::new();
        (*this).inspector_ = unique_ptr_V8Inspector::new_default_delete_V8Inspector_0();
        (*this).last_context_group_id_ = 0;
        map_i32_vector_Global_Context::ctor(&raw mut (*this).contexts_);
        map_vector_u16_Global_Module::ctor(&raw mut (*this).modules_);
        map_i32_51f1::ctor(&raw mut (*this).sessions_);
        (*this).memory_info_ = Global_Value::new();
        (*this).current_time_set_ = false;
        (*this).current_time_ = 0.0;
        (*this).log_console_api_message_calls_ = false;
        (*this).log_max_async_call_stack_depth_changed_ = false;
        (*this).waiting_for_debugger_ = false;
        (*this).not_inspectable_private_ = Global_Private::new();
        (*this).resource_name_prefix_ = Global_String_::new();
        (*this).additional_console_api_ = Global_String_::new();
        rt::large!(params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(params);
        let _params = rt::guard(params);
        unique_ptr_Allocator::reset(
            &raw mut (*this).array_buffer_allocator_,
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        (*params).array_buffer_allocator = (*this).array_buffer_allocator_.get();
        (*params).snapshot_blob = startup_data;
        unique_ptr_Isolate_IsolateDeleter::reset(&raw mut (*this).isolate_, Isolate::New(params));
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_.get()));
        Isolate::SetMicrotasksPolicy((*this).isolate_.op_arrow(), microtasks_policy::kScoped);
        if with_inspector {
            Isolate::AddMessageListener(
                (*this).isolate_.op_arrow(),
                Some(Self::MessageHandler_plain),
                Local_Value::new(),
            );
            Isolate::SetPromiseRejectCallback((*this).isolate_.op_arrow(), Some(Self::PromiseRejectHandler));
            unique_ptr_V8Inspector::op_assign(
                &raw mut (*this).inspector_,
                &mut rt::scoped(V8Inspector::create((*this).isolate_.get(), this as *mut V8InspectorClient)).0,
            );
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_.get()));
        PersistentBase_Private::Reset_Private(
            &raw mut (*this).not_inspectable_private_.base,
            (*this).isolate_.get(),
            &Private::ForApi(
                (*this).isolate_.get(),
                String_::NewFromUtf8Literal_15(
                    (*this).isolate_.get(),
                    c"notInspectable".as_ptr() as *const [i8; 15],
                    new_string_type::kNormal,
                ),
            ),
        );
    }

    pub unsafe fn FromContext(context: Local_Context) -> *mut Self {
        Context::GetAlignedPointerFromEmbedderData(
            Local_Context::op_arrow(&raw const context),
            kIsolateDataIndex,
            kInspectorIsolateDataTag,
        ) as *mut Self
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const InspectorIsolateData_VTABLE.0.0.slots as *const rt::Table;
        // Enter the isolate before destructing this InspectorIsolateData, so that
        // destructors that run before the Isolate's destructor still see it as
        // entered. Use a v8::Locker, in case the thread destroying the isolate is
        // not the last one that entered it.
        optional_Locker::emplace_Isolate_ptr_0(&raw mut (*this).locker_, &mut Self::isolate(this));
        Isolate::Enter(Self::isolate(this));
        // Sessions need to be disconnected before the isolate is shutdown.
        let mut begin_1 = map_i32_51f1::begin(&raw mut (*this).sessions_);
        let end_1 = map_i32_51f1::end(&raw mut (*this).sessions_);
        while op_ne___map_iterator_b925_ref(begin_1, end_1) {
            let pair: *const pair_const_i32_deb7 = __map_iterator_b925::op_deref(&raw const begin_1);
            DevToolsSession::Disconnect(BasicPersistent_DevToolsSession_1dd3::op_arrow(&raw const (*pair).second));
            __map_iterator_b925::op_inc(&raw mut begin_1);
        }
        map_i32_51f1::clear(&raw mut (*this).sessions_);
        // We don't care about completing pending per-isolate tasks, just delete
        // them in case they still reference this Isolate.
        NotifyIsolateShutdown(V8::GetCurrentPlatform(), Self::isolate(this));
        Global_String_::dtor(&raw mut (*this).additional_console_api_);
        Global_String_::dtor(&raw mut (*this).resource_name_prefix_);
        Global_Private::dtor(&raw mut (*this).not_inspectable_private_);
        Global_Value::dtor(&raw mut (*this).memory_info_);
        map_i32_51f1::dtor(&raw mut (*this).sessions_);
        map_vector_u16_Global_Module::dtor(&raw mut (*this).modules_);
        map_i32_vector_Global_Context::dtor(&raw mut (*this).contexts_);
        unique_ptr_V8Inspector::dtor(&raw mut (*this).inspector_);
        optional_Locker::dtor(&raw mut (*this).locker_);
        unique_ptr_Isolate_IsolateDeleter::dtor(&raw mut (*this).isolate_);
        unique_ptr_Allocator::dtor(&raw mut (*this).array_buffer_allocator_);
        vector_unique_ptr_SetupGlobalTask::dtor(&raw mut (*this).setup_global_tasks_);
        V8InspectorClient::dtor(this as *mut V8InspectorClient);
    }

    pub unsafe fn CreateContextGroup(this: *mut Self) -> i32 {
        (*this).last_context_group_id_ = (*this).last_context_group_id_.wrapping_add(1);
        let context_group_id: i32 = (*this).last_context_group_id_;
        if !Self::CreateContext(this, context_group_id, StringView::new()) {
            return -1;
        }
        context_group_id
    }

    pub unsafe fn CreateContext(this: *mut Self, context_group_id: i32, name: StringView) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_.get()));
        let global_template = ObjectTemplate::New((*this).isolate_.get(), Local_FunctionTemplate::new());
        let mut it = vector_unique_ptr_SetupGlobalTask::begin(&raw mut (*this).setup_global_tasks_);
        while !{
            let a_2 = vector_unique_ptr_SetupGlobalTask::end(&raw mut (*this).setup_global_tasks_);
            op_eq___wrap_iter_unique_ptr_SetupGlobalTask_ptr_ref(it, a_2)
        } {
            let this_3 = (*it.op_deref()).op_arrow();
            ((**(this_3 as *const *const InspectorIsolateData_SetupGlobalTask_vtable)).Run)(
                this_3,
                (*this).isolate_.get(),
                rt::same_bytes(global_template),
            );
            __wrap_iter_unique_ptr_SetupGlobalTask_ptr::op_inc(&raw mut it);
        }
        let mut context = Context::New(
            (*this).isolate_.get(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.IsEmpty() {
            return false;
        }
        Context::SetAlignedPointerInEmbedderDataV2(
            Local_Context::op_arrow(&raw const context),
            kIsolateDataIndex,
            this as *mut rt::c_void,
            kInspectorIsolateDataTag,
        );
        // Should be 2-byte aligned.
        Context::SetAlignedPointerInEmbedderDataV2(
            Local_Context::op_arrow(&raw const context),
            kContextGroupIdIndex,
            context_group_id.wrapping_mul(2) as usize as *mut rt::c_void,
            kContextGroupIdTag,
        );
        vector_Global_Context::emplace_back_Isolate_ptr_Local_Context_ref(
            map_i32_vector_Global_Context::op_index(&raw mut (*this).contexts_, &raw const context_group_id),
            &mut (*this).isolate_.get(),
            &raw mut context,
        );
        if (*this).inspector_.to_bool() {
            Self::FireContextCreated(this, context, context_group_id, name);
        }
        true
    }

    pub unsafe fn GetDefaultContext(this: *mut Self, context_group_id: i32) -> Local_Context {
        PersistentBase_Context::Get(
            vector_Global_Context::begin(map_i32_vector_Global_Context::op_index(
                &raw mut (*this).contexts_,
                &raw const context_group_id,
            ))
            .op_arrow() as *const PersistentBase_Context,
            (*this).isolate_.get(),
        )
    }

    pub unsafe fn ResetContextGroup(this: *mut Self, context_group_id: i32) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::resetContextGroup(this_1 as *mut V8InspectorImpl, context_group_id);
    }

    pub unsafe fn GetContextGroupId(this: *mut Self, context: Local_Context) -> i32 {
        (Context::GetAlignedPointerFromEmbedderData(
            Local_Context::op_arrow(&raw const context),
            kContextGroupIdIndex,
            kContextGroupIdTag,
        ) as usize as isize
            / 2) as i32
    }

    pub unsafe fn RegisterModule(
        this: *mut Self,
        context: Local_Context,
        name: *mut __Cr_vector_u16_afb8d,
        source: *mut ScriptCompiler_Source,
        evaluate: bool,
    ) {
        let mut module = Local_Module::new();
        if !MaybeLocal_Module::ToLocal_Module(
            &ScriptCompiler::CompileModule(
                Self::isolate(this),
                source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ),
            &raw mut module,
        ) {
            return;
        }
        {
            rt::temp!(t_2, Global_Module);
            *t_2.p() = Global_Module::new_Module((*this).isolate_.get(), module);
            let a_1 = t_2.live();
            Global_Module::op_assign_Module(
                map_vector_u16_Global_Module::__Cr_op_index_vector_u16_ref_7e0b7(&raw mut (*this).modules_, name),
                a_1,
            )
        };
        if !Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
            Local_Module::op_arrow(&raw const module),
            context,
            Some(Self::ModuleResolveCallback_plain),
            None,
        )
        .FromMaybe(&false)
        {
            map_vector_u16_Global_Module::erase(&raw mut (*this).modules_, name);
            return;
        }
        if evaluate {
            let mut result = Local_Value::new();
            if !MaybeLocal_Promise::ToLocal_Value(
                &Module::Evaluate(Local_Module::op_arrow(&raw const module), context),
                &raw mut result,
            ) {}
        }
    }

    // static
    pub unsafe fn ModuleResolveCallback(
        context: Local_Context,
        specifier: Local_String_,
        import_attributes: Local_FixedArray,
        referrer: Local_Module,
    ) -> MaybeLocal_Module {
        // TODO(v8:11189) Consider JSON modules support in the InspectorClient
        let data = Self::FromContext(context);
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t_1, String__Utf8Value);
            String__Utf8Value::ctor(t_1.p(), Self::isolate(data), Local_Value::new_String_(specifier));
            string::ctor_0(&raw mut str_, String__Utf8Value::op_deref(t_1.live()), rt::zeroed!(allocator_i8));
        }
        let _str = rt::guard(&raw mut str_);
        let maybe_module: MaybeLocal_Module = {
            rt::temp!(t_2, __Cr_vector_u16_afb8d);
            ToVector(t_2.p(), Self::isolate(data), specifier);
            MaybeLocal_Module::new_Module(PersistentBase_Module::Get(
                map_vector_u16_Global_Module::__Cr_op_index_vector_u16_ref_88555(&raw mut (*data).modules_, t_2.live())
                    as *const PersistentBase_Module,
                Self::isolate(data),
            ))
        };
        if maybe_module.IsEmpty() {
            Isolate::ThrowError(
                Self::isolate(data),
                String_::Concat(
                    Self::isolate(data),
                    ToV8String(Self::isolate(data), c"Failed to resolve module: ".as_ptr()),
                    specifier,
                ),
            );
        }
        maybe_module
    }

    pub unsafe fn ConnectSession(
        this: *mut Self,
        context_group_id: i32,
        state: *const StringView,
        mut channel: shared_ptr_Channel,
        is_fully_trusted: bool,
        embedder_state: *mut V8EmbedderState,
    ) -> optional_i32 {
        let _channel = rt::guard(&raw mut channel);
        if op_eq(
            map_i32_vector_Global_Context::find(&raw mut (*this).contexts_, &raw const context_group_id),
            map_i32_vector_Global_Context::end(&raw mut (*this).contexts_),
        ) {
            return optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        }
        let session = DevToolsSession::Connect(
            (*this).isolate_.get(),
            (*this).inspector_.get(),
            context_group_id,
            state,
            if is_fully_trusted { V8Inspector::kFullyTrusted } else { V8Inspector::kUntrusted },
            if (*this).waiting_for_debugger_ {
                V8Inspector::kWaitingForDebugger
            } else {
                V8Inspector::kNotWaitingForDebugger
            },
            shared_ptr_Channel::new(&raw mut channel),
            &mut rt::scoped(V8EmbedderState::new_V8EmbedderState_ref(embedder_state)).0,
        );
        {
            rt::temp!(t_1, BasicPersistent_DevToolsSession_1dd3);
            BasicPersistent_DevToolsSession_1dd3::ctor(
                t_1.p(),
                session,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e367a.p() }),
            );
            let a_2 = t_1.live();
            BasicPersistent_DevToolsSession_1dd3::op_assign(
                map_i32_51f1::op_index(&raw mut (*this).sessions_, &mut DevToolsSession::session_id(session)),
                a_2,
            )
        };
        optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(DevToolsSession::session_id(session))
    }

    pub unsafe fn DisconnectSession(
        ret: *mut vector_u8,
        this: *mut Self,
        session_id: i32,
        context_task_runner: *mut TaskRunner,
    ) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let it = map_i32_51f1::find(&raw mut (*this).sessions_, &raw const session_id);
        if op_eq___map_iterator_b925_ref(it, map_i32_51f1::end(&raw mut (*this).sessions_)) {
            rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
            *ret = vector_u8::new();
            return;
        }
        let this_1 = DevToolsSession::v8_session(BasicPersistent_DevToolsSession_1dd3::op_arrow(
            &raw const (*__map_iterator_b925::op_arrow(&raw const it)).second,
        ));
        V8InspectorSessionImpl::state(ret, this_1 as *mut V8InspectorSessionImpl);
        let _result = rt::guard(ret);
        DevToolsSession::Disconnect(BasicPersistent_DevToolsSession_1dd3::op_arrow(
            &raw const (*__map_iterator_b925::op_arrow(&raw const it)).second,
        ));
        map_i32_51f1::erase(&raw mut (*this).sessions_, it);
        _result.forget();
    }

    pub unsafe fn SendMessage(this: *mut Self, session_id: i32, message: *const StringView) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let it = map_i32_51f1::find(&raw mut (*this).sessions_, &raw const session_id);
        if op_ne___map_iterator_b925_ref(it, map_i32_51f1::end(&raw mut (*this).sessions_)) {
            let this_1 = DevToolsSession::v8_session(BasicPersistent_DevToolsSession_1dd3::op_arrow(
                &raw const (*__map_iterator_b925::op_arrow(&raw const it)).second,
            ));
            V8InspectorSessionImpl::dispatchProtocolMessage(
                this_1 as *mut V8InspectorSessionImpl,
                *message,
                StringView::new(),
            );
        }
    }

    pub unsafe fn BreakProgram(
        this: *mut Self,
        context_group_id: i32,
        reason: *const StringView,
        details: *const StringView,
    ) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        {
            let mut range_1 = rt::room!(vector_i32);
            Self::GetSessionIds(&raw mut range_1, this, context_group_id);
            let ___range2 = rt::guard(&raw mut range_1);
            for session_id in
                rt::values(vector_i32::begin(&raw mut range_1).__i_, vector_i32::end(&raw mut range_1).__i_)
            {
                let it = map_i32_51f1::find(&raw mut (*this).sessions_, &raw const session_id);
                if op_ne___map_iterator_b925_ref(it, map_i32_51f1::end(&raw mut (*this).sessions_)) {
                    let this_1 = DevToolsSession::v8_session(BasicPersistent_DevToolsSession_1dd3::op_arrow(
                        &raw const (*__map_iterator_b925::op_arrow(&raw const it)).second,
                    ));
                    V8InspectorSessionImpl::breakProgram(this_1 as *mut V8InspectorSessionImpl, *reason, *details);
                }
            }
        }
    }

    pub unsafe fn Stop(this: *mut Self, session_id: i32) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let it = map_i32_51f1::find(&raw mut (*this).sessions_, &raw const session_id);
        if op_ne___map_iterator_b925_ref(it, map_i32_51f1::end(&raw mut (*this).sessions_)) {
            let this_1 = DevToolsSession::v8_session(BasicPersistent_DevToolsSession_1dd3::op_arrow(
                &raw const (*__map_iterator_b925::op_arrow(&raw const it)).second,
            ));
            V8InspectorSessionImpl::stop(this_1 as *mut V8InspectorSessionImpl);
        }
    }

    pub unsafe fn SchedulePauseOnNextStatement(
        this: *mut Self,
        context_group_id: i32,
        reason: *const StringView,
        details: *const StringView,
    ) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        {
            let mut range_1 = rt::room!(vector_i32);
            Self::GetSessionIds(&raw mut range_1, this, context_group_id);
            let ___range2 = rt::guard(&raw mut range_1);
            for session_id in
                rt::values(vector_i32::begin(&raw mut range_1).__i_, vector_i32::end(&raw mut range_1).__i_)
            {
                let it = map_i32_51f1::find(&raw mut (*this).sessions_, &raw const session_id);
                if op_ne___map_iterator_b925_ref(it, map_i32_51f1::end(&raw mut (*this).sessions_)) {
                    let this_1 = DevToolsSession::v8_session(BasicPersistent_DevToolsSession_1dd3::op_arrow(
                        &raw const (*__map_iterator_b925::op_arrow(&raw const it)).second,
                    ));
                    V8InspectorSessionImpl::schedulePauseOnNextStatement(
                        this_1 as *mut V8InspectorSessionImpl,
                        *reason,
                        *details,
                    );
                }
            }
        }
    }

    pub unsafe fn CancelPauseOnNextStatement(this: *mut Self, context_group_id: i32) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        {
            let mut range_1 = rt::room!(vector_i32);
            Self::GetSessionIds(&raw mut range_1, this, context_group_id);
            let ___range2 = rt::guard(&raw mut range_1);
            for session_id in
                rt::values(vector_i32::begin(&raw mut range_1).__i_, vector_i32::end(&raw mut range_1).__i_)
            {
                let it = map_i32_51f1::find(&raw mut (*this).sessions_, &raw const session_id);
                if op_ne___map_iterator_b925_ref(it, map_i32_51f1::end(&raw mut (*this).sessions_)) {
                    let this_1 = DevToolsSession::v8_session(BasicPersistent_DevToolsSession_1dd3::op_arrow(
                        &raw const (*__map_iterator_b925::op_arrow(&raw const it)).second,
                    ));
                    V8InspectorSessionImpl::cancelPauseOnNextStatement(this_1 as *mut V8InspectorSessionImpl);
                }
            }
        }
    }

    pub unsafe fn AsyncTaskScheduled(this: *mut Self, name: *const StringView, task: *mut rt::c_void, recurring: bool) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::asyncTaskScheduled(this_1 as *mut V8InspectorImpl, *name, task, recurring);
    }

    pub unsafe fn AsyncTaskStarted(this: *mut Self, task: *mut rt::c_void) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::asyncTaskStarted(this_1 as *mut V8InspectorImpl, task);
    }

    pub unsafe fn AsyncTaskFinished(this: *mut Self, task: *mut rt::c_void) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::asyncTaskFinished(this_1 as *mut V8InspectorImpl, task);
    }

    pub unsafe fn StoreCurrentStackTrace(this: *mut Self, description: *const StringView) -> V8StackTraceId {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::storeCurrentStackTrace(this_1 as *mut V8InspectorImpl, *description)
    }

    pub unsafe fn ExternalAsyncTaskStarted(this: *mut Self, parent: *const V8StackTraceId) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::externalAsyncTaskStarted(this_1 as *mut V8InspectorImpl, parent);
    }

    pub unsafe fn ExternalAsyncTaskFinished(this: *mut Self, parent: *const V8StackTraceId) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::externalAsyncTaskFinished(this_1 as *mut V8InspectorImpl, parent);
    }

    pub unsafe fn AddInspectedObject(this: *mut Self, session_id: i32, object: Local_Value) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let it = map_i32_51f1::find(&raw mut (*this).sessions_, &raw const session_id);
        if op_eq___map_iterator_b925_ref(it, map_i32_51f1::end(&raw mut (*this).sessions_)) {
            return;
        }
        let mut inspectable = unique_ptr_Inspectable::new_default_delete_Inspectable_0(rt::new_at(
            rt::operator_new(size_of::<Inspectable>()) as *mut Inspectable,
            Inspectable::new((*this).isolate_.get(), object),
        ));
        let _inspectable = rt::guard(&raw mut inspectable);
        let this_2 = DevToolsSession::v8_session(BasicPersistent_DevToolsSession_1dd3::op_arrow(
            &raw const (*__map_iterator_b925::op_arrow(&raw const it)).second,
        ));
        V8InspectorSessionImpl::addInspectedObject(
            this_2 as *mut V8InspectorSessionImpl,
            crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Inspectable::new_Inspectable_0a48(
                &raw mut inspectable,
            ),
        );
    }

    pub unsafe fn SetMaxAsyncTaskStacksForTest(this: *mut Self, limit: i32) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        SetMaxAsyncTaskStacksForTest((*this).inspector_.get(), limit);
    }

    pub unsafe fn DumpAsyncTaskStacksStateForTest(this: *mut Self) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        DumpAsyncTaskStacksStateForTest((*this).inspector_.get());
    }

    // static
    pub unsafe fn HandleMessage(message: Local_Message, exception: Local_Value) -> i32 {
        let isolate = Isolate::GetCurrent();
        let context = Isolate::GetEnteredOrMicrotaskContext(isolate);
        if context.base.base.IsEmpty() {
            return 0;
        }
        let inspector: *mut V8Inspector = (*Self::FromContext(context)).inspector_.get();
        let stack = Message::GetStackTrace(Local_Message::op_arrow(&raw const message));
        let mut script_id =
            ScriptOrigin::ScriptId(&Message::GetScriptOrigin(Local_Message::op_arrow(&raw const message)));
        if !stack.base.base.IsEmpty() && StackTrace::GetFrameCount(Local_StackTrace::op_arrow(&raw const stack)) > 0 {
            let top_script_id = StackFrame::GetScriptId(Local_StackFrame::op_arrow(&StackTrace::GetFrame(
                Local_StackTrace::op_arrow(&raw const stack),
                isolate,
                0,
            )));
            if top_script_id == script_id {
                script_id = 0;
            }
        }
        let line_number: i32 =
            Message::GetLineNumber(Local_Message::op_arrow(&raw const message), context).FromMaybe(&0);
        let mut column_number: i32 = 0;
        if Message::GetStartColumn_Local_Context(Local_Message::op_arrow(&raw const message), context).IsJust() {
            column_number = Maybe_i32::FromJust(&mut Message::GetStartColumn_Local_Context(
                Local_Message::op_arrow(&raw const message),
                context,
            ))
            .wrapping_add(1);
        }
        let detailed_message = StringView::new();
        let mut message_text_string = rt::room!(__Cr_vector_u16_afb8d);
        ToVector(&raw mut message_text_string, isolate, Message::Get(Local_Message::op_arrow(&raw const message)));
        let _message_text_string = rt::guard(&raw mut message_text_string);
        let message_text = StringView::new_u16_ptr(
            __Cr_vector_u16_afb8d::data(&raw mut message_text_string),
            __Cr_vector_u16_afb8d::size(&raw const message_text_string),
        );
        let mut url_string = __Cr_vector_u16_afb8d::new();
        let _url_string = rt::guard(&raw mut url_string);
        if Value::IsString(Local_Value::op_arrow(&ScriptOrigin::ResourceName(&Message::GetScriptOrigin(
            Local_Message::op_arrow(&raw const message),
        )))) {
            {
                let mut t_2 = rt::room!(ScriptOrigin);
                rt::temp!(t_1, __Cr_vector_u16_afb8d);
                ToVector(
                    t_1.p(),
                    isolate,
                    ScriptOrigin::ResourceName({
                        t_2 = Message::GetScriptOrigin(Local_Message::op_arrow(&raw const message));
                        &raw const t_2
                    })
                    .As_String_(),
                );
                __Cr_vector_u16_afb8d::__Cr_op_assign_vector_u16_ref_f2823(&raw mut url_string, t_1.live())
            };
        }
        let url = StringView::new_u16_ptr(
            __Cr_vector_u16_afb8d::data(&raw mut url_string),
            __Cr_vector_u16_afb8d::size(&raw const url_string),
        );
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, isolate);
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        V8InspectorImpl::exceptionThrown(
            inspector as *mut V8InspectorImpl,
            context,
            message_text,
            exception,
            detailed_message,
            url,
            line_number as u32,
            column_number as u32,
            V8InspectorImpl::createStackTrace(inspector as *mut V8InspectorImpl, stack),
            script_id,
        ) as i32
    }

    // static
    pub unsafe fn MessageHandler(message: Local_Message, exception: Local_Value) {
        Self::HandleMessage(message, exception);
    }

    // static
    pub unsafe fn PromiseRejectHandler(data: PromiseRejectMessage) {
        let isolate = Isolate::GetCurrent();
        let context = Isolate::GetEnteredOrMicrotaskContext(isolate);
        if context.base.base.IsEmpty() {
            return;
        }
        let promise = PromiseRejectMessage::GetPromise(&raw const data);
        let id_private = Private::ForApi(
            isolate,
            String_::NewFromUtf8Literal_3(isolate, c"id".as_ptr() as *const [i8; 3], new_string_type::kNormal),
        );
        if PromiseRejectMessage::GetEvent(&raw const data) as i32 == kPromiseHandlerAddedAfterReject as i32 {
            let mut id = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value(
                &Object::GetPrivate(Local_Promise::op_arrow(&raw const promise) as *mut Object, context, id_private),
                &raw mut id,
            ) {
                return;
            }
            if !Value::IsInt32(Local_Value::op_arrow(&raw const id)) {
                return;
            }
            let inspector: *mut V8Inspector = (*Self::FromContext(context)).inspector_.get();
            let mut seal_handle_scope = rt::room!(SealHandleScope);
            SealHandleScope::ctor(&raw mut seal_handle_scope, isolate);
            let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
            let reason_str: *const i8 = c"Handler added to rejected promise".as_ptr();
            V8InspectorImpl::exceptionRevoked(
                inspector as *mut V8InspectorImpl,
                context,
                Int32::Value(Local_Int32::op_arrow(&id.As_Int32())) as u32,
                StringView::new_u8_ptr(reason_str as *const u8, rt::strlen(reason_str)),
            );
            return;
        }
        let exception = PromiseRejectMessage::GetValue(&raw const data);
        let exception_id = Self::HandleMessage(Exception::CreateMessage(isolate, exception), exception);
        if exception_id != 0 && !Isolate::IsExecutionTerminating(isolate) {
            if Object::SetPrivate(
                Local_Promise::op_arrow(&raw const promise) as *mut Object,
                Isolate::GetCurrentContext(isolate),
                id_private,
                Local_Value::new_Integer(Integer::New(isolate, exception_id)),
            )
            .IsNothing()
            {}
        }
    }

    pub unsafe fn FireContextCreated(this: *mut Self, context: Local_Context, context_group_id: i32, name: StringView) {
        let mut info = V8ContextInfo::new(context, context_group_id, name);
        info.hasMemoryOnConsole = true;
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::contextCreated(this_1 as *mut V8InspectorImpl, &raw const info);
    }

    pub unsafe fn FireContextDestroyed(this: *mut Self, context: Local_Context) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::contextDestroyed(this_1 as *mut V8InspectorImpl, context);
    }

    pub unsafe fn FreeContext(this: *mut Self, context: Local_Context) {
        let context_group_id = Self::GetContextGroupId(this, context);
        let it = map_i32_vector_Global_Context::find(&raw mut (*this).contexts_, &raw const context_group_id);
        if op_eq(it, map_i32_vector_Global_Context::end(&raw mut (*this).contexts_)) {
            return;
        }
        erase_Global_Context_3ca8(&raw mut (*__map_iterator_b4e1::op_arrow(&raw const it)).second, &raw const context);
        if vector_Global_Context::empty(&raw const (*__map_iterator_b4e1::op_arrow(&raw const it)).second) {
            map_i32_vector_Global_Context::erase(&raw mut (*this).contexts_, it);
        }
    }

    pub unsafe fn GetSessionIds(ret: *mut vector_i32, this: *mut Self, context_group_id: i32) {
        *ret = vector_i32::new();
        let _result = rt::guard(ret);
        let mut begin_1 = map_i32_51f1::begin(&raw mut (*this).sessions_);
        let end_1 = map_i32_51f1::end(&raw mut (*this).sessions_);
        while op_ne___map_iterator_b925_ref(begin_1, end_1) {
            let it: *mut pair_const_i32_deb7 = __map_iterator_b925::op_deref(&raw const begin_1);
            if DevToolsSession::context_group_id(BasicPersistent_DevToolsSession_1dd3::op_arrow(
                &raw const (*it).second,
            )) == context_group_id
            {
                vector_i32::__Cr_push_back_i32_ref_d2721(ret, &raw const (*it).first);
            }
            __map_iterator_b925::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }

    pub unsafe fn isInspectableHeapObject(this: *mut Self, object: Local_Object) -> bool {
        let context = Isolate::GetCurrentContext(Self::isolate(this));
        let mut microtasks_scope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasks_scope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasks_scope = rt::guard(&raw mut microtasks_scope);
        !Object::HasPrivate(
            Local_Object::op_arrow(&raw const object),
            context,
            PersistentBase_Private::Get(&raw const (*this).not_inspectable_private_.base, Self::isolate(this)),
        )
        .FromMaybe(&false)
    }

    pub unsafe fn ensureDefaultContextInGroup(this: *mut Self, context_group_id: i32) -> Local_Context {
        Self::GetDefaultContext(this, context_group_id)
    }

    pub unsafe fn SetCurrentTimeMS(this: *mut Self, time: f64) {
        (*this).current_time_ = time;
        (*this).current_time_set_ = true;
    }

    pub unsafe fn currentTimeMS(this: *mut Self) -> f64 {
        if (*this).current_time_set_ {
            return (*this).current_time_;
        }
        let this_1 = V8::GetCurrentPlatform();
        Platform::CurrentClockTimeMillisecondsHighResolution(this_1)
    }

    pub unsafe fn SetMemoryInfo(this: *mut Self, memory_info: Local_Value) {
        PersistentBase_Value::Reset_Value(
            &raw mut (*this).memory_info_.base,
            (*this).isolate_.get(),
            &raw const memory_info,
        );
    }

    pub unsafe fn SetLogConsoleApiMessageCalls(this: *mut Self, log: bool) {
        (*this).log_console_api_message_calls_ = log;
    }

    pub unsafe fn SetLogMaxAsyncCallStackDepthChanged(this: *mut Self, log: bool) {
        (*this).log_max_async_call_stack_depth_changed_ = log;
    }

    pub unsafe fn SetAdditionalConsoleApi(this: *mut Self, api_script: StringView) {
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        PersistentBase_String_::Reset_String_(
            &raw mut (*this).additional_console_api_.base,
            Self::isolate(this),
            &ToV8String_StringView_ref(Self::isolate(this), &raw const api_script),
        );
    }

    pub unsafe fn memoryInfo(this: *mut Self, isolate: *mut Isolate, p2: Local_Context) -> MaybeLocal_Value {
        if (*this).memory_info_.base.base.IsEmpty() {
            return MaybeLocal_Value::new();
        }
        MaybeLocal_Value::new_Value(PersistentBase_Value::Get(&raw const (*this).memory_info_.base, isolate))
    }

    pub unsafe fn runMessageLoopOnPause(this: *mut Self, p1: i32) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        // Pumping the message loop below may trigger the execution of a stackless
        // GC. We need to override the embedder stack state, to force scanning the
        // stack, if this happens.
        let heap = crate::src::execution::isolate::Isolate::heap(
            TaskRunner::isolate((*this).task_runner_) as *mut crate::src::execution::isolate::Isolate
        );
        let mut scope = rt::room!(EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            &raw mut scope,
            heap,
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kMayContainHeapPointers,
        );
        let _scope = rt::guard(&raw mut scope);
        TaskRunner::RunMessageLoop((*this).task_runner_, true);
    }

    pub unsafe fn runIfWaitingForDebugger(this: *mut Self, p1: i32) { Self::quitMessageLoopOnPause(this); }

    pub unsafe fn quitMessageLoopOnPause(this: *mut Self) {
        let mut seal_handle_scope = rt::room!(SealHandleScope);
        SealHandleScope::ctor(&raw mut seal_handle_scope, Self::isolate(this));
        let _seal_handle_scope = rt::guard(&raw mut seal_handle_scope);
        TaskRunner::QuitMessageLoop((*this).task_runner_);
    }

    pub unsafe fn installAdditionalCommandLineAPI(this: *mut Self, context: Local_Context, object: Local_Object) {
        // PoC: mirror Blink's
        // ThreadDebuggerCommonImpl::installAdditionalCommandLineAPI
        // (third_party/blink/renderer/core/inspector/thread_debugger_common_impl.cc),
        // which installs `monitorEvents` / `unmonitorEvents` as own properties on the
        // commandLineAPI object via CreateFunctionPropertyWithData(...,
        // kHasSideEffect). The function body is irrelevant; only the side effect type
        // matters for the IsUnsafeCommandLineAPIFn check in v8-console.cc.
        {
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, context);
            let _context_scope = rt::guard(&raw mut context_scope);
            let noop = InspectorIsolateData_installAdditionalCommandLineAPI_Lambda { _empty: 0 };
            let fn_ = MaybeLocal_Function::ToLocalChecked(&mut Function::New(
                context,
                InspectorIsolateData_installAdditionalCommandLineAPI_Lambda::to_fn(&raw const noop),
                Local_Data::new_Value(Local_Value::new()),
                0,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
            ));
            Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&raw const object),
                context,
                Local_Value::new_String_(String_::NewFromUtf8Literal_14(
                    Self::isolate(this),
                    c"monitorEvents".as_ptr() as *const [i8; 14],
                    new_string_type::kNormal,
                )),
                Local_Value::new_Function(fn_),
            )
            .Check();
            Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&raw const object),
                context,
                Local_Value::new_String_(String_::NewFromUtf8Literal_16(
                    Self::isolate(this),
                    c"unmonitorEvents".as_ptr() as *const [i8; 16],
                    new_string_type::kNormal,
                )),
                Local_Value::new_Function(fn_),
            )
            .Check();
        }
        if (*this).additional_console_api_.base.base.IsEmpty() {
            return;
        }
        let _cmp = base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69(
            Isolate::GetCurrent(),
            Self::isolate(this),
        );
        rt::check!(_cmp, V8_Fatal, c"v8::Isolate::GetCurrent() == isolate()");
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope_2 = rt::guard(&raw mut context_scope);
        let mut origin = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin,
            Local_Value::new_String_(String_::NewFromUtf8Literal_21(
                Self::isolate(this),
                c"internal-console-api".as_ptr() as *const [i8; 21],
                new_string_type::kNormal,
            )),
            0,
            0,
            false,
            -1,
            Local_Value::new(),
            false,
            false,
            false,
            Local_Data::new(),
        );
        let mut scriptSource = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            PersistentBase_String_::Get(&raw const (*this).additional_console_api_.base, Self::isolate(this)),
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _scriptSource = rt::guard(&raw mut scriptSource);
        let mut script = ScriptCompiler::Compile(
            context,
            &raw mut scriptSource,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        );
        rt::check!(
            !Script::Run(
                v8_Local_Script_c65f6::op_arrow(&v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&raw mut script)),
                context
            )
            .IsEmpty(),
            V8_Fatal,
            c"!script.ToLocalChecked()->Run(context).IsEmpty()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorIsolateData_installAdditionalCommandLineAPI_Lambda {
    pub _empty: u8,
}

impl InspectorIsolateData_installAdditionalCommandLineAPI_Lambda {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo_Value) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo_Value)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo_Value) {}
}

impl InspectorIsolateData {
    pub unsafe fn consoleAPIMessage(
        this: *mut Self,
        contextGroupId: i32,
        contextId: i32,
        level_: Isolate_MessageErrorLevel,
        message: *const StringView,
        url: *const StringView,
        lineNumber: u32,
        columnNumber: u32,
        stack: *mut V8StackTrace,
    ) {
        if !(*this).log_console_api_message_calls_ {
            return;
        }
        match level_ {
            Isolate::kMessageLog => {
                rt::fprintf(*stdout.p(), c"log: ".as_ptr(), rt::va!());
            }
            Isolate::kMessageDebug => {
                rt::fprintf(*stdout.p(), c"debug: ".as_ptr(), rt::va!());
            }
            Isolate::kMessageInfo => {
                rt::fprintf(*stdout.p(), c"info: ".as_ptr(), rt::va!());
            }
            Isolate::kMessageError => {
                rt::fprintf(*stdout.p(), c"error: ".as_ptr(), rt::va!());
            }
            Isolate::kMessageWarning => {
                rt::fprintf(*stdout.p(), c"warning: ".as_ptr(), rt::va!());
            }
            Isolate::kMessageAll => {}
            _ => {}
        }
        Print((*this).isolate_.get(), message);
        rt::fprintf(*stdout.p(), c" (".as_ptr(), rt::va!());
        Print((*this).isolate_.get(), url);
        rt::fprintf(*stdout.p(), c":%d:%d)".as_ptr(), rt::va!(lineNumber, columnNumber));
        {
            rt::temp!(t_2, unique_ptr_StringBuffer);
            Print((*this).isolate_.get(), &{
                *t_2.p() = V8StackTraceImpl::toString(stack as *const V8StackTraceImpl);
                let this_1 = (*t_2.live()).op_arrow() as *const StringBuffer;
                ((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1)
            });
        }
        rt::fprintf(*stdout.p(), c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn maxAsyncCallStackDepthChanged(this: *mut Self, depth: i32) {
        if !(*this).log_max_async_call_stack_depth_changed_ {
            return;
        }
        rt::fprintf(*stdout.p(), c"maxAsyncCallStackDepthChanged: %d\n".as_ptr(), rt::va!(depth));
    }

    pub unsafe fn SetResourceNamePrefix(this: *mut Self, prefix: Local_String_) {
        PersistentBase_String_::Reset_String_(
            &raw mut (*this).resource_name_prefix_.base,
            Self::isolate(this),
            &raw const prefix,
        );
    }

    pub unsafe fn AssociateExceptionData(
        this: *mut Self,
        exception: Local_Value,
        key: Local_Name,
        value: Local_Value,
    ) -> bool {
        let this_1 = (*this).inspector_.op_arrow();
        V8InspectorImpl::associateExceptionData(
            this_1 as *mut V8InspectorImpl,
            Isolate::GetCurrentContext(Self::isolate(this)),
            exception,
            key,
            value,
        )
    }

    pub unsafe fn WaitForDebugger(this: *mut Self, context_group_id: i32) {
        (*this).waiting_for_debugger_ = true;
        Self::runMessageLoopOnPause(this, context_group_id);
        (*this).waiting_for_debugger_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBufferImpl {
    pub base: StringBuffer,
    pub data_: __Cr_vector_u16_afb8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBufferImpl_vtable {
    pub destroy: unsafe fn(*mut StringBufferImpl),
    pub delete: unsafe fn(*mut StringBufferImpl),
    pub string: unsafe fn(*const StringBufferImpl) -> StringView,
}

pub static StringBufferImpl_VTABLE: rt::Const<(rt::VTable<StringBufferImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBufferImpl_vtable {
        destroy: StringBufferImpl::dtor,
        delete: |p0| unsafe {
            StringBufferImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        string: StringBufferImpl::string,
    },
},));

impl StringBufferImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StringBufferImpl_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_u16_afb8d::dtor(&raw mut (*this).data_);
        StringBuffer::dtor(this as *mut StringBuffer);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, string: Local_String_) {
        *(this as *mut StringBuffer) = StringBuffer::new();
        (*this).base.vptr = &raw const StringBufferImpl_VTABLE.0.0.slots as *const rt::Table;
        ToVector(&raw mut (*this).data_, isolate, string);
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> StringView {
        StringView::new_u16_ptr(
            __Cr_vector_u16_afb8d::data_const(&raw const (*this).data_),
            __Cr_vector_u16_afb8d::size(&raw const (*this).data_),
        )
    }
}

impl InspectorIsolateData {
    pub unsafe fn resourceNameToUrl(this: *mut Self, resourceName: *const StringView) -> unique_ptr_StringBuffer {
        if (*this).resource_name_prefix_.base.base.IsEmpty() {
            return unique_ptr_StringBuffer::new_default_delete_StringBuffer_0_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let name = ToV8String_StringView_ref(Self::isolate(this), resourceName);
        let prefix = PersistentBase_String_::Get(&raw const (*this).resource_name_prefix_.base, Self::isolate(this));
        let url = String_::Concat(Self::isolate(this), prefix, name);
        unique_ptr_StringBuffer::new_StringBufferImpl_5d60(
            &mut rt::scoped(make_unique_StringBufferImpl_2817(Self::isolate(this), url)).0,
        )
    }

    pub unsafe fn generateUniqueId(this: *mut Self) -> isize {
        // Keep it not too random for tests.
        *InspectorIsolateData_generateUniqueId_last_unique_id.p() =
            (*InspectorIsolateData_generateUniqueId_last_unique_id.p()).wrapping_add(1);
        *InspectorIsolateData_generateUniqueId_last_unique_id.p()
    }
}

pub static InspectorIsolateData_generateUniqueId_last_unique_id: rt::Global<isize> = rt::Global::new(0);

pub type WithInspector = bool;
pub const kWithInspector: WithInspector = true;
pub const kNoInspector: WithInspector = false;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorIsolateData {
    pub base: V8InspectorClient,
    pub task_runner_: *mut TaskRunner,
    pub setup_global_tasks_: vector_unique_ptr_SetupGlobalTask,
    pub array_buffer_allocator_: unique_ptr_Allocator,
    pub isolate_: unique_ptr_Isolate_IsolateDeleter,
    // The locker_ field has to come after isolate_ because the locker has to
    // outlive the isolate.
    pub locker_: optional_Locker,
    pub inspector_: unique_ptr_V8Inspector,
    pub last_context_group_id_: i32,
    pub contexts_: map_i32_vector_Global_Context,
    pub modules_: map_vector_u16_Global_Module,
    pub sessions_: map_i32_51f1,
    pub memory_info_: Global_Value,
    pub current_time_set_: bool,
    pub current_time_: f64,
    pub log_console_api_message_calls_: bool,
    pub log_max_async_call_stack_depth_changed_: bool,
    pub waiting_for_debugger_: bool,
    pub not_inspectable_private_: Global_Private,
    pub resource_name_prefix_: Global_String_,
    pub additional_console_api_: Global_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorIsolateData_vtable {
    pub destroy: unsafe fn(*mut InspectorIsolateData),
    pub delete: unsafe fn(*mut InspectorIsolateData),
    pub runMessageLoopOnPause: unsafe fn(*mut InspectorIsolateData, i32),
    pub runMessageLoopOnInstrumentationPause: unsafe fn(*mut InspectorIsolateData, i32),
    pub quitMessageLoopOnPause: unsafe fn(*mut InspectorIsolateData),
    pub runIfWaitingForDebugger: unsafe fn(*mut InspectorIsolateData, i32),
    pub muteMetrics: unsafe fn(*mut InspectorIsolateData, i32),
    pub unmuteMetrics: unsafe fn(*mut InspectorIsolateData, i32),
    pub beginUserGesture: unsafe fn(*mut InspectorIsolateData),
    pub endUserGesture: unsafe fn(*mut InspectorIsolateData),
    pub deepSerialize: unsafe fn(*mut InspectorIsolateData, usize, i32, usize) -> unique_ptr_DeepSerializationResult,
    pub valueSubtype: unsafe fn(*mut InspectorIsolateData, usize) -> unique_ptr_StringBuffer,
    pub descriptionForValueSubtype: unsafe fn(*mut InspectorIsolateData, usize, usize) -> unique_ptr_StringBuffer,
    pub isInspectableHeapObject: unsafe fn(*mut InspectorIsolateData, usize) -> bool,
    pub ensureDefaultContextInGroup: unsafe fn(*mut InspectorIsolateData, i32) -> Local_Context,
    pub beginEnsureAllContextsInGroup: unsafe fn(*mut InspectorIsolateData, i32),
    pub endEnsureAllContextsInGroup: unsafe fn(*mut InspectorIsolateData, i32),
    pub installAdditionalCommandLineAPI: unsafe fn(*mut InspectorIsolateData, usize, usize),
    pub consoleAPIMessage: unsafe fn(
        *mut InspectorIsolateData,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub consoleAPIMessage_2: unsafe fn(
        *mut InspectorIsolateData,
        i32,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memoryInfo: unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize) -> MaybeLocal_Value,
    pub consoleTime: unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize),
    pub consoleTimeEnd: unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize),
    pub consoleTimeStamp: unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize),
    pub consoleTimeStampWithArgs: unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize, *const LocalVector_Value),
    pub consoleClear: unsafe fn(*mut InspectorIsolateData, i32),
    pub currentTimeMS: unsafe fn(*mut InspectorIsolateData) -> f64,
    pub startRepeatingTimer:
        unsafe fn(*mut InspectorIsolateData, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancelTimer: unsafe fn(*mut InspectorIsolateData, *mut rt::c_void),
    pub canExecuteScripts: unsafe fn(*mut InspectorIsolateData, i32) -> bool,
    pub maxAsyncCallStackDepthChanged: unsafe fn(*mut InspectorIsolateData, i32),
    pub resourceNameToUrl: unsafe fn(*mut InspectorIsolateData, *const StringView) -> unique_ptr_StringBuffer,
    pub generateUniqueId: unsafe fn(*mut InspectorIsolateData) -> isize,
    pub dispatchError: unsafe fn(*mut InspectorIsolateData, usize, usize, usize),
}

pub static InspectorIsolateData_VTABLE: rt::Const<(rt::VTable<InspectorIsolateData_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectorIsolateData_vtable {
            destroy: InspectorIsolateData::dtor,
            delete: |p0| unsafe {
                InspectorIsolateData::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            runMessageLoopOnPause: InspectorIsolateData::runMessageLoopOnPause,
            runMessageLoopOnInstrumentationPause: |p0, p1| unsafe {
                V8InspectorClient::runMessageLoopOnInstrumentationPause(p0 as *mut V8InspectorClient, p1)
            },
            quitMessageLoopOnPause: InspectorIsolateData::quitMessageLoopOnPause,
            runIfWaitingForDebugger: InspectorIsolateData::runIfWaitingForDebugger,
            muteMetrics: |p0, p1| unsafe { V8InspectorClient::muteMetrics(p0 as *mut V8InspectorClient, p1) },
            unmuteMetrics: |p0, p1| unsafe { V8InspectorClient::unmuteMetrics(p0 as *mut V8InspectorClient, p1) },
            beginUserGesture: |p0| unsafe { V8InspectorClient::beginUserGesture(p0 as *mut V8InspectorClient) },
            endUserGesture: |p0| unsafe { V8InspectorClient::endUserGesture(p0 as *mut V8InspectorClient) },
            deepSerialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deepSerialize(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            valueSubtype: |p0, p1| unsafe {
                V8InspectorClient::valueSubtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            descriptionForValueSubtype: |p0, p1, p2| unsafe {
                V8InspectorClient::descriptionForValueSubtype(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            isInspectableHeapObject: |p0, p1| unsafe {
                InspectorIsolateData::isInspectableHeapObject(p0, rt::same_bytes(p1))
            },
            ensureDefaultContextInGroup: InspectorIsolateData::ensureDefaultContextInGroup,
            beginEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::beginEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            endEnsureAllContextsInGroup: |p0, p1| unsafe {
                V8InspectorClient::endEnsureAllContextsInGroup(p0 as *mut V8InspectorClient, p1)
            },
            installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
                InspectorIsolateData::installAdditionalCommandLineAPI(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            consoleAPIMessage: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::consoleAPIMessage(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            consoleAPIMessage_2: InspectorIsolateData::consoleAPIMessage,
            memoryInfo: |p0, p1, p2| unsafe { InspectorIsolateData::memoryInfo(p0, p1, rt::same_bytes(p2)) },
            consoleTime: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTime(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeEnd: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeEnd(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStamp: |p0, p1, p2| unsafe {
                V8InspectorClient::consoleTimeStamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::consoleTimeStampWithArgs(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2), p3)
            },
            consoleClear: |p0, p1| unsafe { V8InspectorClient::consoleClear(p0 as *mut V8InspectorClient, p1) },
            currentTimeMS: InspectorIsolateData::currentTimeMS,
            startRepeatingTimer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::startRepeatingTimer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancelTimer: |p0, p1| unsafe { V8InspectorClient::cancelTimer(p0 as *mut V8InspectorClient, p1) },
            canExecuteScripts: |p0, p1| unsafe {
                V8InspectorClient::canExecuteScripts(p0 as *mut V8InspectorClient, p1)
            },
            maxAsyncCallStackDepthChanged: InspectorIsolateData::maxAsyncCallStackDepthChanged,
            resourceNameToUrl: InspectorIsolateData::resourceNameToUrl,
            generateUniqueId: InspectorIsolateData::generateUniqueId,
            dispatchError: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatchError(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorIsolateData_SetupGlobalTask_vtable {
    pub destroy: unsafe fn(*mut InspectorIsolateData_SetupGlobalTask),
    pub delete: unsafe fn(*mut InspectorIsolateData_SetupGlobalTask),
    pub Run: unsafe fn(*mut InspectorIsolateData_SetupGlobalTask, *mut Isolate, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorIsolateData_SetupGlobalTask {
    pub vptr: *const rt::Table,
}

pub static InspectorIsolateData_SetupGlobalTask_VTABLE: rt::Const<(
    rt::VTable<InspectorIsolateData_SetupGlobalTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectorIsolateData_SetupGlobalTask_vtable {
        destroy: InspectorIsolateData_SetupGlobalTask::dtor,
        delete: |p0| unsafe {
            InspectorIsolateData_SetupGlobalTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl InspectorIsolateData_SetupGlobalTask {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const InspectorIsolateData_SetupGlobalTask_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl InspectorIsolateData {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_.get() }

    #[inline]
    pub unsafe fn task_runner(this: *const Self) -> *mut TaskRunner { (*this).task_runner_ }

    pub unsafe fn ModuleResolveCallback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal_Module {
        Self::ModuleResolveCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn MessageHandler_plain(p0: usize, p1: usize) {
        Self::MessageHandler(rt::same_bytes(p0), rt::same_bytes(p1))
    }
}

// The isolate gets deleted by its {Dispose} method, not by the default
// deleter. Therefore we have to define a custom deleter for the unique_ptr to
// call {Dispose}. We have to use the unique_ptr so that the isolate get
// disposed in the right order, relative to other member variables.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorIsolateData_IsolateDeleter {
    pub _empty: u8,
}

impl InspectorIsolateData_IsolateDeleter {
    #[inline]
    pub unsafe fn call(self, isolate: *mut Isolate) {
        // Exit the isolate after it was entered by ~InspectorIsolateData.
        Isolate::Exit(isolate);
        Isolate::Dispose(isolate);
    }
}
