// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/tasks.cc, test/inspector/tasks.h

use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::{New, StringView};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, Number, String};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
    UniquePtrAsyncTask, UniquePtrDispatchResponseTask, UniquePtrExecuteStringTask, UniquePtrSetTimeoutTask_2,
    UniquePtrSyncTask, UniquePtrTaskRunnerTask, UniquePtrTaskWrapper, make_unique, make_unique_with_args_2,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorU16Allocator;
use crate::src::base::macros::{Use, use_2};
use crate::src::base::platform::semaphore::Semaphore;
use crate::test_::common::copies::lib::memory::{
    make_unique_isolate_execute_string_task_isolate, make_unique_sync_task, make_unique_task_wrapper,
};
use crate::test_::inspector::isolate_data::{InspectorIsolateData, SetupGlobalTask};
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunnerTask, TaskRunnerTaskVtable};
use crate::test_::inspector::utils::{to_v8_string, to_v8_string_string, to_v8_string_u16, to_vector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SendMessageToBackendTask {
    pub base: TaskRunnerTask,
    pub session_id: i32,
    pub message: VectorU16Allocator,
}

impl SendMessageToBackendTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SEND_MESSAGE_TO_BACKEND_TASK_VTABLE.0.0.slots as *const rt::Table;
        VectorU16Allocator::destroy(&raw mut (*this).message);
        TaskRunnerTask::destroy(this as *mut TaskRunnerTask);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, session_id: i32, message: *const VectorU16Allocator) {
        *(this as *mut TaskRunnerTask) = TaskRunnerTask::new();
        (*this).base.vptr = &raw const SEND_MESSAGE_TO_BACKEND_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).session_id = session_id;
        VectorU16Allocator::construct_copy(&raw mut (*this).message, message);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut InspectorIsolateData) {
        let message_view = StringView::with_characters_u16(
            VectorU16Allocator::data(&raw mut (*this).message),
            VectorU16Allocator::size(&raw const (*this).message),
        );
        InspectorIsolateData::send_message(data, (*this).session_id, &raw const message_view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SendMessageToBackendTaskVtable {
    pub destroy: unsafe fn(*mut SendMessageToBackendTask),
    pub delete: unsafe fn(*mut SendMessageToBackendTask),
    pub is_priority_task: unsafe fn(*mut SendMessageToBackendTask) -> bool,
    pub run: unsafe fn(*mut SendMessageToBackendTask, *mut InspectorIsolateData),
}

pub static SEND_MESSAGE_TO_BACKEND_TASK_VTABLE: rt::Const<(rt::VTable<SendMessageToBackendTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SendMessageToBackendTaskVtable {
            destroy: SendMessageToBackendTask::destroy,
            delete: |p0| unsafe {
                SendMessageToBackendTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: SendMessageToBackendTask::is_priority_task,
            run: SendMessageToBackendTask::run,
        },
    },));

#[inline]
pub unsafe fn run_async_task(
    task_runner: *mut TaskRunner,
    task_name: *const StringView,
    mut task: UniquePtrTaskRunnerTask,
) {
    let _task = rt::guard(&raw mut task);
    InspectorIsolateData::async_task_scheduled(
        TaskRunner::data(task_runner),
        task_name,
        task.get() as *mut rt::c_void,
        false,
    );
    TaskRunner::append(
        task_runner,
        UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrAsyncTask, AsyncTask>(
            &mut rt::scoped(
                make_unique_with_args_2::<*mut UniquePtrTaskRunnerTask, AsyncTask, UniquePtrTaskRunnerTask>(
                    &raw mut task,
                ),
            )
            .0,
        ),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncTask {
    pub base: TaskRunnerTask,
    pub inner: UniquePtrTaskRunnerTask,
}

impl AsyncTask {
    #[inline]
    pub unsafe fn new(mut inner: UniquePtrTaskRunnerTask) -> Self {
        let _inner = rt::guard(&raw mut inner);
        let mut this = Self { base: TaskRunnerTask::new(), inner: UniquePtrTaskRunnerTask::new_move(&raw mut inner) };
        this.base.vptr = &raw const ASYNC_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const ASYNC_TASK_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrTaskRunnerTask::destroy::<(), (), ()>(&raw mut (*this).inner);
        TaskRunnerTask::destroy(this as *mut TaskRunnerTask);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool {
        let object = (*this).inner.arrow();
        ((**(object as *const *const TaskRunnerTaskVtable)).is_priority_task)(object)
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::async_task_started(data, (*this).inner.get() as *mut rt::c_void);
        let object = (*this).inner.arrow();
        ((**(object as *const *const TaskRunnerTaskVtable)).run)(object, data);
        InspectorIsolateData::async_task_finished(data, (*this).inner.get() as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncTaskVtable {
    pub destroy: unsafe fn(*mut AsyncTask),
    pub delete: unsafe fn(*mut AsyncTask),
    pub is_priority_task: unsafe fn(*mut AsyncTask) -> bool,
    pub run: unsafe fn(*mut AsyncTask, *mut InspectorIsolateData),
}

pub static ASYNC_TASK_VTABLE: rt::Const<(rt::VTable<AsyncTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsyncTaskVtable {
        destroy: AsyncTask::destroy,
        delete: |p0| unsafe {
            AsyncTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: AsyncTask::is_priority_task,
        run: AsyncTask::run,
    },
},));

impl New<UniquePtrTaskRunnerTask> for AsyncTask {
    #[inline(always)]
    unsafe fn new(inner: UniquePtrTaskRunnerTask) -> Self { AsyncTask::new(inner) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteStringTask {
    pub base: TaskRunnerTask,
    pub expression: VectorU16Allocator,
    pub expression_utf8: basic_string<i8>,
    pub name: VectorU16Allocator,
    pub line_offset: i32,
    pub column_offset: i32,
    pub is_module: bool,
    pub evaluate: bool,
    pub context_group_id: i32,
}

impl ExecuteStringTask {
    #[inline]
    pub unsafe fn construct_with_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        context_group_id: i32,
        expression: *const VectorU16Allocator,
        name: Local<String>,
        line_offset: Local<Integer>,
        column_offset: Local<Integer>,
        is_module: Local<Boolean>,
        evaluate: bool,
    ) {
        *(this as *mut TaskRunnerTask) = TaskRunnerTask::new();
        (*this).base.vptr = &raw const EXECUTE_STRING_TASK_VTABLE.0.0.slots as *const rt::Table;
        VectorU16Allocator::construct_copy(&raw mut (*this).expression, expression);
        <basic_string<i8>>::construct(&raw mut (*this).expression_utf8);
        to_vector(&raw mut (*this).name, isolate, name);
        (*this).line_offset = Int32::value(Local::<Int32>::arrow(&line_offset.as_int32()));
        (*this).column_offset = Int32::value(Local::<Int32>::arrow(&column_offset.as_int32()));
        (*this).is_module = Boolean::value(Local::<Boolean>::arrow(&raw const is_module));
        (*this).evaluate = evaluate;
        (*this).context_group_id = context_group_id;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, expression: *const basic_string<i8>, context_group_id: i32) {
        *(this as *mut TaskRunnerTask) = TaskRunnerTask::new();
        (*this).base.vptr = &raw const EXECUTE_STRING_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).expression = VectorU16Allocator::new();
        <basic_string<i8>>::construct_copy(&raw mut (*this).expression_utf8, expression);
        (*this).name = VectorU16Allocator::new();
        (*this).line_offset = 0;
        (*this).column_offset = 0;
        (*this).is_module = false;
        (*this).evaluate = true;
        (*this).context_group_id = context_group_id;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const EXECUTE_STRING_TASK_VTABLE.0.0.slots as *const rt::Table;
        VectorU16Allocator::destroy(&raw mut (*this).name);
        <basic_string<i8>>::destroy(&raw mut (*this).expression_utf8);
        VectorU16Allocator::destroy(&raw mut (*this).expression);
        TaskRunnerTask::destroy(this as *mut TaskRunnerTask);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteStringTaskVtable {
    pub destroy: unsafe fn(*mut ExecuteStringTask),
    pub delete: unsafe fn(*mut ExecuteStringTask),
    pub is_priority_task: unsafe fn(*mut ExecuteStringTask) -> bool,
    pub run: unsafe fn(*mut ExecuteStringTask, *mut InspectorIsolateData),
}

impl rt::Destroy for ExecuteStringTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecuteStringTask) { ExecuteStringTask::destroy(this) }
}

pub static EXECUTE_STRING_TASK_VTABLE: rt::Const<(rt::VTable<ExecuteStringTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExecuteStringTaskVtable {
            destroy: ExecuteStringTask::destroy,
            delete: |p0| unsafe {
                ExecuteStringTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: ExecuteStringTask::is_priority_task,
            run: ExecuteStringTask::run,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteWrappedStringTask {
    pub base: TaskRunnerTask,
    pub expression: VectorU16Allocator,
    pub name: VectorU16Allocator,
    pub context_group_id: i32,
}

impl ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        context_group_id: i32,
        expression: *const VectorU16Allocator,
        name: Local<String>,
    ) {
        *(this as *mut TaskRunnerTask) = TaskRunnerTask::new();
        (*this).base.vptr = &raw const EXECUTE_WRAPPED_STRING_TASK_VTABLE.0.0.slots as *const rt::Table;
        VectorU16Allocator::construct_copy(&raw mut (*this).expression, expression);
        to_vector(&raw mut (*this).name, isolate, name);
        (*this).context_group_id = context_group_id;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const EXECUTE_WRAPPED_STRING_TASK_VTABLE.0.0.slots as *const rt::Table;
        VectorU16Allocator::destroy(&raw mut (*this).name);
        VectorU16Allocator::destroy(&raw mut (*this).expression);
        TaskRunnerTask::destroy(this as *mut TaskRunnerTask);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteWrappedStringTaskVtable {
    pub destroy: unsafe fn(*mut ExecuteWrappedStringTask),
    pub delete: unsafe fn(*mut ExecuteWrappedStringTask),
    pub is_priority_task: unsafe fn(*mut ExecuteWrappedStringTask) -> bool,
    pub run: unsafe fn(*mut ExecuteWrappedStringTask, *mut InspectorIsolateData),
}

pub static EXECUTE_WRAPPED_STRING_TASK_VTABLE: rt::Const<(rt::VTable<ExecuteWrappedStringTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExecuteWrappedStringTaskVtable {
            destroy: ExecuteWrappedStringTask::destroy,
            delete: |p0| unsafe {
                ExecuteWrappedStringTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: ExecuteWrappedStringTask::is_priority_task,
            run: ExecuteWrappedStringTask::run,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTask {
    pub base: TaskRunnerTask,
    pub function: Global<Function>,
    pub context_group_id: i32,
}

impl SetTimeoutTask {
    #[inline]
    pub unsafe fn new(context_group_id: i32, isolate: *mut Isolate, function: Local<Function>) -> Self {
        let mut this = Self {
            base: TaskRunnerTask::new(),
            function: Global::<Function>::with_isolate(isolate, function),
            context_group_id,
        };
        this.base.vptr = &raw const SET_TIMEOUT_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SET_TIMEOUT_TASK_VTABLE.0.0.slots as *const rt::Table;
        Global::<Function>::destroy(&raw mut (*this).function);
        TaskRunnerTask::destroy(this as *mut TaskRunnerTask);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context = InspectorIsolateData::get_default_context(data, (*this).context_group_id);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        let function =
            PersistentBase::<Function>::get(&raw const (*this).function.base, InspectorIsolateData::isolate(data));
        let result = Function::call(
            Local::<Function>::arrow(&raw const function),
            context,
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTaskVtable {
    pub destroy: unsafe fn(*mut SetTimeoutTask),
    pub delete: unsafe fn(*mut SetTimeoutTask),
    pub is_priority_task: unsafe fn(*mut SetTimeoutTask) -> bool,
    pub run: unsafe fn(*mut SetTimeoutTask, *mut InspectorIsolateData),
}

pub static SET_TIMEOUT_TASK_VTABLE: rt::Const<(rt::VTable<SetTimeoutTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetTimeoutTaskVtable {
        destroy: SetTimeoutTask::destroy,
        delete: |p0| unsafe {
            SetTimeoutTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: SetTimeoutTask::is_priority_task,
        run: SetTimeoutTask::run,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutExtension {
    pub base: SetupGlobalTask,
}

impl SetTimeoutExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.base.vptr = &raw const SET_TIMEOUT_EXTENSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetupGlobalTask::destroy(this as *mut SetupGlobalTask); }

    #[inline]
    pub unsafe fn run(this: *mut Self, isolate: *mut Isolate, global: Local<ObjectTemplate>) {
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            Local::<Name>::from_local(to_v8_string(isolate, c"setTimeout".as_ptr())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_timeout),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
    }

    #[inline]
    pub unsafe fn set_timeout(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) != 2
            || !Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            || (!Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
                && !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))))
            || Number::value(Local::<Number>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1).as_number())) != 0.0
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = InspectorIsolateData::from_context(context);
        let context_group_id = InspectorIsolateData::get_context_group_id(data, context);
        let task_name: *const i8 = c"setTimeout".as_ptr();
        let task_name_view = StringView::with_characters(task_name as *const u8, rt::strlen(task_name));
        if Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            run_async_task(
                InspectorIsolateData::task_runner(data),
                &raw const task_name_view,
                UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrSetTimeoutTask_2, SetTimeoutTask>(
                    &mut rt::scoped(make_unique::<SetTimeoutTask>(SetTimeoutTask::new(
                        context_group_id,
                        isolate,
                        Local::<Function>::cast(FunctionCallbackInfo::<Value>::index(info, 0)),
                    )))
                    .0,
                ),
            );
        } else {
            {
                rt::temp!(t, VectorU16Allocator);
                rt::temp!(t_2, UniquePtrExecuteStringTask);
                run_async_task(
                    InspectorIsolateData::task_runner(data),
                    &raw const task_name_view,
                    UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrExecuteStringTask, ExecuteStringTask>({
                        to_vector(t.p(), isolate, FunctionCallbackInfo::<Value>::index(info, 0).as_string());
                        *t_2.p() = make_unique_isolate_execute_string_task_isolate(
                            isolate,
                            context_group_id,
                            t.live(),
                            String::empty(isolate),
                            Integer::make(isolate, 0),
                            Integer::make(isolate, 0),
                            Boolean::make(isolate, false),
                            true,
                        );
                        t_2.live()
                    }),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutExtensionVtable {
    pub destroy: unsafe fn(*mut SetTimeoutExtension),
    pub delete: unsafe fn(*mut SetTimeoutExtension),
    pub run: unsafe fn(*mut SetTimeoutExtension, *mut Isolate, usize),
}

pub static SET_TIMEOUT_EXTENSION_VTABLE: rt::Const<(rt::VTable<SetTimeoutExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetTimeoutExtensionVtable {
            destroy: SetTimeoutExtension::destroy,
            delete: |p0| unsafe {
                SetTimeoutExtension::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1, p2| unsafe { SetTimeoutExtension::run(p0, p1, rt::same_bytes(p2)) },
        },
    },));

pub unsafe fn run_sync_task(
    task_runner: *mut TaskRunner,
    callback: *mut function<*const __policy_storage, *mut InspectorIsolateData>,
) {
    rt::object!(ready_semaphore = Semaphore::construct(0));
    TaskRunner::append(
        task_runner,
        UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrSyncTask, SyncTask>(
            &mut rt::scoped(make_unique_sync_task(ready_semaphore, callback)).0,
        ),
    );
    Semaphore::wait(ready_semaphore);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyncTask {
    pub base: TaskRunnerTask,
    pub ready_semaphore: *mut Semaphore,
    pub callback: function<*const __policy_storage, *mut InspectorIsolateData>,
}

impl SyncTask {
    #[inline]
    pub unsafe fn new(
        ready_semaphore: *mut Semaphore,
        callback: *mut function<*const __policy_storage, *mut InspectorIsolateData>,
    ) -> Self {
        let mut this = Self {
            base: TaskRunnerTask::new(),
            ready_semaphore,
            callback: function::<*const __policy_storage, *mut InspectorIsolateData>::new_copy(callback),
        };
        this.base.vptr = &raw const SYNC_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SYNC_TASK_VTABLE.0.0.slots as *const rt::Table;
        function::<*const __policy_storage, *mut InspectorIsolateData>::destroy(&raw mut (*this).callback);
        TaskRunnerTask::destroy(this as *mut TaskRunnerTask);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut InspectorIsolateData) {
        function::<*const __policy_storage, *mut InspectorIsolateData>::call_3(&raw const (*this).callback, data);
        if !(*this).ready_semaphore.is_null() {
            Semaphore::signal((*this).ready_semaphore);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyncTaskVtable {
    pub destroy: unsafe fn(*mut SyncTask),
    pub delete: unsafe fn(*mut SyncTask),
    pub is_priority_task: unsafe fn(*mut SyncTask) -> bool,
    pub run: unsafe fn(*mut SyncTask, *mut InspectorIsolateData),
}

pub static SYNC_TASK_VTABLE: rt::Const<(rt::VTable<SyncTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SyncTaskVtable {
        destroy: SyncTask::destroy,
        delete: |p0| unsafe {
            SyncTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: SyncTask::is_priority_task,
        run: SyncTask::run,
    },
},));

pub unsafe fn run_simple_async_task(
    task_runner: *mut TaskRunner,
    task: *mut function<*const __policy_storage, *mut InspectorIsolateData>,
    callback: Local<Function>,
) {
    let context = Isolate::get_current_context(Isolate::get_current());
    let mut response_task_runner = InspectorIsolateData::task_runner(InspectorIsolateData::from_context(context));
    rt::scoped!(
        UniquePtrDispatchResponseTask,
        response_task = make_unique::<DispatchResponseTask>(DispatchResponseTask::new(callback))
    );
    TaskRunner::append(
        task_runner,
        UniquePtrTaskRunnerTask::from_unique_ptr::<UniquePtrTaskWrapper, TaskWrapper>(
            &mut rt::scoped(make_unique_task_wrapper(task, &raw mut response_task_runner, &raw mut response_task)).0,
        ),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTask {
    pub base: TaskRunnerTask,
    pub context: Global<Context>,
    pub client_callback: Global<Function>,
}

impl DispatchResponseTask {
    #[inline]
    pub unsafe fn new(callback: Local<Function>) -> Self {
        let mut this = Self {
            base: TaskRunnerTask::new(),
            context: Global::<Context>::with_isolate(
                Isolate::get_current(),
                Isolate::get_current_context(Isolate::get_current()),
            ),
            client_callback: Global::<Function>::with_isolate(Isolate::get_current(), callback),
        };
        this.base.vptr = &raw const DISPATCH_RESPONSE_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const DISPATCH_RESPONSE_TASK_VTABLE.0.0.slots as *const rt::Table;
        Global::<Function>::destroy(&raw mut (*this).client_callback);
        Global::<Context>::destroy(&raw mut (*this).context);
        TaskRunnerTask::destroy(this as *mut TaskRunnerTask);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context =
            PersistentBase::<Context>::get(&raw const (*this).context.base, InspectorIsolateData::isolate(data));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        use_2!(Use::new::<MaybeLocal<Value>>(&mut Function::call(
            Local::<Function>::arrow(&PersistentBase::<Function>::get(
                &raw const (*this).client_callback.base,
                InspectorIsolateData::isolate(data)
            )),
            context,
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
            0,
            std::ptr::null_mut::<Local<Value>>()
        )));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTaskVtable {
    pub destroy: unsafe fn(*mut DispatchResponseTask),
    pub delete: unsafe fn(*mut DispatchResponseTask),
    pub is_priority_task: unsafe fn(*mut DispatchResponseTask) -> bool,
    pub run: unsafe fn(*mut DispatchResponseTask, *mut InspectorIsolateData),
}

pub static DISPATCH_RESPONSE_TASK_VTABLE: rt::Const<(rt::VTable<DispatchResponseTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DispatchResponseTaskVtable {
            destroy: DispatchResponseTask::destroy,
            delete: |p0| unsafe {
                DispatchResponseTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: DispatchResponseTask::is_priority_task,
            run: DispatchResponseTask::run,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskWrapper {
    pub base: TaskRunnerTask,
    pub task: function<*const __policy_storage, *mut InspectorIsolateData>,
    pub client_task_runner: *mut TaskRunner,
    pub response_task: UniquePtrTaskRunnerTask,
}

impl TaskWrapper {
    #[inline]
    pub unsafe fn new(
        task: *mut function<*const __policy_storage, *mut InspectorIsolateData>,
        client_task_runner: *mut TaskRunner,
        mut response_task: UniquePtrTaskRunnerTask,
    ) -> Self {
        let _response_task = rt::guard(&raw mut response_task);
        let mut this = Self {
            base: TaskRunnerTask::new(),
            task: function::<*const __policy_storage, *mut InspectorIsolateData>::new_move(task),
            client_task_runner,
            response_task: UniquePtrTaskRunnerTask::new_move(&raw mut response_task),
        };
        this.base.vptr = &raw const TASK_WRAPPER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TASK_WRAPPER_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrTaskRunnerTask::destroy::<(), (), ()>(&raw mut (*this).response_task);
        function::<*const __policy_storage, *mut InspectorIsolateData>::destroy(&raw mut (*this).task);
        TaskRunnerTask::destroy(this as *mut TaskRunnerTask);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut InspectorIsolateData) {
        function::<*const __policy_storage, *mut InspectorIsolateData>::call_3(&raw const (*this).task, data);
        TaskRunner::append(
            (*this).client_task_runner,
            UniquePtrTaskRunnerTask::new_move(&raw mut (*this).response_task),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskWrapperVtable {
    pub destroy: unsafe fn(*mut TaskWrapper),
    pub delete: unsafe fn(*mut TaskWrapper),
    pub is_priority_task: unsafe fn(*mut TaskWrapper) -> bool,
    pub run: unsafe fn(*mut TaskWrapper, *mut InspectorIsolateData),
}

pub static TASK_WRAPPER_VTABLE: rt::Const<(rt::VTable<TaskWrapperVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskWrapperVtable {
        destroy: TaskWrapper::destroy,
        delete: |p0| unsafe {
            TaskWrapper::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: TaskWrapper::is_priority_task,
        run: TaskWrapper::run,
    },
},));

impl ExecuteStringTask {
    pub unsafe fn run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context = InspectorIsolateData::get_default_context(data, (*this).context_group_id);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(to_v8_string_u16(
                    InspectorIsolateData::isolate(data),
                    &raw const (*this).name
                )),
                (*this).line_offset,
                (*this).column_offset,
                /* resource_is_shared_cross_origin */ true,
                /* script_id */ -1,
                /* source_map_url */ Local::<Value>::new(),
                /* resource_is_opaque */ false,
                /* is_wasm */ false,
                (*this).is_module,
                Local::<Data>::new()
            )
        );
        let source: Local<String> = if VectorU16Allocator::size(&raw const (*this).expression) != 0 {
            to_v8_string_u16(InspectorIsolateData::isolate(data), &raw const (*this).expression)
        } else {
            to_v8_string_string(InspectorIsolateData::isolate(data), &raw const (*this).expression_utf8)
        };
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                source,
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        if !(*this).is_module {
            let mut script = Local::<Script>::new();
            if !MaybeLocal::<Script>::to_local(
                &ScriptCompiler::compile(
                    context,
                    &raw mut script_source,
                    ScriptCompiler::NO_COMPILE_OPTIONS,
                    NoCacheReason::NoCacheNoReason,
                ),
                &raw mut script,
            ) {
                return;
            }
            let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        } else {
            {
                rt::temp!(t, VectorU16Allocator);
                VectorU16Allocator::construct_copy(t.p(), &raw const (*this).name);
                InspectorIsolateData::register_module(
                    data,
                    context,
                    t.live(),
                    &raw mut script_source,
                    (*this).evaluate,
                );
            }
        }
    }
}

impl ExecuteWrappedStringTask {
    pub unsafe fn run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context = InspectorIsolateData::get_default_context(data, (*this).context_group_id);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(to_v8_string_u16(
                    InspectorIsolateData::isolate(data),
                    &raw const (*this).name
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
        let source = to_v8_string_u16(InspectorIsolateData::isolate(data), &raw const (*this).expression);
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                source,
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let mut function = Local::<Function>::new();
        if !MaybeLocal::<Function>::to_local(
            &ScriptCompiler::compile_function(
                context,
                &raw mut script_source,
                0,
                std::ptr::null_mut::<Local<String>>(),
                0,
                std::ptr::null_mut::<Local<Object>>(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ),
            &raw mut function,
        ) {
            return;
        }
        Function::call(
            Local::<Function>::arrow(&raw const function),
            context,
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        );
    }
}
