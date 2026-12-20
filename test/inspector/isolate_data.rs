// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/isolate-data.cc, test/inspector/isolate-data.h

use crate::imports::{fwrite, stdout};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_exception::Exception;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::{
    ClientTrustLevel, DeepSerializationResult, SessionPauseState, StringBuffer, StringView, V8ContextInfo,
    V8EmbedderState, V8Inspector, V8InspectorChannel, V8InspectorClient, V8InspectorSessionInspectable, V8StackTrace,
    V8StackTraceId,
};
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope, MessageErrorLevel};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal, SealHandleScope};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, Private, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{Int32, Integer, Name, NewStringType, String, Utf8Value};
use crate::include::v8_promise::{Promise, PromiseRejectEvent, PromiseRejectMessage};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, Module, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback, StartupData,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{
    MapContextVector, MapDevToolsSession, MapIteratorContextVector, MapModuleU16, __map_iterator, eq, ne,
};
use crate::lib::memory::{Delete, allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalLocker, optional};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::tree::{TreeIteratorDevToolsSession, TreeNodeContext, TreeNodeDevToolsSession};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorContextGlobal, VectorSetupGlobalTask, vector};
use crate::src::base::logging::{check, check_3, cmp_eq_impl_ptr_ptr, v8_fatal};
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope};
use crate::src::init::v8::V8;
use crate::src::inspector::test_interface::{dump_async_task_stacks_state_for_test, set_max_async_task_stacks_for_test};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::libplatform::default_platform::notify_isolate_shutdown;
use crate::test_::common::copies::lib::source_location::SOURCE_LOCATION_IMPL_2_VALUE;
use crate::test_::common::copies::lib::vector::erase;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::test_::inspector::task_runner::TaskRunner;
use crate::test_::inspector::utils::{to_v8_string, to_v8_string_string_view, to_vector};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WithInspector {
    WithInspector = 1,
    NoInspector = 0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorIsolateData {
    pub base: V8InspectorClient,
    pub task_runner: *mut TaskRunner,
    pub setup_global_tasks: VectorSetupGlobalTask,
    pub array_buffer_allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub isolate: unique_ptr<Isolate, IsolateDeleter>,
    /// The locker field has to come after isolate because the locker has to
    /// outlive the isolate.
    pub locker: OptionalLocker,
    pub inspector: unique_ptr<V8Inspector, default_delete<V8Inspector>>,
    pub last_context_group_id: i32,
    pub contexts: MapContextVector,
    pub modules: MapModuleU16,
    pub sessions: MapDevToolsSession,
    pub memory_info: Global<Value>,
    pub current_time_set: bool,
    pub current_time: f64,
    pub log_console_api_message_calls: bool,
    pub log_max_async_call_stack_depth_changed: bool,
    pub waiting_for_debugger: bool,
    pub not_inspectable_private: Global<Private>,
    pub resource_name_prefix: Global<String>,
    pub additional_console_api: Global<String>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupGlobalTask {
    pub vptr: *const rt::Table,
}

impl SetupGlobalTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SetupGlobalTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn run(this: *mut Self, isolate: *mut Isolate, global: Local<ObjectTemplate>) {
        ((**(this as *const *const SetupGlobalTaskVtable)).run)(this, isolate, rt::same_bytes(global))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupGlobalTaskVtable {
    pub destroy: unsafe fn(*mut SetupGlobalTask),
    pub delete: unsafe fn(*mut SetupGlobalTask),
    pub run: unsafe fn(*mut SetupGlobalTask, *mut Isolate, usize),
}

/// The isolate gets deleted by its {Dispose} method, not by the default
/// deleter. Therefore we have to define a custom deleter for the unique_ptr to
/// call {Dispose}. We have to use the unique_ptr so that the isolate get
/// disposed in the right order, relative to other member variables.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateDeleter {
    pub _empty: u8,
}

impl IsolateDeleter {
    #[inline]
    pub unsafe fn call(self, isolate: *mut Isolate) {
        // Exit the isolate after it was entered by ~InspectorIsolateData.
        Isolate::exit(isolate);
        Isolate::dispose(isolate);
    }
}

impl SetupGlobalTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(SETUP_GLOBAL_TASK_VTABLE) } }
}

