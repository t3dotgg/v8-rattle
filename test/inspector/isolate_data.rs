// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/isolate-data.cc, test/inspector/isolate-data.h

use std::ptr;
use crate::imports::{fwrite, stdout};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::{Data, FixedArray};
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
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, Private, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Integer, Name, NewStringType, String, Utf8Value};
use crate::include::v8_promise::{PromiseRejectEvent, PromiseRejectMessage};
use crate::include::v8_script::{Module, NoCacheReason, ScriptCompiler, ScriptCompilerSource};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback, StartupData,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{MapContextVector, MapDevToolsSession, MapModuleU16, eq, ne};
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalLocker, optional_2};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::vector::{VectorSetupGlobalTask, erase_2, vector};
use crate::src::base::logging::{check, check_3, check_eq};
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope};
use crate::src::init::v8::V8;
use crate::src::inspector::test_interface::{dump_async_task_stacks_state_for_test, set_max_async_task_stacks_for_test};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::libplatform::default_platform::notify_isolate_shutdown;
use crate::test_::common::copies::lib::source_location::SOURCE_LOCATION_IMPL_VALUE;
use crate::test_::inspector::devtools_session::DevToolsSession;
use crate::test_::inspector::task_runner::TaskRunner;
use crate::test_::inspector::utils::{to_v8_string, to_v8_string_string_view, to_vector};
use rt::{Place as _, Ptr, Text as _};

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
    pub task_runner: Ptr<TaskRunner>,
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

rt::derives!(InspectorIsolateData, base: V8InspectorClient);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupGlobalTask {
    pub vptr: Ptr<rt::Table>,
}

impl SetupGlobalTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SetupGlobalTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn run(&self, isolate: Ptr<Isolate>, global: Local<ObjectTemplate>) {
        ((*self.p().cast::<Ptr<SetupGlobalTaskVtable>>()).run)(self.p().raw(), isolate.raw(), rt::same_bytes(global))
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
    pub unsafe fn call(self, isolate: Ptr<Isolate>) {
        // Exit the isolate after it was entered by ~InspectorIsolateData.
        isolate.exit();
        isolate.dispose();
    }
}

impl SetupGlobalTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(SETUP_GLOBAL_TASK_VTABLE)) } }
}