pub static SETUP_GLOBAL_TASK_VTABLE: rt::Const<(rt::VTable<SetupGlobalTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetupGlobalTaskVtable {
        destroy: SetupGlobalTask::destroy,
        delete: |p0| unsafe {
            SetupGlobalTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl InspectorIsolateData {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const InspectorIsolateDataVtable)).delete)(this) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate.get() }

    #[inline]
    pub unsafe fn task_runner(this: *const Self) -> *mut TaskRunner { (*this).task_runner }

    pub unsafe fn module_resolve_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
        Self::module_resolve_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn message_handler_plain(p0: usize, p1: usize) {
        Self::message_handler(rt::same_bytes(p0), rt::same_bytes(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectorIsolateDataVtable {
    pub destroy: unsafe fn(*mut InspectorIsolateData),
    pub delete: unsafe fn(*mut InspectorIsolateData),
    pub run_message_loop_on_pause: unsafe fn(*mut InspectorIsolateData, i32),
    pub run_message_loop_on_instrumentation_pause: unsafe fn(*mut InspectorIsolateData, i32),
    pub quit_message_loop_on_pause: unsafe fn(*mut InspectorIsolateData),
    pub run_if_waiting_for_debugger: unsafe fn(*mut InspectorIsolateData, i32),
    pub mute_metrics: unsafe fn(*mut InspectorIsolateData, i32),
    pub unmute_metrics: unsafe fn(*mut InspectorIsolateData, i32),
    pub begin_user_gesture: unsafe fn(*mut InspectorIsolateData),
    pub end_user_gesture: unsafe fn(*mut InspectorIsolateData),
    pub deep_serialize: unsafe fn(
        *mut InspectorIsolateData,
        usize,
        i32,
        usize,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>,
    pub value_subtype:
        unsafe fn(*mut InspectorIsolateData, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub description_for_value_subtype:
        unsafe fn(*mut InspectorIsolateData, usize, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub is_inspectable_heap_object: unsafe fn(*mut InspectorIsolateData, usize) -> bool,
    pub ensure_default_context_in_group: unsafe fn(*mut InspectorIsolateData, i32) -> Local<Context>,
    pub begin_ensure_all_contexts_in_group: unsafe fn(*mut InspectorIsolateData, i32),
    pub end_ensure_all_contexts_in_group: unsafe fn(*mut InspectorIsolateData, i32),
    pub install_additional_command_line_api: unsafe fn(*mut InspectorIsolateData, usize, usize),
    pub console_api_message: unsafe fn(
        *mut InspectorIsolateData,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub console_api_message_2: unsafe fn(
        *mut InspectorIsolateData,
        i32,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memory_info: unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub console_time: unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize),
    pub console_time_end: unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize),
    pub console_time_stamp: unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize),
    pub console_time_stamp_with_args:
        unsafe fn(*mut InspectorIsolateData, *mut Isolate, usize, *const LocalVector<Value>),
    pub console_clear: unsafe fn(*mut InspectorIsolateData, i32),
    pub current_time_ms: unsafe fn(*mut InspectorIsolateData) -> f64,
    pub start_repeating_timer:
        unsafe fn(*mut InspectorIsolateData, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancel_timer: unsafe fn(*mut InspectorIsolateData, *mut rt::c_void),
    pub can_execute_scripts: unsafe fn(*mut InspectorIsolateData, i32) -> bool,
    pub max_async_call_stack_depth_changed: unsafe fn(*mut InspectorIsolateData, i32),
    pub resource_name_to_url: unsafe fn(
        *mut InspectorIsolateData,
        *const StringView,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub generate_unique_id: unsafe fn(*mut InspectorIsolateData) -> isize,
    pub dispatch_error: unsafe fn(*mut InspectorIsolateData, usize, usize, usize),
}

pub static INSPECTOR_ISOLATE_DATA_VTABLE: rt::Const<(rt::VTable<InspectorIsolateDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectorIsolateDataVtable {
            destroy: InspectorIsolateData::destroy,
            delete: |p0| unsafe {
                InspectorIsolateData::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_message_loop_on_pause: InspectorIsolateData::run_message_loop_on_pause,
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                V8InspectorClient::run_message_loop_on_instrumentation_pause(p0 as *mut V8InspectorClient, p1)
            },
            quit_message_loop_on_pause: InspectorIsolateData::quit_message_loop_on_pause,
            run_if_waiting_for_debugger: InspectorIsolateData::run_if_waiting_for_debugger,
            mute_metrics: |p0, p1| unsafe { V8InspectorClient::mute_metrics(p0 as *mut V8InspectorClient, p1) },
            unmute_metrics: |p0, p1| unsafe { V8InspectorClient::unmute_metrics(p0 as *mut V8InspectorClient, p1) },
            begin_user_gesture: |p0| unsafe { V8InspectorClient::begin_user_gesture(p0 as *mut V8InspectorClient) },
            end_user_gesture: |p0| unsafe { V8InspectorClient::end_user_gesture(p0 as *mut V8InspectorClient) },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deep_serialize(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            value_subtype: |p0, p1| unsafe {
                V8InspectorClient::value_subtype(p0 as *mut V8InspectorClient, rt::same_bytes(p1))
            },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                V8InspectorClient::description_for_value_subtype(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                InspectorIsolateData::is_inspectable_heap_object(p0, rt::same_bytes(p1))
            },
            ensure_default_context_in_group: InspectorIsolateData::ensure_default_context_in_group,
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::begin_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                V8InspectorClient::end_ensure_all_contexts_in_group(p0 as *mut V8InspectorClient, p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                InspectorIsolateData::install_additional_command_line_api(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8InspectorClient::console_api_message(p0 as *mut V8InspectorClient, p1, p2, p3, p4, p5, p6, p7)
            },
            console_api_message_2: InspectorIsolateData::console_api_message,
            memory_info: |p0, p1, p2| unsafe { InspectorIsolateData::memory_info(p0, p1, rt::same_bytes(p2)) },
            console_time: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_end(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_stamp(p0 as *mut V8InspectorClient, p1, rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::console_time_stamp_with_args(
                    p0 as *mut V8InspectorClient,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                )
            },
            console_clear: |p0, p1| unsafe { V8InspectorClient::console_clear(p0 as *mut V8InspectorClient, p1) },
            current_time_ms: InspectorIsolateData::current_time_ms,
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::start_repeating_timer(p0 as *mut V8InspectorClient, p1, p2, p3)
            },
            cancel_timer: |p0, p1| unsafe { V8InspectorClient::cancel_timer(p0 as *mut V8InspectorClient, p1) },
            can_execute_scripts: |p0, p1| unsafe {
                V8InspectorClient::can_execute_scripts(p0 as *mut V8InspectorClient, p1)
            },
            max_async_call_stack_depth_changed: InspectorIsolateData::max_async_call_stack_depth_changed,
            resource_name_to_url: InspectorIsolateData::resource_name_to_url,
            generate_unique_id: InspectorIsolateData::generate_unique_id,
            dispatch_error: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatch_error(
                    p0 as *mut V8InspectorClient,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

rt::forward!(SetupGlobalTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(InspectorIsolateData as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub const INSPECTOR_ISOLATE_DATA_TAG: u16 = 1;

pub const CONTEXT_GROUP_ID_TAG: u16 = 2;

pub const ISOLATE_DATA_INDEX: i32 = 2;

pub const CONTEXT_GROUP_ID_INDEX: i32 = 3;

pub unsafe fn print(isolate: *mut Isolate, string: *const StringView) {
    let v8_string = to_v8_string_string_view(isolate, string);
    rt::object!(utf8_string = Utf8Value::construct(isolate, Local::<Value>::from_local(v8_string)));
    fwrite(
        Utf8Value::deref_mut(utf8_string) as *const rt::c_void,
        size_of::<i8>(),
        Utf8Value::length(utf8_string),
        *stdout.p(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Inspectable {
    pub base: V8InspectorSessionInspectable,
    pub object: Global<Value>,
}

impl Inspectable {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, object: Local<Value>) -> Self {
        let mut this =
            Self { base: V8InspectorSessionInspectable::new(), object: Global::<Value>::with_isolate(isolate, object) };
        this.base.vptr = rt::table!(INSPECTABLE_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const InspectableVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(INSPECTABLE_VTABLE);
        Global::<Value>::destroy(&raw mut (*this).object);
        V8InspectorSessionInspectable::destroy(this as *mut V8InspectorSessionInspectable);
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, context: Local<Context>) -> Local<Value> {
        PersistentBase::<Value>::get(&raw const (*this).object.base, Isolate::get_current())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectableVtable {
    pub get: unsafe fn(*mut Inspectable, usize) -> Local<Value>,
    pub destroy: unsafe fn(*mut Inspectable),
    pub delete: unsafe fn(*mut Inspectable),
}

pub static INSPECTABLE_VTABLE: rt::Const<(rt::VTable<InspectableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectableVtable {
        get: |p0, p1| unsafe { Inspectable::get(p0, rt::same_bytes(p1)) },
        destroy: Inspectable::destroy,
        delete: |p0| unsafe {
            Inspectable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(Inspectable as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl InspectorIsolateData {
    pub unsafe fn construct(
        this: *mut Self,
        task_runner: *mut TaskRunner,
        setup_global_tasks: *mut VectorSetupGlobalTask,
        startup_data: *mut StartupData,
        with_inspector: WithInspector,
    ) {
        *(this as *mut V8InspectorClient) = V8InspectorClient::new();
        (*this).base.vptr = rt::table!(INSPECTOR_ISOLATE_DATA_VTABLE);
        (*this).task_runner = task_runner;
        (*this).setup_global_tasks = VectorSetupGlobalTask::new_move(setup_global_tasks);
        (*this).array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::new();
        (*this).isolate = unique_ptr::<Isolate, IsolateDeleter>::new();
        (*this).locker = OptionalLocker::new();
        (*this).inspector = unique_ptr::<V8Inspector, default_delete<V8Inspector>>::new();
        (*this).last_context_group_id = 0;
        MapContextVector::construct(&raw mut (*this).contexts);
        MapModuleU16::construct(&raw mut (*this).modules);
        MapDevToolsSession::construct(&raw mut (*this).sessions);
        (*this).memory_info = Global::<Value>::new();
        (*this).current_time_set = false;
        (*this).current_time = 0.0;
        (*this).log_console_api_message_calls = false;
        (*this).log_max_async_call_stack_depth_changed = false;
        (*this).waiting_for_debugger = false;
        (*this).not_inspectable_private = Global::<Private>::new();
        (*this).resource_name_prefix = Global::<String>::new();
        (*this).additional_console_api = Global::<String>::new();
        rt::object!(params = CreateParams::construct());
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).array_buffer_allocator,
            ArrayBufferAllocator::new_default_allocator(),
        );
        (*params).array_buffer_allocator = (*this).array_buffer_allocator.get();
        (*params).snapshot_blob = startup_data;
        unique_ptr::<Isolate, IsolateDeleter>::reset(&raw mut (*this).isolate, Isolate::make(params));
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate.get()));
        Isolate::set_microtasks_policy((*this).isolate.arrow(), MicrotasksPolicy::Scoped);
        if !matches!(with_inspector, WithInspector::NoInspector) {
            Isolate::add_message_listener(
                (*this).isolate.arrow(),
                Some(Self::message_handler_plain),
                Local::<Value>::new(),
            );
            Isolate::set_promise_reject_callback((*this).isolate.arrow(), Some(Self::promise_reject_handler));
            unique_ptr::<V8Inspector, default_delete<V8Inspector>>::assign_move::<(), (), ()>(
                &raw mut (*this).inspector,
                &mut rt::scoped(V8Inspector::create((*this).isolate.get(), this as *mut V8InspectorClient)).0,
            );
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate.get()));
        PersistentBase::<Private>::reset_with_isolate(
            &raw mut (*this).not_inspectable_private.base,
            (*this).isolate.get(),
            &Private::for_api(
                (*this).isolate.get(),
                String::new_from_utf8_literal_with_type::<15, 15>(
                    (*this).isolate.get(),
                    rt::literal(b"notInspectable\0"),
                    NewStringType::Normal,
                ),
            ),
        );
    }

    pub unsafe fn from_context(context: Local<Context>) -> *mut Self {
        Context::get_aligned_pointer_from_embedder_data(
            Local::<Context>::arrow(&raw const context),
            ISOLATE_DATA_INDEX,
            INSPECTOR_ISOLATE_DATA_TAG,
        ) as *mut Self
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(INSPECTOR_ISOLATE_DATA_VTABLE);
        // Enter the isolate before destructing this InspectorIsolateData, so that
        // destructors that run before the Isolate's destructor still see it as
        // entered. Use a v8::Locker, in case the thread destroying the isolate is
        // not the last one that entered it.
        OptionalLocker::emplace_3::<Isolate>(&raw mut (*this).locker, &mut Self::isolate(this));
        Isolate::enter(Self::isolate(this));
        // Sessions need to be disconnected before the isolate is shutdown.
        let mut begin = MapDevToolsSession::begin_mut(&raw mut (*this).sessions);
        let end = MapDevToolsSession::end_mut(&raw mut (*this).sessions);
        while ne::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession>(begin, end) {
            let pair = __map_iterator::<TreeIteratorDevToolsSession>::deref(&raw const begin)
                as *const pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>;
            DevToolsSession::disconnect(BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::arrow(
                &raw const (*pair).second,
            ));
            __map_iterator::<TreeIteratorDevToolsSession>::inc(&raw mut begin);
        }
        MapDevToolsSession::clear_i32(&raw mut (*this).sessions);
        // We don't care about completing pending per-isolate tasks, just delete
        // them in case they still reference this Isolate.
        notify_isolate_shutdown(V8::get_current_platform(), Self::isolate(this));
        Global::<String>::destroy(&raw mut (*this).additional_console_api);
        Global::<String>::destroy(&raw mut (*this).resource_name_prefix);
        Global::<Private>::destroy(&raw mut (*this).not_inspectable_private);
        Global::<Value>::destroy(&raw mut (*this).memory_info);
        MapDevToolsSession::destroy::<TreeNodeDevToolsSession, ()>(&raw mut (*this).sessions);
        MapModuleU16::destroy_5(&raw mut (*this).modules);
        MapContextVector::destroy_8(&raw mut (*this).contexts);
        unique_ptr::<V8Inspector, default_delete<V8Inspector>>::destroy::<(), (), ()>(&raw mut (*this).inspector);
        OptionalLocker::destroy(&raw mut (*this).locker);
        unique_ptr::<Isolate, IsolateDeleter>::destroy::<(), (), ()>(&raw mut (*this).isolate);
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy::<(), (), ()>(
            &raw mut (*this).array_buffer_allocator,
        );
        VectorSetupGlobalTask::destroy_2(&raw mut (*this).setup_global_tasks);
        V8InspectorClient::destroy(this as *mut V8InspectorClient);
    }

    /// Setting things up.
    pub unsafe fn create_context_group(this: *mut Self) -> i32 {
        (*this).last_context_group_id = (*this).last_context_group_id.wrapping_add(1);
        let context_group_id = (*this).last_context_group_id;
        if !Self::create_context(this, context_group_id, StringView::new()) {
            return -1;
        }
        context_group_id
    }

    pub unsafe fn create_context(this: *mut Self, context_group_id: i32, name: StringView) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate.get()));
        let global_template = ObjectTemplate::make((*this).isolate.get(), Local::<FunctionTemplate>::new());
        let mut it = VectorSetupGlobalTask::begin_mut(&raw mut (*this).setup_global_tasks);
        while !eq_wrap_iter::<unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>>(
            it,
            VectorSetupGlobalTask::end_mut(&raw mut (*this).setup_global_tasks),
        ) {
            SetupGlobalTask::run((*it.deref()).arrow(), (*this).isolate.get(), global_template);
            __wrap_iter::<*mut unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>>::inc(&raw mut it);
        }
        let mut context = Context::make(
            (*this).isolate.get(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if context.base.base.is_empty() {
            return false;
        }
        Context::set_aligned_pointer_in_embedder_data_v2_void(
            Local::<Context>::arrow(&raw const context),
            ISOLATE_DATA_INDEX,
            this as *mut rt::c_void,
            INSPECTOR_ISOLATE_DATA_TAG,
        );
        // Should be 2-byte aligned.
        Context::set_aligned_pointer_in_embedder_data_v2_void(
            Local::<Context>::arrow(&raw const context),
            CONTEXT_GROUP_ID_INDEX,
            context_group_id.wrapping_mul(2) as usize as *mut rt::c_void,
            CONTEXT_GROUP_ID_TAG,
        );
        VectorContextGlobal::emplace_back_7::<*mut Isolate, Local<Context>, Isolate, *mut Local<Context>>(
            MapContextVector::index_copy_context(&raw mut (*this).contexts, &raw const context_group_id),
            &mut (*this).isolate.get(),
            &raw mut context,
        );
        if (*this).inspector.to_bool() {
            Self::fire_context_created(this, context, context_group_id, name);
        }
        true
    }

    pub unsafe fn get_default_context(this: *mut Self, context_group_id: i32) -> Local<Context> {
        PersistentBase::<Context>::get(
            VectorContextGlobal::begin_mut(MapContextVector::index_copy_context(
                &raw mut (*this).contexts,
                &raw const context_group_id,
            ))
            .arrow() as *const PersistentBase<Context>,
            (*this).isolate.get(),
        )
    }

    pub unsafe fn reset_context_group(this: *mut Self, context_group_id: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        V8InspectorImpl::reset_context_group((*this).inspector.arrow() as *mut V8InspectorImpl, context_group_id);
    }

    pub unsafe fn get_context_group_id(this: *mut Self, context: Local<Context>) -> i32 {
        (Context::get_aligned_pointer_from_embedder_data(
            Local::<Context>::arrow(&raw const context),
            CONTEXT_GROUP_ID_INDEX,
            CONTEXT_GROUP_ID_TAG,
        ) as usize as isize
            / 2) as i32
    }

    /// Compiles and instantiates the module, and registers it under |name| so
    /// that it can be resolved as a dependency. |evaluate| is false for modules
    /// that must stay unevaluated, e.g. the target of an `import defer`.
    pub unsafe fn register_module(
        this: *mut Self,
        context: Local<Context>,
        name: *mut vector<u16, allocator<u16>>,
        source: *mut ScriptCompilerSource,
        evaluate: bool,
    ) {
        let mut module = Local::<Module>::new();
        if !MaybeLocal::<Module>::to_local(
            &ScriptCompiler::compile_module(
                Self::isolate(this),
                source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ),
            &raw mut module,
        ) {
            return;
        }
        {
            rt::temp!(t, Global<Module>);
            *t.p() = Global::<Module>::with_isolate((*this).isolate.get(), module);
            let a = t.live();
            Global::<Module>::assign(MapModuleU16::index_copy_module(&raw mut (*this).modules, name), a);
        }
        if !Module::instantiate_module_2(
            Local::<Module>::arrow(&raw const module),
            context,
            Some(Self::module_resolve_callback_plain),
            None,
        )
        .from_maybe(&false)
        {
            MapModuleU16::erase_k_u16(&raw mut (*this).modules, name);
            return;
        }
        if evaluate {
            let mut result = Local::<Value>::new();
            if !MaybeLocal::<Promise>::to_local_2::<Value>(
                &Module::evaluate(Local::<Module>::arrow(&raw const module), context),
                &raw mut result,
            ) {}
        }
    }

    pub unsafe fn module_resolve_callback(
        context: Local<Context>,
        specifier: Local<String>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        // TODO(v8:11189) Consider JSON modules support in the InspectorClient
        let data = Self::from_context(context);
        let _str_ = rt::scoped({
            rt::temp!(t, Utf8Value);
            Utf8Value::construct(t.p(), Self::isolate(data), Local::<Value>::from_local(specifier));
            string::with_s(Utf8Value::deref_mut(t.live()), rt::zeroed!(allocator<i8>))
        });
        let maybe_module: MaybeLocal<Module> = {
            rt::temp!(t, vector<u16, allocator<u16>>);
            to_vector(t.p(), Self::isolate(data), specifier);
            MaybeLocal::<Module>::from_local(PersistentBase::<Module>::get(
                MapModuleU16::index_module(&raw mut (*data).modules, t.live()) as *const PersistentBase<Module>,
                Self::isolate(data),
            ))
        };
        if maybe_module.is_empty() {
            Isolate::throw_error_string(
                Self::isolate(data),
                String::concat(
                    Self::isolate(data),
                    to_v8_string(Self::isolate(data), c"Failed to resolve module: ".as_ptr()),
                    specifier,
                ),
            );
        }
        maybe_module
    }

    /// Working with V8Inspector api.
    pub unsafe fn connect_session(
        this: *mut Self,
        context_group_id: i32,
        state: *const StringView,
        mut channel: shared_ptr<V8InspectorChannel>,
        is_fully_trusted: bool,
        embedder_state: *mut V8EmbedderState,
    ) -> optional<i32> {
        let _channel = rt::guard(&raw mut channel);
        if eq::<i32, VectorContextGlobal, TreeNodeContext>(
            MapContextVector::find_mut_3(&raw mut (*this).contexts, &raw const context_group_id),
            MapContextVector::end_mut(&raw mut (*this).contexts),
        ) {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        let session = DevToolsSession::connect(
            (*this).isolate.get(),
            (*this).inspector.get(),
            context_group_id,
            state,
            if is_fully_trusted { ClientTrustLevel::FullyTrusted } else { ClientTrustLevel::Untrusted },
            if (*this).waiting_for_debugger {
                SessionPauseState::WaitingForDebugger
            } else {
                SessionPauseState::NotWaitingForDebugger
            },
            <shared_ptr<V8InspectorChannel>>::new_move(&raw mut channel),
            &mut rt::scoped(V8EmbedderState::new_move(embedder_state)).0,
        );
        {
            rt::temp!(t, BasicPersistent<DevToolsSession, StrongPersistentPolicy>);
            BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::construct_dev_tools_session(
                t.p(),
                session,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p() }),
            );
            let a = t.live();
            BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::assign_move(
                MapDevToolsSession::index_dev_tools_session(
                    &raw mut (*this).sessions,
                    &mut DevToolsSession::session_id(session),
                ),
                a,
            );
        }
        optional::from_v(DevToolsSession::session_id(session))
    }

    pub unsafe fn disconnect_session(
        ret: *mut vector<u8, allocator<u8>>,
        this: *mut Self,
        session_id: i32,
        context_task_runner: *mut TaskRunner,
    ) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        let it = MapDevToolsSession::find_mut_3(&raw mut (*this).sessions, &raw const session_id);
        if eq::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession>(
            it,
            MapDevToolsSession::end_mut(&raw mut (*this).sessions),
        ) {
            check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
            *ret = vector::<u8, allocator<u8>>::new();
            return;
        }
        V8InspectorSessionImpl::state(
            ret,
            DevToolsSession::v8_session(BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::arrow(
                &raw const (*__map_iterator::<TreeIteratorDevToolsSession>::arrow(&raw const it)).second,
            )) as *mut V8InspectorSessionImpl,
        );
        let _result = rt::guard(ret);
        DevToolsSession::disconnect(BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::arrow(
            &raw const (*__map_iterator::<TreeIteratorDevToolsSession>::arrow(&raw const it)).second,
        ));
        MapDevToolsSession::erase_tree_iterator_value_type___tree_iterator___map_iterator(
            &raw mut (*this).sessions,
            it,
        );
        core::mem::forget(_result);
    }

    pub unsafe fn send_message(this: *mut Self, session_id: i32, message: *const StringView) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        let it = MapDevToolsSession::find_mut_3(&raw mut (*this).sessions, &raw const session_id);
        if ne::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession>(
            it,
            MapDevToolsSession::end_mut(&raw mut (*this).sessions),
        ) {
            V8InspectorSessionImpl::dispatch_protocol_message(
                DevToolsSession::v8_session(BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::arrow(
                    &raw const (*__map_iterator::<TreeIteratorDevToolsSession>::arrow(&raw const it)).second,
                )) as *mut V8InspectorSessionImpl,
                *message,
                StringView::new(),
            );
        }
    }

    pub unsafe fn break_program(
        this: *mut Self,
        context_group_id: i32,
        reason: *const StringView,
        details: *const StringView,
    ) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        {
            rt::object!(vector<i32, allocator<i32>>, range = Self::get_session_ids(this, context_group_id));
            for session_id in rt::values(
                vector::<i32, allocator<i32>>::begin_mut(range).__i,
                vector::<i32, allocator<i32>>::end_mut(range).__i,
            ) {
                let it = MapDevToolsSession::find_mut_3(&raw mut (*this).sessions, &raw const session_id);
                if ne::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession>(
                    it,
                    MapDevToolsSession::end_mut(&raw mut (*this).sessions),
                ) {
                    V8InspectorSessionImpl::break_program(
                        DevToolsSession::v8_session(BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::arrow(
                            &raw const (*__map_iterator::<TreeIteratorDevToolsSession>::arrow(&raw const it)).second,
                        )) as *mut V8InspectorSessionImpl,
                        *reason,
                        *details,
                    );
                }
            }
        }
    }

    pub unsafe fn stop(this: *mut Self, session_id: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        let it = MapDevToolsSession::find_mut_3(&raw mut (*this).sessions, &raw const session_id);
        if ne::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession>(
            it,
            MapDevToolsSession::end_mut(&raw mut (*this).sessions),
        ) {
            V8InspectorSessionImpl::stop(DevToolsSession::v8_session(BasicPersistent::<
                DevToolsSession,
                StrongPersistentPolicy,
            >::arrow(
                &raw const (*__map_iterator::<TreeIteratorDevToolsSession>::arrow(&raw const it)).second,
            )) as *mut V8InspectorSessionImpl);
        }
    }

    pub unsafe fn schedule_pause_on_next_statement(
        this: *mut Self,
        context_group_id: i32,
        reason: *const StringView,
        details: *const StringView,
    ) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        {
            rt::object!(vector<i32, allocator<i32>>, range = Self::get_session_ids(this, context_group_id));
            for session_id in rt::values(
                vector::<i32, allocator<i32>>::begin_mut(range).__i,
                vector::<i32, allocator<i32>>::end_mut(range).__i,
            ) {
                let it = MapDevToolsSession::find_mut_3(&raw mut (*this).sessions, &raw const session_id);
                if ne::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession>(
                    it,
                    MapDevToolsSession::end_mut(&raw mut (*this).sessions),
                ) {
                    V8InspectorSessionImpl::schedule_pause_on_next_statement(
                        DevToolsSession::v8_session(BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::arrow(
                            &raw const (*__map_iterator::<TreeIteratorDevToolsSession>::arrow(&raw const it)).second,
                        )) as *mut V8InspectorSessionImpl,
                        *reason,
                        *details,
                    );
                }
            }
        }
    }

    pub unsafe fn cancel_pause_on_next_statement(this: *mut Self, context_group_id: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        {
            rt::object!(vector<i32, allocator<i32>>, range = Self::get_session_ids(this, context_group_id));
            for session_id in rt::values(
                vector::<i32, allocator<i32>>::begin_mut(range).__i,
                vector::<i32, allocator<i32>>::end_mut(range).__i,
            ) {
                let it = MapDevToolsSession::find_mut_3(&raw mut (*this).sessions, &raw const session_id);
                if ne::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession>(
                    it,
                    MapDevToolsSession::end_mut(&raw mut (*this).sessions),
                ) {
                    V8InspectorSessionImpl::cancel_pause_on_next_statement(DevToolsSession::v8_session(
                        BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::arrow(
                            &raw const (*__map_iterator::<TreeIteratorDevToolsSession>::arrow(&raw const it)).second,
                        ),
                    )
                        as *mut V8InspectorSessionImpl);
                }
            }
        }
    }

    pub unsafe fn async_task_scheduled(
        this: *mut Self,
        name: *const StringView,
        task: *mut rt::c_void,
        recurring: bool,
    ) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        V8InspectorImpl::async_task_scheduled(
            (*this).inspector.arrow() as *mut V8InspectorImpl,
            *name,
            task,
            recurring,
        );
    }

    pub unsafe fn async_task_started(this: *mut Self, task: *mut rt::c_void) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        V8InspectorImpl::async_task_started((*this).inspector.arrow() as *mut V8InspectorImpl, task);
    }

    pub unsafe fn async_task_finished(this: *mut Self, task: *mut rt::c_void) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        V8InspectorImpl::async_task_finished((*this).inspector.arrow() as *mut V8InspectorImpl, task);
    }

    pub unsafe fn store_current_stack_trace(this: *mut Self, description: *const StringView) -> V8StackTraceId {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        V8InspectorImpl::store_current_stack_trace((*this).inspector.arrow() as *mut V8InspectorImpl, *description)
    }

    pub unsafe fn external_async_task_started(this: *mut Self, parent: *const V8StackTraceId) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        V8InspectorImpl::external_async_task_started((*this).inspector.arrow() as *mut V8InspectorImpl, parent);
    }

    pub unsafe fn external_async_task_finished(this: *mut Self, parent: *const V8StackTraceId) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        V8InspectorImpl::external_async_task_finished((*this).inspector.arrow() as *mut V8InspectorImpl, parent);
    }

    pub unsafe fn add_inspected_object(this: *mut Self, session_id: i32, object: Local<Value>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        let it = MapDevToolsSession::find_mut_3(&raw mut (*this).sessions, &raw const session_id);
        if eq::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession>(
            it,
            MapDevToolsSession::end_mut(&raw mut (*this).sessions),
        ) {
            return;
        }
        rt::scoped!(unique_ptr<Inspectable, default_delete<Inspectable>>, inspectable = unique_ptr::<Inspectable, default_delete<Inspectable>>::with_p(rt::new_at(rt::operator_new(size_of::<Inspectable>()) as *mut Inspectable, Inspectable::new((*this).isolate.get(), object))));
        V8InspectorSessionImpl::add_inspected_object(
            DevToolsSession::v8_session(BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::arrow(
                &raw const (*__map_iterator::<TreeIteratorDevToolsSession>::arrow(&raw const it)).second,
            )) as *mut V8InspectorSessionImpl,
            unique_ptr::<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>::from_unique_ptr::<
                unique_ptr<Inspectable, default_delete<Inspectable>>,
                Inspectable,
            >(&raw mut inspectable),
        );
    }

    pub unsafe fn set_max_async_task_stacks_for_test(this: *mut Self, limit: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        set_max_async_task_stacks_for_test((*this).inspector.get(), limit);
    }

    pub unsafe fn dump_async_task_stacks_state_for_test(this: *mut Self) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        dump_async_task_stacks_state_for_test((*this).inspector.get());
    }

    pub unsafe fn handle_message(message: Local<Message>, exception: Local<Value>) -> i32 {
        let isolate = Isolate::get_current();
        let context = Isolate::get_entered_or_microtask_context(isolate);
        if context.base.base.is_empty() {
            return 0;
        }
        let inspector = (*Self::from_context(context)).inspector.get();
        let stack = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
        let mut script_id =
            ScriptOrigin::script_id(&Message::get_script_origin(Local::<Message>::arrow(&raw const message)));
        if !stack.base.base.is_empty() && StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack)) > 0
        {
            let top_script_id = StackFrame::get_script_id(Local::<StackFrame>::arrow(&StackTrace::get_frame(
                Local::<StackTrace>::arrow(&raw const stack),
                isolate,
                0,
            )));
            if top_script_id == script_id {
                script_id = 0;
            }
        }
        let line_number = Message::get_line_number(Local::<Message>::arrow(&raw const message), context).from_maybe(&0);
        let mut column_number: i32 = 0;
        if Message::get_start_column_with_context(Local::<Message>::arrow(&raw const message), context).is_just() {
            column_number = Maybe::<i32>::from_just_move(&mut Message::get_start_column_with_context(
                Local::<Message>::arrow(&raw const message),
                context,
            ))
            .wrapping_add(1);
        }
        let detailed_message = StringView::new();
        rt::object!(vector<u16, allocator<u16>>, message_text_string = to_vector(isolate, Message::get(Local::<Message>::arrow(&raw const message))));
        let message_text = StringView::with_characters_u16(
            vector::<u16, allocator<u16>>::data_mut(message_text_string),
            vector::<u16, allocator<u16>>::size(message_text_string),
        );
        rt::scoped!(vector<u16, allocator<u16>>, url_string = vector::<u16, allocator<u16>>::new());
        if Value::is_string(Local::<Value>::arrow(&ScriptOrigin::resource_name(&Message::get_script_origin(Local::<
            Message,
        >::arrow(
            &raw const message,
        ))))) {
            {
                let mut t = rt::room!(ScriptOrigin);
                rt::temp!(t_2, vector<u16, allocator<u16>>);
                to_vector(
                    t_2.p(),
                    isolate,
                    ScriptOrigin::resource_name({
                        t = Message::get_script_origin(Local::<Message>::arrow(&raw const message));
                        &raw const t
                    })
                    .as_string(),
                );
                vector::<u16, allocator<u16>>::assign_move(&raw mut url_string, t_2.live());
            }
        }
        let url = StringView::with_characters_u16(
            vector::<u16, allocator<u16>>::data_mut(&raw mut url_string),
            vector::<u16, allocator<u16>>::size(&raw const url_string),
        );
        rt::object!(seal_handle_scope = SealHandleScope::construct(isolate));
        V8InspectorImpl::exception_thrown(
            inspector as *mut V8InspectorImpl,
            context,
            message_text,
            exception,
            detailed_message,
            url,
            line_number as u32,
            column_number as u32,
            V8InspectorImpl::create_stack_trace(inspector as *mut V8InspectorImpl, stack),
            script_id,
        ) as i32
    }

    pub unsafe fn message_handler(message: Local<Message>, exception: Local<Value>) {
        Self::handle_message(message, exception);
    }

    pub unsafe fn promise_reject_handler(data: PromiseRejectMessage) {
        let isolate = Isolate::get_current();
        let context = Isolate::get_entered_or_microtask_context(isolate);
        if context.base.base.is_empty() {
            return;
        }
        let promise = PromiseRejectMessage::get_promise(&raw const data);
        let id_private = Private::for_api(
            isolate,
            String::new_from_utf8_literal_with_type::<3, 3>(isolate, rt::literal(b"id\0"), NewStringType::Normal),
        );
        if matches!(
            PromiseRejectMessage::get_event(&raw const data),
            PromiseRejectEvent::PromiseHandlerAddedAfterReject
        ) {
            let mut id = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get_private(Local::<Promise>::arrow(&raw const promise) as *mut Object, context, id_private),
                &raw mut id,
            ) {
                return;
            }
            if !Value::is_int32(Local::<Value>::arrow(&raw const id)) {
                return;
            }
            let inspector = (*Self::from_context(context)).inspector.get();
            rt::object!(seal_handle_scope = SealHandleScope::construct(isolate));
            let reason_str: *const i8 = c"Handler added to rejected promise".as_ptr();
            V8InspectorImpl::exception_revoked(
                inspector as *mut V8InspectorImpl,
                context,
                Int32::value(Local::<Int32>::arrow(&id.as_int32())) as u32,
                StringView::with_characters(reason_str as *const u8, rt::strlen(reason_str)),
            );
            return;
        }
        let exception = PromiseRejectMessage::get_value(&raw const data);
        let exception_id = Self::handle_message(Exception::create_message(isolate, exception), exception);
        if exception_id != 0 && !Isolate::is_execution_terminating(isolate) {
            if Object::set_private(
                Local::<Promise>::arrow(&raw const promise) as *mut Object,
                Isolate::get_current_context(isolate),
                id_private,
                Local::<Value>::from_local_integer(Integer::make(isolate, exception_id)),
            )
            .is_nothing()
            {
                // Handling the |message| above calls back into JavaScript (by reporting
                // it via CDP) in case of `inspector-test`, and can lead to terminating
                // execution on the |isolate|, in which case the API call above will
                // return immediately.
            }
        }
    }

    pub unsafe fn fire_context_created(
        this: *mut Self,
        context: Local<Context>,
        context_group_id: i32,
        name: StringView,
    ) {
        let mut info = V8ContextInfo::new(context, context_group_id, name);
        info.has_memory_on_console = true;
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        V8InspectorImpl::context_created((*this).inspector.arrow() as *mut V8InspectorImpl, &raw const info);
    }

    pub unsafe fn fire_context_destroyed(this: *mut Self, context: Local<Context>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        V8InspectorImpl::context_destroyed((*this).inspector.arrow() as *mut V8InspectorImpl, context);
    }

    pub unsafe fn free_context(this: *mut Self, context: Local<Context>) {
        let context_group_id = Self::get_context_group_id(this, context);
        let it = MapContextVector::find_mut_3(&raw mut (*this).contexts, &raw const context_group_id);
        if eq::<i32, VectorContextGlobal, TreeNodeContext>(it, MapContextVector::end_mut(&raw mut (*this).contexts)) {
            return;
        }
        erase(&raw mut (*MapIteratorContextVector::arrow(&raw const it)).second, &raw const context);
        if VectorContextGlobal::empty(&raw const (*MapIteratorContextVector::arrow(&raw const it)).second) {
            MapContextVector::erase_tree_iterator_i32(&raw mut (*this).contexts, it);
        }
    }

    pub unsafe fn get_session_ids(ret: *mut vector<i32, allocator<i32>>, this: *mut Self, context_group_id: i32) {
        *ret = vector::<i32, allocator<i32>>::new();
        let _result = rt::guard(ret);
        let mut begin = MapDevToolsSession::begin_mut(&raw mut (*this).sessions);
        let end = MapDevToolsSession::end_mut(&raw mut (*this).sessions);
        while ne::<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession>(begin, end) {
            let it = __map_iterator::<TreeIteratorDevToolsSession>::deref(&raw const begin);
            if DevToolsSession::context_group_id(BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::arrow(
                &raw const (*it).second,
            )) == context_group_id
            {
                vector::<i32, allocator<i32>>::push_back_copy(ret, (*it).first);
            }
            __map_iterator::<TreeIteratorDevToolsSession>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    pub unsafe fn is_inspectable_heap_object(this: *mut Self, object: Local<Object>) -> bool {
        let context = Isolate::get_current_context(Self::isolate(this));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        !Object::has_private(
            Local::<Object>::arrow(&raw const object),
            context,
            PersistentBase::<Private>::get(&raw const (*this).not_inspectable_private.base, Self::isolate(this)),
        )
        .from_maybe(&false)
    }

    /// V8InspectorClient implementation.
    pub unsafe fn ensure_default_context_in_group(this: *mut Self, context_group_id: i32) -> Local<Context> {
        Self::get_default_context(this, context_group_id)
    }

    /// Test utilities.
    pub unsafe fn set_current_time_ms(this: *mut Self, time: f64) {
        (*this).current_time = time;
        (*this).current_time_set = true;
    }

    pub unsafe fn current_time_ms(this: *mut Self) -> f64 {
        if (*this).current_time_set {
            return (*this).current_time;
        }
        Platform::current_clock_time_milliseconds_high_resolution(V8::get_current_platform())
    }

    pub unsafe fn set_memory_info(this: *mut Self, memory_info: Local<Value>) {
        PersistentBase::<Value>::reset_with_isolate(
            &raw mut (*this).memory_info.base,
            (*this).isolate.get(),
            &raw const memory_info,
        );
    }

    pub unsafe fn set_log_console_api_message_calls(this: *mut Self, log: bool) {
        (*this).log_console_api_message_calls = log;
    }

    pub unsafe fn set_log_max_async_call_stack_depth_changed(this: *mut Self, log: bool) {
        (*this).log_max_async_call_stack_depth_changed = log;
    }

    pub unsafe fn set_additional_console_api(this: *mut Self, api_script: StringView) {
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        PersistentBase::<String>::reset_with_isolate(
            &raw mut (*this).additional_console_api.base,
            Self::isolate(this),
            &to_v8_string_string_view(Self::isolate(this), &raw const api_script),
        );
    }

    pub unsafe fn memory_info(this: *mut Self, isolate: *mut Isolate, p2: Local<Context>) -> MaybeLocal<Value> {
        if (*this).memory_info.base.base.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(PersistentBase::<Value>::get(&raw const (*this).memory_info.base, isolate))
    }

    pub unsafe fn run_message_loop_on_pause(this: *mut Self, p1: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        // Pumping the message loop below may trigger the execution of a stackless
        // GC. We need to override the embedder stack state, to force scanning the
        // stack, if this happens.
        let heap = isolate::Isolate::heap_mut(TaskRunner::isolate((*this).task_runner) as *mut isolate::Isolate);
        rt::object!(
            scope = EmbedderStackStateScope::construct(
                heap,
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::MayContainHeapPointers
            )
        );
        TaskRunner::run_message_loop((*this).task_runner, true);
    }

    pub unsafe fn run_if_waiting_for_debugger(this: *mut Self, p1: i32) { Self::quit_message_loop_on_pause(this); }

    pub unsafe fn quit_message_loop_on_pause(this: *mut Self) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(Self::isolate(this)));
        TaskRunner::quit_message_loop((*this).task_runner);
    }

    pub unsafe fn install_additional_command_line_api(this: *mut Self, context: Local<Context>, object: Local<Object>) {
        // PoC: mirror Blink's
        // ThreadDebuggerCommonImpl::installAdditionalCommandLineAPI
        // (third_party/blink/renderer/core/inspector/thread_debugger_common_impl.cc),
        // which installs `monitorEvents` / `unmonitorEvents` as own properties on the
        // commandLineAPI object via CreateFunctionPropertyWithData(...,
        // HasSideEffect). The function body is irrelevant; only the side effect type
        // matters for the is_unsafe_command_line_api_fn check in v8-console.cc.
        {
            rt::object!(context_scope = ContextScope::construct(context));
            let noop = InstallAdditionalCommandLineAPIClosure { _empty: 0 };
            let fn_ = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
                context,
                InstallAdditionalCommandLineAPIClosure::to_fn(&raw const noop),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
            ));
            Object::set(
                Local::<Object>::arrow(&raw const object),
                context,
                Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<14, 14>(
                    Self::isolate(this),
                    rt::literal(b"monitorEvents\0"),
                    NewStringType::Normal,
                )),
                Local::<Value>::from_local_function(fn_),
            )
            .check();
            Object::set(
                Local::<Object>::arrow(&raw const object),
                context,
                Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<16, 16>(
                    Self::isolate(this),
                    rt::literal(b"unmonitorEvents\0"),
                    NewStringType::Normal,
                )),
                Local::<Value>::from_local_function(fn_),
            )
            .check();
        }
        if (*this).additional_console_api.base.base.is_empty() {
            return;
        }
        let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(Isolate::get_current(), Self::isolate(this));
        rt::check!(_cmp, v8_fatal, c"v8::Isolate::GetCurrent() == isolate()");
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<21, 21>(
                    Self::isolate(this),
                    rt::literal(b"internal-console-api\0"),
                    NewStringType::Normal
                )),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                PersistentBase::<String>::get(&raw const (*this).additional_console_api.base, Self::isolate(this)),
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let mut script = ScriptCompiler::compile(
            context,
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        );
        check!(
            !Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&raw mut script)), context)
                .is_empty(),
            c"!script.ToLocalChecked()->Run(context).IsEmpty()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstallAdditionalCommandLineAPIClosure {
    pub _empty: u8,
}

impl InstallAdditionalCommandLineAPIClosure {
    #[inline]
    pub unsafe fn __invoke(p1: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), p1); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *const FunctionCallbackInfo<Value>) {}
}

impl InspectorIsolateData {
    pub unsafe fn console_api_message(
        this: *mut Self,
        context_group_id: i32,
        context_id: i32,
        level_: MessageErrorLevel,
        message: *const StringView,
        url: *const StringView,
        line_number: u32,
        column_number: u32,
        stack: *mut V8StackTrace,
    ) {
        if !(*this).log_console_api_message_calls {
            return;
        }
        match level_ {
            Isolate::MESSAGE_LOG => {
                rt::fprintf(*stdout.p(), c"log: ".as_ptr(), rt::va!());
            }
            Isolate::MESSAGE_DEBUG => {
                rt::fprintf(*stdout.p(), c"debug: ".as_ptr(), rt::va!());
            }
            Isolate::MESSAGE_INFO => {
                rt::fprintf(*stdout.p(), c"info: ".as_ptr(), rt::va!());
            }
            Isolate::MESSAGE_ERROR => {
                rt::fprintf(*stdout.p(), c"error: ".as_ptr(), rt::va!());
            }
            Isolate::MESSAGE_WARNING => {
                rt::fprintf(*stdout.p(), c"warning: ".as_ptr(), rt::va!());
            }
            Isolate::MESSAGE_ALL => {}
            _ => {}
        }
        print((*this).isolate.get(), message);
        rt::fprintf(*stdout.p(), c" (".as_ptr(), rt::va!());
        print((*this).isolate.get(), url);
        rt::fprintf(*stdout.p(), c":%d:%d)".as_ptr(), rt::va!(line_number, column_number));
        print(
            (*this).isolate.get(),
            &StringBuffer::string(rt::scoped(V8StackTraceImpl::to_string(stack as *const V8StackTraceImpl)).0.arrow()),
        );
        rt::fprintf(*stdout.p(), c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn max_async_call_stack_depth_changed(this: *mut Self, depth: i32) {
        if !(*this).log_max_async_call_stack_depth_changed {
            return;
        }
        rt::fprintf(*stdout.p(), c"maxAsyncCallStackDepthChanged: %d\n".as_ptr(), rt::va!(depth));
    }

    pub unsafe fn set_resource_name_prefix(this: *mut Self, prefix: Local<String>) {
        PersistentBase::<String>::reset_with_isolate(
            &raw mut (*this).resource_name_prefix.base,
            Self::isolate(this),
            &raw const prefix,
        );
    }

    pub unsafe fn associate_exception_data(
        this: *mut Self,
        exception: Local<Value>,
        key: Local<Name>,
        value: Local<Value>,
    ) -> bool {
        V8InspectorImpl::associate_exception_data(
            (*this).inspector.arrow() as *mut V8InspectorImpl,
            Isolate::get_current_context(Self::isolate(this)),
            exception,
            key,
            value,
        )
    }

    pub unsafe fn wait_for_debugger(this: *mut Self, context_group_id: i32) {
        (*this).waiting_for_debugger = true;
        Self::run_message_loop_on_pause(this, context_group_id);
        (*this).waiting_for_debugger = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBufferImpl {
    pub base: StringBuffer,
    pub data: vector<u16, allocator<u16>>,
}

impl StringBufferImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StringBufferImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(STRING_BUFFER_IMPL_VTABLE);
        vector::<u16, allocator<u16>>::destroy(&raw mut (*this).data);
        StringBuffer::destroy(this as *mut StringBuffer);
    }
}

rt::forward!(StringBufferImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StringBufferImpl {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, string: Local<String>) -> Self {
        let mut this = Self { base: StringBuffer::new(), data: rt::room!(vector<u16, allocator<u16>>) };
        this.base.vptr = rt::table!(STRING_BUFFER_IMPL_VTABLE);
        to_vector(&raw mut this.data, isolate, string);
        this
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> StringView {
        StringView::with_characters_u16(
            vector::<u16, allocator<u16>>::data(&raw const (*this).data),
            vector::<u16, allocator<u16>>::size(&raw const (*this).data),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBufferImplVtable {
    pub destroy: unsafe fn(*mut StringBufferImpl),
    pub delete: unsafe fn(*mut StringBufferImpl),
    pub string: unsafe fn(*const StringBufferImpl) -> StringView,
}

pub static STRING_BUFFER_IMPL_VTABLE: rt::Const<(rt::VTable<StringBufferImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBufferImplVtable {
        destroy: StringBufferImpl::destroy,
        delete: |p0| unsafe {
            StringBufferImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        string: StringBufferImpl::string,
    },
},));

impl InspectorIsolateData {
    pub unsafe fn resource_name_to_url(
        this: *mut Self,
        resource_name: *const StringView,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        if (*this).resource_name_prefix.base.base.is_empty() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let _handle_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let name = to_v8_string_string_view(Self::isolate(this), resource_name);
        let prefix = PersistentBase::<String>::get(&raw const (*this).resource_name_prefix.base, Self::isolate(this));
        let url = String::concat(Self::isolate(this), prefix, name);
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr::<
            unique_ptr<StringBufferImpl, default_delete<StringBufferImpl>>,
            StringBufferImpl,
        >(
            &mut rt::scoped(make_unique::<
                StringBufferImpl,
                unique_ptr<StringBufferImpl, default_delete<StringBufferImpl>>,
            >(StringBufferImpl::new(Self::isolate(this), url)))
            .0,
        )
    }

    pub unsafe fn generate_unique_id(this: *mut Self) -> isize {
        // Keep it not too random for tests.
        *LAST_UNIQUE_ID.p() = (*LAST_UNIQUE_ID.p()).wrapping_add(1);
        *LAST_UNIQUE_ID.p()
    }
}

pub static LAST_UNIQUE_ID: rt::Global<isize> = rt::Global::new(0);