pub static SETUP_GLOBAL_TASK_VTABLE: rt::Const<(rt::VTable<SetupGlobalTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SetupGlobalTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl InspectorIsolateData {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InspectorIsolateDataVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate.get() }

    #[inline]
    pub unsafe fn task_runner(&self) -> Ptr<TaskRunner> { self.task_runner }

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
        type_info: ptr::null(),
        slots: InspectorIsolateDataVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run_message_loop_on_pause: |p0, p1| unsafe { (*p0).run_message_loop_on_pause(p1) },
            run_message_loop_on_instrumentation_pause: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).run_message_loop_on_instrumentation_pause(p1)
            },
            quit_message_loop_on_pause: |p0| unsafe { (*p0).quit_message_loop_on_pause() },
            run_if_waiting_for_debugger: |p0, p1| unsafe { (*p0).run_if_waiting_for_debugger(p1) },
            mute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).mute_metrics(p1) },
            unmute_metrics: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).unmute_metrics(p1) },
            begin_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).begin_user_gesture() },
            end_user_gesture: |p0| unsafe { Ptr::new(p0 as *mut V8InspectorClient).end_user_gesture() },
            deep_serialize: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).deep_serialize(rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).value_subtype(rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient)
                    .description_for_value_subtype(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe { (*p0).is_inspectable_heap_object(rt::same_bytes(p1)) },
            ensure_default_context_in_group: |p0, p1| unsafe { (*p0).ensure_default_context_in_group(p1) },
            begin_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).begin_ensure_all_contexts_in_group(p1)
            },
            end_ensure_all_contexts_in_group: |p0, p1| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).end_ensure_all_contexts_in_group(p1)
            },
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                (*p0).install_additional_command_line_api(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_api_message(
                    p1,
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    Ptr::new(p7),
                )
            },
            console_api_message_2: |p0, p1, p2, p3, p4, p5, p6, p7, p8| unsafe {
                (*p0).console_api_message(p1, p2, p3, Ptr::new(p4), Ptr::new(p5), p6, p7, Ptr::new(p8))
            },
            memory_info: |p0, p1, p2| unsafe { (*p0).memory_info(Ptr::new(p1), rt::same_bytes(p2)) },
            console_time: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_end: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_end(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp(Ptr::new(p1), rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).console_time_stamp_with_args(
                    Ptr::new(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            console_clear: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).console_clear(p1) },
            current_time_ms: |p0| unsafe { (*p0).current_time_ms() },
            start_repeating_timer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).start_repeating_timer(p1, p2, Ptr::new(p3))
            },
            cancel_timer: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).cancel_timer(Ptr::new(p1)) },
            can_execute_scripts: |p0, p1| unsafe { Ptr::new(p0 as *mut V8InspectorClient).can_execute_scripts(p1) },
            max_async_call_stack_depth_changed: |p0, p1| unsafe { (*p0).max_async_call_stack_depth_changed(p1) },
            resource_name_to_url: |p0, p1| unsafe { (*p0).resource_name_to_url(Ptr::new(p1)) },
            generate_unique_id: |p0| unsafe { (*p0).generate_unique_id() },
            dispatch_error: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut V8InspectorClient).dispatch_error(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

pub const INSPECTOR_ISOLATE_DATA_TAG: u16 = 1;

pub const CONTEXT_GROUP_ID_TAG: u16 = 2;

pub const ISOLATE_DATA_INDEX: i32 = 2;

pub const CONTEXT_GROUP_ID_INDEX: i32 = 3;

pub unsafe fn print(isolate: Ptr<Isolate>, string: Ptr<StringView>) {
    let v8_string = to_v8_string_string_view(isolate, string);
    rt::object!(utf8_string = Utf8Value::construct(isolate, Local::from_local(v8_string)));
    fwrite(
        (*utf8_string).deref_mut().raw() as *const rt::c_void,
        size_of::<i8>(),
        utf8_string.length(),
        (*stdout.p()).raw(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Inspectable {
    pub base: V8InspectorSessionInspectable,
    pub object: Global<Value>,
}

rt::derives!(Inspectable, base: V8InspectorSessionInspectable);

impl Inspectable {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, object: Local<Value>) -> Self {
        let mut this =
            Self { base: V8InspectorSessionInspectable::new(), object: Global::with_isolate(isolate, object) };
        this.vptr = Ptr::new(rt::table!(INSPECTABLE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InspectableVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INSPECTABLE_VTABLE));
        self.object.destroy();
        V8InspectorSessionInspectable::destroy(self);
    }

    #[inline]
    pub unsafe fn get(&self, context: Local<Context>) -> Local<Value> { self.object.get(Isolate::get_current()) }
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
    type_info: ptr::null(),
    slots: InspectableVtable {
        get: |p0, p1| unsafe { (*p0).get(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl InspectorIsolateData {
    pub unsafe fn construct(
        &self,
        task_runner: Ptr<TaskRunner>,
        setup_global_tasks: Ptr<VectorSetupGlobalTask>,
        startup_data: Ptr<StartupData>,
        with_inspector: WithInspector,
    ) {
        *self.p().cast::<V8InspectorClient>().m() = V8InspectorClient::new();
        self.m().vptr = Ptr::new(rt::table!(INSPECTOR_ISOLATE_DATA_VTABLE));
        self.m().task_runner = task_runner;
        self.m().setup_global_tasks = VectorSetupGlobalTask::new_move(setup_global_tasks);
        self.m().array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::new();
        self.m().isolate = unique_ptr::<Isolate, IsolateDeleter>::new();
        self.m().locker = OptionalLocker::new();
        self.m().inspector = unique_ptr::<V8Inspector, default_delete<V8Inspector>>::new();
        self.m().last_context_group_id = 0;
        self.contexts.construct();
        self.modules.construct();
        self.sessions.construct();
        self.m().memory_info = Global::<Value>::new();
        self.m().current_time_set = false;
        self.m().current_time = 0.0;
        self.m().log_console_api_message_calls = false;
        self.m().log_max_async_call_stack_depth_changed = false;
        self.m().waiting_for_debugger = false;
        self.m().not_inspectable_private = Global::<Private>::new();
        self.m().resource_name_prefix = Global::<String>::new();
        self.m().additional_console_api = Global::<String>::new();
        rt::object!(params = CreateParams::construct());
        self.array_buffer_allocator.reset::<(), (), (), ()>(ArrayBufferAllocator::new_default_allocator());
        params.m().array_buffer_allocator = self.array_buffer_allocator.get();
        params.m().snapshot_blob = startup_data;
        self.isolate.reset(Isolate::make(params));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate.get()));
        self.isolate.set_microtasks_policy(MicrotasksPolicy::Scoped);
        if !matches!(with_inspector, WithInspector::NoInspector) {
            self.isolate.add_message_listener(Some(Self::message_handler_plain), Local::new());
            self.isolate.set_promise_reject_callback(Some(Self::promise_reject_handler));
            self.inspector.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(V8Inspector::create(self.isolate.get(), self.p().cast())).0,
            ));
        }
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate.get()));
        self.not_inspectable_private.reset_with_isolate(
            self.isolate.get(),
            Ptr::to(&mut Private::for_api(
                self.isolate.get(),
                String::new_from_utf8_literal_with_type::<15, 15>(
                    self.isolate.get(),
                    Ptr::new(rt::literal(b"notInspectable\0")),
                    NewStringType::Normal,
                ),
            )),
        );
    }

    pub unsafe fn from_context(context: Local<Context>) -> Ptr<Self> {
        context.get_aligned_pointer_from_embedder_data(ISOLATE_DATA_INDEX, INSPECTOR_ISOLATE_DATA_TAG).cast()
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INSPECTOR_ISOLATE_DATA_VTABLE));
        // Enter the isolate before destructing this InspectorIsolateData, so that
        // destructors that run before the Isolate's destructor still see it as
        // entered. Use a v8::Locker, in case the thread destroying the isolate is
        // not the last one that entered it.
        self.locker.emplace_with_arg_2::<Ptr<Isolate>, Ptr<Isolate>>(Ptr::to(&mut self.isolate()));
        self.isolate().enter();
        // Sessions need to be disconnected before the isolate is shutdown.
        let begin = self.sessions.begin_mut();
        let end = self.sessions.end_mut();
        while ne(begin, end) {
            let pair = begin.deref();
            pair.second.disconnect();
            begin.inc();
        }
        self.sessions.clear();
        // We don't care about completing pending per-isolate tasks, just delete
        // them in case they still reference this Isolate.
        notify_isolate_shutdown(V8::get_current_platform(), self.isolate());
        self.additional_console_api.destroy();
        self.resource_name_prefix.destroy();
        self.not_inspectable_private.destroy();
        self.memory_info.destroy();
        self.sessions.destroy();
        self.modules.destroy();
        self.contexts.destroy();
        self.inspector.destroy::<(), (), (), ()>();
        self.locker.destroy();
        self.isolate.destroy::<(), (), (), ()>();
        self.array_buffer_allocator.destroy::<(), (), (), ()>();
        self.setup_global_tasks.destroy_2();
        V8InspectorClient::destroy(self);
    }

    /// Setting things up.
    pub unsafe fn create_context_group(&self) -> i32 {
        self.m().last_context_group_id = self.last_context_group_id.wrapping_add(1);
        let context_group_id = self.last_context_group_id;
        if !self.create_context(context_group_id, StringView::new()) {
            // DCHECK(isolate->is_execution_terminating());
            return -1;
        }
        context_group_id
    }

    pub unsafe fn create_context(&self, context_group_id: i32, name: StringView) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate.get()));
        let global_template = ObjectTemplate::make(self.isolate.get(), Local::new());
        let it = self.setup_global_tasks.begin_mut();
        while !eq_wrap_iter(it, self.setup_global_tasks.end_mut()) {
            it.deref().run(self.isolate.get(), global_template);
            it.inc();
        }
        let mut context = Context::make(
            self.isolate.get(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        if context.base.is_empty() {
            return false;
        }
        context.set_aligned_pointer_in_embedder_data_v2_void(
            ISOLATE_DATA_INDEX,
            self.p().cast(),
            INSPECTOR_ISOLATE_DATA_TAG,
        );
        // Should be 2-byte aligned.
        context.set_aligned_pointer_in_embedder_data_v2_void(
            CONTEXT_GROUP_ID_INDEX,
            Ptr::new(context_group_id.wrapping_mul(2) as usize as *mut rt::c_void),
            CONTEXT_GROUP_ID_TAG,
        );
        self.contexts
            .index_copy(context_group_id.p())
            .emplace_back_with_2_args_2(Ptr::to(&mut self.isolate.get()), context.p());
        if self.inspector.to_bool() {
            self.fire_context_created(context, context_group_id, name);
        }
        true
    }

    pub unsafe fn get_default_context(&self, context_group_id: i32) -> Local<Context> {
        self.contexts.index_copy(context_group_id.p()).begin_mut().get(self.isolate.get())
    }

    pub unsafe fn reset_context_group(&self, context_group_id: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.inspector.arrow().cast::<V8InspectorImpl>().reset_context_group(context_group_id);
    }

    pub unsafe fn get_context_group_id(&self, context: Local<Context>) -> i32 {
        (context.get_aligned_pointer_from_embedder_data(CONTEXT_GROUP_ID_INDEX, CONTEXT_GROUP_ID_TAG).raw() as usize
            as isize
            / 2) as i32
    }

    /// Compiles and instantiates the module, and registers it under |name| so
    /// that it can be resolved as a dependency. |evaluate| is false for modules
    /// that must stay unevaluated, e.g. the target of an `import defer`.
    pub unsafe fn register_module(
        &self,
        context: Local<Context>,
        name: Ptr<vector<u16, allocator<u16>>>,
        source: Ptr<ScriptCompilerSource>,
        evaluate: bool,
    ) {
        let mut module = Local::<Module>::new();
        if !ScriptCompiler::compile_module(
            self.isolate(),
            source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        )
        .to_local(module.p())
        {
            return;
        }
        {
            rt::scoped!(Global<Module>, t = Global::with_isolate(self.isolate.get(), module));
            self.modules.index_copy_u16(name).assign(t.p());
        }
        if !module
            .instantiate_module_2(context, Some(Self::module_resolve_callback_plain), None)
            .from_maybe(Ptr::to(&mut false))
        {
            self.modules.erase_value_2(name);
            return;
        }
        if evaluate {
            let mut result = Local::<Value>::new();
            if !module.evaluate(context).to_local_2(result.p()) {}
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
            rt::object!(t = Utf8Value::construct(data.isolate(), Local::from_local(specifier)));
            string::with_value((*t).deref_mut(), rt::zeroed!(allocator<i8>))
        });
        let maybe_module: MaybeLocal<Module> = {
            rt::object!(vector<u16, allocator<u16>>, t = to_vector(data.isolate(), specifier));
            MaybeLocal::from_local(data.modules.index_2(t).get(data.isolate()))
        };
        if maybe_module.is_empty() {
            data.isolate().throw_error_string(String::concat(
                data.isolate(),
                to_v8_string(data.isolate(), c"Failed to resolve module: ".p()),
                specifier,
            ));
        }
        maybe_module
    }

    /// Working with V8Inspector api.
    pub unsafe fn connect_session(
        &self,
        context_group_id: i32,
        state: Ptr<StringView>,
        mut channel: shared_ptr<V8InspectorChannel>,
        is_fully_trusted: bool,
        embedder_state: Ptr<V8EmbedderState>,
    ) -> optional_2<i32> {
        let _channel = rt::guard(channel.p());
        if eq(self.contexts.find_mut(context_group_id.p()), self.contexts.end_mut()) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let session = DevToolsSession::connect(
            self.isolate.get(),
            self.inspector.get(),
            context_group_id,
            state,
            if is_fully_trusted { ClientTrustLevel::FullyTrusted } else { ClientTrustLevel::Untrusted },
            if self.waiting_for_debugger {
                SessionPauseState::WaitingForDebugger
            } else {
                SessionPauseState::NotWaitingForDebugger
            },
            shared_ptr::new_move(channel.p()),
            Ptr::to(&mut rt::scoped(V8EmbedderState::new_move(embedder_state)).0),
        );
        {
            rt::object!(
                t = BasicPersistent::<DevToolsSession, StrongPersistentPolicy>::construct_dev_tools_session(
                    session,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() })
                )
            );
            self.sessions.index_2(Ptr::to(&mut session.session_id())).assign_move(t);
        }
        optional_2::from_value(session.session_id())
    }

    pub unsafe fn disconnect_session(
        &self,
        ret: Ptr<vector<u8, allocator<u8>>>,
        session_id: i32,
        context_task_runner: Ptr<TaskRunner>,
    ) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        let it = self.sessions.find_mut(session_id.p());
        if eq(it, self.sessions.end_mut()) {
            check_3!(V8_FLAGS.fuzzing, c"v8_flags.fuzzing");
            *ret.m() = vector::new();
            return;
        }
        it.second.v8_session().cast::<V8InspectorSessionImpl>().state(ret);
        let _result = rt::guard(ret);
        it.second.disconnect();
        self.sessions.erase_tree_iterator(it);
        core::mem::forget(_result);
    }

    pub unsafe fn send_message(&self, session_id: i32, message: Ptr<StringView>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        let it = self.sessions.find_mut(session_id.p());
        if ne(it, self.sessions.end_mut()) {
            it.second
                .v8_session()
                .cast::<V8InspectorSessionImpl>()
                .dispatch_protocol_message(*message, StringView::new());
        }
    }

    pub unsafe fn break_program(&self, context_group_id: i32, reason: Ptr<StringView>, details: Ptr<StringView>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        rt::object!(vector<i32, allocator<i32>>, range = self.get_session_ids(context_group_id));
        for session_id in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            let it = self.sessions.find_mut(session_id.p());
            if ne(it, self.sessions.end_mut()) {
                it.second.v8_session().cast::<V8InspectorSessionImpl>().break_program(*reason, *details);
            }
        }
    }

    pub unsafe fn stop(&self, session_id: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        let it = self.sessions.find_mut(session_id.p());
        if ne(it, self.sessions.end_mut()) {
            it.second.v8_session().cast::<V8InspectorSessionImpl>().stop();
        }
    }

    pub unsafe fn schedule_pause_on_next_statement(
        &self,
        context_group_id: i32,
        reason: Ptr<StringView>,
        details: Ptr<StringView>,
    ) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        rt::object!(vector<i32, allocator<i32>>, range = self.get_session_ids(context_group_id));
        for session_id in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            let it = self.sessions.find_mut(session_id.p());
            if ne(it, self.sessions.end_mut()) {
                it.second
                    .v8_session()
                    .cast::<V8InspectorSessionImpl>()
                    .schedule_pause_on_next_statement(*reason, *details);
            }
        }
    }

    pub unsafe fn cancel_pause_on_next_statement(&self, context_group_id: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        rt::object!(vector<i32, allocator<i32>>, range = self.get_session_ids(context_group_id));
        for session_id in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            let it = self.sessions.find_mut(session_id.p());
            if ne(it, self.sessions.end_mut()) {
                it.second.v8_session().cast::<V8InspectorSessionImpl>().cancel_pause_on_next_statement();
            }
        }
    }

    pub unsafe fn async_task_scheduled(&self, name: Ptr<StringView>, task: Ptr<rt::c_void>, recurring: bool) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.inspector.arrow().cast::<V8InspectorImpl>().async_task_scheduled(*name, task, recurring);
    }

    pub unsafe fn async_task_started(&self, task: Ptr<rt::c_void>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.inspector.arrow().cast::<V8InspectorImpl>().async_task_started(task);
    }

    pub unsafe fn async_task_finished(&self, task: Ptr<rt::c_void>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.inspector.arrow().cast::<V8InspectorImpl>().async_task_finished(task);
    }

    pub unsafe fn store_current_stack_trace(&self, description: Ptr<StringView>) -> V8StackTraceId {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.inspector.arrow().cast::<V8InspectorImpl>().store_current_stack_trace(*description)
    }

    pub unsafe fn external_async_task_started(&self, parent: Ptr<V8StackTraceId>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.inspector.arrow().cast::<V8InspectorImpl>().external_async_task_started(parent);
    }

    pub unsafe fn external_async_task_finished(&self, parent: Ptr<V8StackTraceId>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.inspector.arrow().cast::<V8InspectorImpl>().external_async_task_finished(parent);
    }

    pub unsafe fn add_inspected_object(&self, session_id: i32, object: Local<Value>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        let it = self.sessions.find_mut(session_id.p());
        if eq(it, self.sessions.end_mut()) {
            return;
        }
        rt::scoped!(unique_ptr<Inspectable, default_delete<Inspectable>>, inspectable = unique_ptr::<Inspectable, default_delete<Inspectable>>::with_ptr(rt::new_at(rt::operator_new(size_of::<Inspectable>()).cast::<Inspectable>(), Inspectable::new(self.isolate.get(), object))));
        it.second.v8_session().cast::<V8InspectorSessionImpl>().add_inspected_object(unique_ptr::<
            V8InspectorSessionInspectable,
            default_delete<V8InspectorSessionInspectable>,
        >::from_unique_ptr(
            inspectable.p()
        ));
    }

    pub unsafe fn set_max_async_task_stacks_for_test(&self, limit: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        set_max_async_task_stacks_for_test(self.inspector.get(), limit);
    }

    pub unsafe fn dump_async_task_stacks_state_for_test(&self) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        dump_async_task_stacks_state_for_test(self.inspector.get());
    }

    pub unsafe fn handle_message(message: Local<Message>, exception: Local<Value>) -> i32 {
        let isolate = Isolate::get_current();
        let context = isolate.get_entered_or_microtask_context();
        if context.base.is_empty() {
            return 0;
        }
        let inspector = Self::from_context(context).inspector.get();
        let stack = message.get_stack_trace();
        let mut script_id = message.get_script_origin().script_id();
        if !stack.base.is_empty() && stack.get_frame_count() > 0 {
            let top_script_id = stack.get_frame(isolate, 0).get_script_id();
            if top_script_id == script_id {
                script_id = 0;
            }
        }
        let line_number = message.get_line_number(context).from_maybe(Ptr::to(&mut 0));
        let mut column_number: i32 = 0;
        if message.get_start_column_with_context(context).is_just() {
            column_number =
                Ptr::to(&mut message.get_start_column_with_context(context)).from_just_move().wrapping_add(1);
        }
        let detailed_message = StringView::new();
        rt::object!(vector<u16, allocator<u16>>, message_text_string = to_vector(isolate, message.get()));
        let message_text = StringView::with_characters_u16(message_text_string.data_mut(), message_text_string.size());
        rt::scoped!(vector<u16, allocator<u16>>, url_string = vector::<u16, allocator<u16>>::new());
        if message.get_script_origin().resource_name().is_string() {
            rt::object!(vector<u16, allocator<u16>>, t = to_vector(isolate, message.get_script_origin().resource_name().as_string()));
            url_string.assign_move(t);
        }
        let url = StringView::with_characters_u16(url_string.data_mut(), url_string.size());
        rt::object!(seal_handle_scope = SealHandleScope::construct(isolate));
        inspector.cast::<V8InspectorImpl>().exception_thrown(
            context,
            message_text,
            exception,
            detailed_message,
            url,
            line_number as u32,
            column_number as u32,
            inspector.cast::<V8InspectorImpl>().create_stack_trace(stack),
            script_id,
        ) as i32
    }

    pub unsafe fn message_handler(message: Local<Message>, exception: Local<Value>) {
        Self::handle_message(message, exception);
    }

    pub unsafe fn promise_reject_handler(data: PromiseRejectMessage) {
        let isolate = Isolate::get_current();
        let context = isolate.get_entered_or_microtask_context();
        if context.base.is_empty() {
            return;
        }
        let promise = data.get_promise();
        let id_private = Private::for_api(
            isolate,
            String::new_from_utf8_literal_with_type::<3, 3>(
                isolate,
                Ptr::new(rt::literal(b"id\0")),
                NewStringType::Normal,
            ),
        );
        if matches!(data.get_event(), PromiseRejectEvent::PromiseHandlerAddedAfterReject) {
            let mut id = Local::<Value>::new();
            if !promise.get_private(context, id_private).to_local(id.p()) {
                return;
            }
            if !id.is_int32() {
                return;
            }
            let inspector = Self::from_context(context).inspector.get();
            rt::object!(seal_handle_scope = SealHandleScope::construct(isolate));
            let reason_str = c"Handler added to rejected promise".p();
            inspector.cast::<V8InspectorImpl>().exception_revoked(
                context,
                id.as_int32().value() as u32,
                StringView::with_characters(reason_str.cast(), rt::strlen(reason_str)),
            );
            return;
        }
        let exception = data.get_value();
        let exception_id = Self::handle_message(Exception::create_message(isolate, exception), exception);
        if exception_id != 0 && !isolate.is_execution_terminating() {
            if promise
                .set_private(
                    isolate.get_current_context(),
                    id_private,
                    Local::from_local_integer(Integer::make(isolate, exception_id)),
                )
                .is_nothing()
            {
                // Handling the |message| above calls back into JavaScript (by reporting
                // it via CDP) in case of `inspector-test`, and can lead to terminating
                // execution on the |isolate|, in which case the API call above will
                // return immediately.
                rt::dcheck!(isolate.is_execution_terminating());
            }
        }
    }

    pub unsafe fn fire_context_created(&self, context: Local<Context>, context_group_id: i32, name: StringView) {
        let mut info = V8ContextInfo::new(context, context_group_id, name);
        info.has_memory_on_console = true;
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.inspector.arrow().cast::<V8InspectorImpl>().context_created(info.p());
    }

    pub unsafe fn fire_context_destroyed(&self, context: Local<Context>) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.inspector.arrow().cast::<V8InspectorImpl>().context_destroyed(context);
    }

    pub unsafe fn free_context(&self, context: Local<Context>) {
        let context_group_id = self.get_context_group_id(context);
        let it = self.contexts.find_mut(context_group_id.p());
        if eq(it, self.contexts.end_mut()) {
            return;
        }
        erase_2::<Global<Context>, Local<Context>>(it.arrow().second.p(), context.p());
        if it.arrow().second.empty() {
            self.contexts.erase_tree_iterator(it);
        }
    }

    pub unsafe fn get_session_ids(&self, ret: Ptr<vector<i32, allocator<i32>>>, context_group_id: i32) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = self.sessions.begin_mut();
        let end = self.sessions.end_mut();
        while ne(begin, end) {
            let it = begin.deref();
            if it.second.context_group_id() == context_group_id {
                ret.push_back_copy(it.first);
            }
            begin.inc();
        }
        core::mem::forget(_result);
    }

    pub unsafe fn is_inspectable_heap_object(&self, object: Local<Object>) -> bool {
        let context = self.isolate().get_current_context();
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        !object.has_private(context, self.not_inspectable_private.get(self.isolate())).from_maybe(Ptr::to(&mut false))
    }

    /// V8InspectorClient implementation.
    pub unsafe fn ensure_default_context_in_group(&self, context_group_id: i32) -> Local<Context> {
        self.get_default_context(context_group_id)
    }

    /// Test utilities.
    pub unsafe fn set_current_time_ms(&self, time: f64) {
        self.m().current_time = time;
        self.m().current_time_set = true;
    }

    pub unsafe fn current_time_ms(&self) -> f64 {
        if self.current_time_set {
            return self.current_time;
        }
        V8::get_current_platform().current_clock_time_milliseconds_high_resolution()
    }

    pub unsafe fn set_memory_info(&self, memory_info: Local<Value>) {
        self.memory_info.reset_with_isolate(self.isolate.get(), memory_info.p());
    }

    pub unsafe fn set_log_console_api_message_calls(&self, log: bool) { self.m().log_console_api_message_calls = log; }

    pub unsafe fn set_log_max_async_call_stack_depth_changed(&self, log: bool) {
        self.m().log_max_async_call_stack_depth_changed = log;
    }

    pub unsafe fn set_additional_console_api(&self, api_script: StringView) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        self.additional_console_api
            .reset_with_isolate(self.isolate(), Ptr::to(&mut to_v8_string_string_view(self.isolate(), api_script.p())));
    }

    pub unsafe fn memory_info(&self, isolate: Ptr<Isolate>, p2: Local<Context>) -> MaybeLocal<Value> {
        if self.memory_info.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(self.memory_info.get(isolate))
    }

    pub unsafe fn run_message_loop_on_pause(&self, p1: i32) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        // Pumping the message loop below may trigger the execution of a stackless
        // GC. We need to override the embedder stack state, to force scanning the
        // stack, if this happens.
        let heap = self.task_runner.isolate().cast::<isolate::Isolate>().heap_mut();
        rt::object!(
            scope = EmbedderStackStateScope::construct(
                heap,
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::MayContainHeapPointers
            )
        );
        self.task_runner.run_message_loop(true);
    }

    pub unsafe fn run_if_waiting_for_debugger(&self, p1: i32) { self.quit_message_loop_on_pause(); }

    pub unsafe fn quit_message_loop_on_pause(&self) {
        rt::object!(seal_handle_scope = SealHandleScope::construct(self.isolate()));
        self.task_runner.quit_message_loop();
    }

    pub unsafe fn install_additional_command_line_api(&self, context: Local<Context>, object: Local<Object>) {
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
            let fn_ = Ptr::to(&mut Function::make(
                context,
                noop.to_fn(),
                Local::<Data>::from_local_value(Local::new()),
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
            ))
            .to_local_checked();
            object
                .set(
                    context,
                    Local::from_local(String::new_from_utf8_literal_with_type::<14, 14>(
                        self.isolate(),
                        Ptr::new(rt::literal(b"monitorEvents\0")),
                        NewStringType::Normal,
                    )),
                    Local::from_local_function(fn_),
                )
                .check();
            object
                .set(
                    context,
                    Local::from_local(String::new_from_utf8_literal_with_type::<16, 16>(
                        self.isolate(),
                        Ptr::new(rt::literal(b"unmonitorEvents\0")),
                        NewStringType::Normal,
                    )),
                    Local::from_local_function(fn_),
                )
                .check();
        }
        if self.additional_console_api.is_empty() {
            return;
        }
        check_eq!(Isolate::get_current(), self.isolate(), c"v8::Isolate::GetCurrent() == isolate()");
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(String::new_from_utf8_literal_with_type::<21, 21>(
                    self.isolate(),
                    Ptr::new(rt::literal(b"internal-console-api\0")),
                    NewStringType::Normal
                )),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                self.additional_console_api.get(self.isolate()),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = ScriptCompiler::compile(
            context,
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        );
        check!(!script.to_local_checked().run(context).is_empty(), c"!script.ToLocalChecked()->Run(context).IsEmpty()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstallAdditionalCommandLineAPIClosure {
    pub _empty: u8,
}

impl InstallAdditionalCommandLineAPIClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Ptr<FunctionCallbackInfo<Value>>) { rt::zeroed!(Self).call(p1); }

    pub unsafe fn __invoke_plain(p0: *const FunctionCallbackInfo<Value>) { Self::__invoke(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, p1: Ptr<FunctionCallbackInfo<Value>>) {}
}

impl InspectorIsolateData {
    pub unsafe fn console_api_message(
        &self,
        context_group_id: i32,
        context_id: i32,
        level_: MessageErrorLevel,
        message: Ptr<StringView>,
        url: Ptr<StringView>,
        line_number: u32,
        column_number: u32,
        stack: Ptr<V8StackTrace>,
    ) {
        if !self.log_console_api_message_calls {
            return;
        }
        match level_ {
            Isolate::MESSAGE_LOG => {
                rt::fprintf(*stdout.p(), c"log: ".p(), rt::va!());
            }
            Isolate::MESSAGE_DEBUG => {
                rt::fprintf(*stdout.p(), c"debug: ".p(), rt::va!());
            }
            Isolate::MESSAGE_INFO => {
                rt::fprintf(*stdout.p(), c"info: ".p(), rt::va!());
            }
            Isolate::MESSAGE_ERROR => {
                rt::fprintf(*stdout.p(), c"error: ".p(), rt::va!());
            }
            Isolate::MESSAGE_WARNING => {
                rt::fprintf(*stdout.p(), c"warning: ".p(), rt::va!());
            }
            Isolate::MESSAGE_ALL => {}
            _ => {}
        }
        print(self.isolate.get(), message);
        rt::fprintf(*stdout.p(), c" (".p(), rt::va!());
        print(self.isolate.get(), url);
        rt::fprintf(*stdout.p(), c":%d:%d)".p(), rt::va!(line_number, column_number));
        print(self.isolate.get(), Ptr::to(&mut rt::scoped(stack.cast::<V8StackTraceImpl>().to_string()).0.string()));
        rt::fprintf(*stdout.p(), c"\n".p(), rt::va!());
    }

    pub unsafe fn max_async_call_stack_depth_changed(&self, depth: i32) {
        if !self.log_max_async_call_stack_depth_changed {
            return;
        }
        rt::fprintf(*stdout.p(), c"maxAsyncCallStackDepthChanged: %d\n".p(), rt::va!(depth));
    }

    pub unsafe fn set_resource_name_prefix(&self, prefix: Local<String>) {
        self.resource_name_prefix.reset_with_isolate(self.isolate(), prefix.p());
    }

    pub unsafe fn associate_exception_data(
        &self,
        exception: Local<Value>,
        key: Local<Name>,
        value: Local<Value>,
    ) -> bool {
        self.inspector.arrow().cast::<V8InspectorImpl>().associate_exception_data(
            self.isolate().get_current_context(),
            exception,
            key,
            value,
        )
    }

    pub unsafe fn wait_for_debugger(&self, context_group_id: i32) {
        rt::dcheck!(!self.waiting_for_debugger);
        self.m().waiting_for_debugger = true;
        self.run_message_loop_on_pause(context_group_id);
        self.m().waiting_for_debugger = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBufferImpl {
    pub base: StringBuffer,
    pub data: vector<u16, allocator<u16>>,
}

rt::derives!(StringBufferImpl, base: StringBuffer);

impl StringBufferImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StringBufferImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_BUFFER_IMPL_VTABLE));
        self.data.destroy();
        StringBuffer::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, string: Local<String>) -> Self {
        let mut this = Self { base: StringBuffer::new(), data: rt::room!(vector<u16, allocator<u16>>) };
        this.vptr = Ptr::new(rt::table!(STRING_BUFFER_IMPL_VTABLE));
        to_vector(this.data.p(), isolate, string);
        this
    }

    #[inline]
    pub unsafe fn string(&self) -> StringView { StringView::with_characters_u16(self.data.data(), self.data.size()) }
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
    type_info: ptr::null(),
    slots: StringBufferImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        string: |p0| unsafe { (*p0).string() },
    },
},));

impl InspectorIsolateData {
    pub unsafe fn resource_name_to_url(
        &self,
        resource_name: Ptr<StringView>,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        if self.resource_name_prefix.is_empty() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let name = to_v8_string_string_view(self.isolate(), resource_name);
        let prefix = self.resource_name_prefix.get(self.isolate());
        let url = String::concat(self.isolate(), prefix, name);
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<StringBufferImpl, default_delete<StringBufferImpl>>>(
                StringBufferImpl::new(self.isolate(), url),
            ))
            .0,
        ))
    }

    pub unsafe fn generate_unique_id(&self) -> isize {
        // Keep it not too random for tests.
        *LAST_UNIQUE_ID.p().m() = (*LAST_UNIQUE_ID.p()).wrapping_add(1);
        *LAST_UNIQUE_ID.p()
    }
}

pub static LAST_UNIQUE_ID: rt::Global<isize> = rt::Global::new(0);
