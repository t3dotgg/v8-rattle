// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/tasks.cc, test/inspector/tasks.h

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::StringView;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Boolean, Integer, String};
use crate::include::v8_script::{NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
    NewWithNativeModule, NewWithReadySemaphore, allocator, default_delete, make_unique, make_unique_with_args_2,
    make_unique_with_args_6, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::macros::{Use, use_};
use crate::src::base::platform::semaphore::Semaphore;
use crate::test_::common::copies::lib::memory::make_unique_task_wrapper;
use crate::test_::inspector::isolate_data::{InspectorIsolateData, SetupGlobalTask};
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunnerTask};
use crate::test_::inspector::utils::{to_v8_string, to_v8_string_string, to_v8_string_u16, to_vector};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SendMessageToBackendTask {
    pub base: TaskRunnerTask,
    pub session_id: i32,
    pub message: vector<u16, allocator<u16>>,
}

rt::derives!(SendMessageToBackendTask, base: TaskRunnerTask);

impl SendMessageToBackendTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SendMessageToBackendTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SEND_MESSAGE_TO_BACKEND_TASK_VTABLE));
        self.message.destroy();
        TaskRunnerTask::destroy(self);
    }

    #[inline]
    pub unsafe fn new(session_id: i32, message: Ptr<vector<u16, allocator<u16>>>) -> Self {
        let mut this = Self { base: TaskRunnerTask::new(), session_id, message: vector::new_copy(message) };
        this.vptr = Ptr::new(rt::table!(SEND_MESSAGE_TO_BACKEND_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_priority_task(&self) -> bool { true }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        let message_view = StringView::with_characters_u16(self.message.data_mut(), self.message.size());
        data.send_message(self.session_id, message_view.p());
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
        type_info: ptr::null(),
        slots: SendMessageToBackendTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_priority_task: |p0| unsafe { (*p0).is_priority_task() },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        },
    },));

#[inline]
pub unsafe fn run_async_task(
    task_runner: Ptr<TaskRunner>,
    task_name: Ptr<StringView>,
    mut task: unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>,
) {
    let _task = rt::guard(task.p());
    task_runner.data().async_task_scheduled(task_name, task.get().cast(), false);
    task_runner.append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_2::<AsyncTask, _, _>(task.p())).0,
    )));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncTask {
    pub base: TaskRunnerTask,
    pub inner: unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>,
}

rt::derives!(AsyncTask, base: TaskRunnerTask);

impl AsyncTask {
    #[inline]
    pub unsafe fn new(mut inner: unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>) -> Self {
        let _inner = rt::guard(inner.p());
        let mut this = Self { base: TaskRunnerTask::new(), inner: unique_ptr::new_move(inner.p()) };
        this.vptr = Ptr::new(rt::table!(ASYNC_TASK_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AsyncTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ASYNC_TASK_VTABLE));
        self.inner.destroy::<(), (), (), ()>();
        TaskRunnerTask::destroy(self);
    }

    #[inline]
    pub unsafe fn is_priority_task(&self) -> bool { self.inner.is_priority_task() }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        data.async_task_started(self.inner.get().cast());
        self.inner.run(data);
        data.async_task_finished(self.inner.get().cast());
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
    type_info: ptr::null(),
    slots: AsyncTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_priority_task: |p0| unsafe { (*p0).is_priority_task() },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
    },
},));

rt::forward!(AsyncTask as NewWithNativeModule<unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>>: new(inner: unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteStringTask {
    pub base: TaskRunnerTask,
    pub expression: vector<u16, allocator<u16>>,
    pub expression_utf8: string,
    pub name: vector<u16, allocator<u16>>,
    pub line_offset: i32,
    pub column_offset: i32,
    pub is_module: bool,
    pub evaluate: bool,
    pub context_group_id: i32,
}

rt::derives!(ExecuteStringTask, base: TaskRunnerTask);

impl ExecuteStringTask {
    #[inline]
    pub unsafe fn with_isolate(
        isolate: Ptr<Isolate>,
        context_group_id: i32,
        expression: Ptr<vector<u16, allocator<u16>>>,
        name: Local<String>,
        line_offset: Local<Integer>,
        column_offset: Local<Integer>,
        is_module: Local<Boolean>,
        evaluate: bool,
    ) -> Self {
        let mut this = Self {
            base: TaskRunnerTask::new(),
            expression: vector::new_copy(expression),
            expression_utf8: string::new(),
            name: rt::room!(vector<u16, allocator<u16>>),
            line_offset: 0,
            column_offset: 0,
            is_module: false,
            evaluate: false,
            context_group_id: 0,
        };
        this.vptr = Ptr::new(rt::table!(EXECUTE_STRING_TASK_VTABLE));
        to_vector(this.name.p(), isolate, name);
        this.line_offset = line_offset.as_int32().value();
        this.column_offset = column_offset.as_int32().value();
        this.is_module = is_module.value();
        this.evaluate = evaluate;
        this.context_group_id = context_group_id;
        this
    }

    #[inline]
    pub unsafe fn new(expression: Ptr<string>, context_group_id: i32) -> Self {
        let mut this = Self {
            base: TaskRunnerTask::new(),
            expression: vector::new(),
            expression_utf8: string::new_copy(expression),
            name: vector::new(),
            line_offset: 0,
            column_offset: 0,
            is_module: false,
            evaluate: true,
            context_group_id,
        };
        this.vptr = Ptr::new(rt::table!(EXECUTE_STRING_TASK_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExecuteStringTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXECUTE_STRING_TASK_VTABLE));
        self.name.destroy();
        self.expression_utf8.destroy();
        self.expression.destroy();
        TaskRunnerTask::destroy(self);
    }

    #[inline]
    pub unsafe fn is_priority_task(&self) -> bool { false }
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
    unsafe fn destroy(this: *mut ExecuteStringTask) { ExecuteStringTask::destroy(&*this) }
}

pub static EXECUTE_STRING_TASK_VTABLE: rt::Const<(rt::VTable<ExecuteStringTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExecuteStringTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_priority_task: |p0| unsafe { (*p0).is_priority_task() },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteWrappedStringTask {
    pub base: TaskRunnerTask,
    pub expression: vector<u16, allocator<u16>>,
    pub name: vector<u16, allocator<u16>>,
    pub context_group_id: i32,
}

rt::derives!(ExecuteWrappedStringTask, base: TaskRunnerTask);

impl ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        context_group_id: i32,
        expression: Ptr<vector<u16, allocator<u16>>>,
        name: Local<String>,
    ) -> Self {
        let mut this = Self {
            base: TaskRunnerTask::new(),
            expression: vector::new_copy(expression),
            name: rt::room!(vector<u16, allocator<u16>>),
            context_group_id: 0,
        };
        this.vptr = Ptr::new(rt::table!(EXECUTE_WRAPPED_STRING_TASK_VTABLE));
        to_vector(this.name.p(), isolate, name);
        this.context_group_id = context_group_id;
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExecuteWrappedStringTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXECUTE_WRAPPED_STRING_TASK_VTABLE));
        self.name.destroy();
        self.expression.destroy();
        TaskRunnerTask::destroy(self);
    }

    #[inline]
    pub unsafe fn is_priority_task(&self) -> bool { false }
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
        type_info: ptr::null(),
        slots: ExecuteWrappedStringTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_priority_task: |p0| unsafe { (*p0).is_priority_task() },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTask {
    pub base: TaskRunnerTask,
    pub function: Global<Function>,
    pub context_group_id: i32,
}

rt::derives!(SetTimeoutTask, base: TaskRunnerTask);

impl SetTimeoutTask {
    #[inline]
    pub unsafe fn new(context_group_id: i32, isolate: Ptr<Isolate>, function: Local<Function>) -> Self {
        let mut this =
            Self { base: TaskRunnerTask::new(), function: Global::with_isolate(isolate, function), context_group_id };
        this.vptr = Ptr::new(rt::table!(SET_TIMEOUT_TASK_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SetTimeoutTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SET_TIMEOUT_TASK_VTABLE));
        self.function.destroy();
        TaskRunnerTask::destroy(self);
    }

    #[inline]
    pub unsafe fn is_priority_task(&self) -> bool { false }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        let _handle_scope = rt::scoped(HandleScope::new(data.isolate()));
        let context = data.get_default_context(self.context_group_id);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        let function = self.function.get(data.isolate());
        let result = function.call(context, Local::from_local_object(context.global()), 0, Ptr::null());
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
    type_info: ptr::null(),
    slots: SetTimeoutTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_priority_task: |p0| unsafe { (*p0).is_priority_task() },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutExtension {
    pub base: SetupGlobalTask,
}

rt::derives!(SetTimeoutExtension, base: SetupGlobalTask);

impl SetTimeoutExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: SetupGlobalTask::new() };
        this.vptr = Ptr::new(rt::table!(SET_TIMEOUT_EXTENSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { SetupGlobalTask::destroy(self); }

    #[inline]
    pub unsafe fn run(&self, isolate: Ptr<Isolate>, global: Local<ObjectTemplate>) {
        global.set(
            Local::from_local(to_v8_string(isolate, c"setTimeout".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::set_timeout_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
    }

    #[inline]
    pub unsafe fn set_timeout(info: Ptr<FunctionCallbackInfo<Value>>) {
        if info.length() != 2
            || !info.index(1).is_number()
            || (!info.index(0).is_function() && !info.index(0).is_string())
            || info.index(1).as_number().value() != 0.0
        {
            return;
        }
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = InspectorIsolateData::from_context(context);
        let context_group_id = data.get_context_group_id(context);
        let task_name = c"setTimeout".p();
        let task_name_view = StringView::with_characters(task_name.cast(), rt::strlen(task_name));
        if info.index(0).is_function() {
            run_async_task(
                data.task_runner(),
                task_name_view.p(),
                unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<SetTimeoutTask, default_delete<SetTimeoutTask>>>(
                        SetTimeoutTask::new(context_group_id, isolate, Local::cast(info.index(0))),
                    ))
                    .0,
                )),
            );
        } else {
            let a = data.task_runner();
            rt::object!(vector<u16, allocator<u16>>, t = to_vector(isolate, info.index(0).as_string()));
            rt::scoped!(unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>>, t_2 = make_unique::<_, unique_ptr<ExecuteStringTask, default_delete<ExecuteStringTask>>>(ExecuteStringTask::with_isolate(isolate, context_group_id, t, String::empty(isolate), Integer::make(isolate, 0), Integer::make(isolate, 0), Boolean::make(isolate, false), true)));
            run_async_task(
                a,
                task_name_view.p(),
                unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(t_2.p()),
            );
        }
    }

    pub unsafe fn set_timeout_plain(p0: *const FunctionCallbackInfo<Value>) { Self::set_timeout(Ptr::new(p0)) }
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
        type_info: ptr::null(),
        slots: SetTimeoutExtensionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1, p2| unsafe { (*p0).run(Ptr::new(p1), rt::same_bytes(p2)) },
        },
    },));

pub unsafe fn run_sync_task(
    task_runner: Ptr<TaskRunner>,
    callback: Ptr<function<*const __policy_storage, *mut InspectorIsolateData>>,
) {
    rt::object!(ready_semaphore = Semaphore::construct(0));
    task_runner.append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_6::<SyncTask, _, _>(ready_semaphore, callback)).0,
    )));
    ready_semaphore.wait();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyncTask {
    pub base: TaskRunnerTask,
    pub ready_semaphore: Ptr<Semaphore>,
    pub callback: function<*const __policy_storage, *mut InspectorIsolateData>,
}

rt::derives!(SyncTask, base: TaskRunnerTask);

impl SyncTask {
    #[inline]
    pub unsafe fn new(
        ready_semaphore: Ptr<Semaphore>,
        callback: Ptr<function<*const __policy_storage, *mut InspectorIsolateData>>,
    ) -> Self {
        let mut this = Self { base: TaskRunnerTask::new(), ready_semaphore, callback: function::new_copy(callback) };
        this.vptr = Ptr::new(rt::table!(SYNC_TASK_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SyncTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SYNC_TASK_VTABLE));
        self.callback.destroy();
        TaskRunnerTask::destroy(self);
    }

    #[inline]
    pub unsafe fn is_priority_task(&self) -> bool { true }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        self.callback.call(data);
        if !self.ready_semaphore.is_null() {
            self.ready_semaphore.signal();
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
    type_info: ptr::null(),
    slots: SyncTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_priority_task: |p0| unsafe { (*p0).is_priority_task() },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
    },
},));

rt::forward!(SyncTask as NewWithReadySemaphore<Ptr<Semaphore>, function<*const __policy_storage, *mut InspectorIsolateData>>: new(ready_semaphore: Ptr<Semaphore>, callback: Ptr<function<*const __policy_storage, *mut InspectorIsolateData>>) -> Self = Self::new);

pub unsafe fn run_simple_async_task(
    task_runner: Ptr<TaskRunner>,
    task: Ptr<function<*const __policy_storage, *mut InspectorIsolateData>>,
    callback: Local<Function>,
) {
    let context = Isolate::get_current().get_current_context();
    let mut response_task_runner = InspectorIsolateData::from_context(context).task_runner();
    rt::scoped!(unique_ptr<DispatchResponseTask, default_delete<DispatchResponseTask>>, response_task = make_unique::<_, unique_ptr<DispatchResponseTask, default_delete<DispatchResponseTask>>>(DispatchResponseTask::new(callback)));
    task_runner.append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_task_wrapper(task, response_task_runner.p(), response_task.p())).0,
    )));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTask {
    pub base: TaskRunnerTask,
    pub context: Global<Context>,
    pub client_callback: Global<Function>,
}

rt::derives!(DispatchResponseTask, base: TaskRunnerTask);

impl DispatchResponseTask {
    #[inline]
    pub unsafe fn new(callback: Local<Function>) -> Self {
        let mut this = Self {
            base: TaskRunnerTask::new(),
            context: Global::with_isolate(Isolate::get_current(), Isolate::get_current().get_current_context()),
            client_callback: Global::with_isolate(Isolate::get_current(), callback),
        };
        this.vptr = Ptr::new(rt::table!(DISPATCH_RESPONSE_TASK_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DispatchResponseTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DISPATCH_RESPONSE_TASK_VTABLE));
        self.client_callback.destroy();
        self.context.destroy();
        TaskRunnerTask::destroy(self);
    }

    #[inline]
    pub unsafe fn is_priority_task(&self) -> bool { true }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        let _handle_scope = rt::scoped(HandleScope::new(data.isolate()));
        let context = self.context.get(data.isolate());
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        use_!(Use::new(Ptr::to(&mut self.client_callback.get(data.isolate()).call(
            context,
            Local::<Value>::from_local_object(context.global()),
            0,
            Ptr::null()
        ))));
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
        type_info: ptr::null(),
        slots: DispatchResponseTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_priority_task: |p0| unsafe { (*p0).is_priority_task() },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskWrapper {
    pub base: TaskRunnerTask,
    pub task: function<*const __policy_storage, *mut InspectorIsolateData>,
    pub client_task_runner: Ptr<TaskRunner>,
    pub response_task: unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>,
}

rt::derives!(TaskWrapper, base: TaskRunnerTask);

impl TaskWrapper {
    #[inline]
    pub unsafe fn new(
        task: Ptr<function<*const __policy_storage, *mut InspectorIsolateData>>,
        client_task_runner: Ptr<TaskRunner>,
        mut response_task: unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>,
    ) -> Self {
        let _response_task = rt::guard(response_task.p());
        let mut this = Self {
            base: TaskRunnerTask::new(),
            task: function::new_move(task),
            client_task_runner,
            response_task: unique_ptr::new_move(response_task.p()),
        };
        this.vptr = Ptr::new(rt::table!(TASK_WRAPPER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TaskWrapperVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TASK_WRAPPER_VTABLE));
        self.response_task.destroy::<(), (), (), ()>();
        self.task.destroy();
        TaskRunnerTask::destroy(self);
    }

    #[inline]
    pub unsafe fn is_priority_task(&self) -> bool { true }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        self.task.call(data);
        self.client_task_runner.append(unique_ptr::new_move(self.response_task.p()));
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
    type_info: ptr::null(),
    slots: TaskWrapperVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_priority_task: |p0| unsafe { (*p0).is_priority_task() },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
    },
},));

impl ExecuteStringTask {
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        let _handle_scope = rt::scoped(HandleScope::new(data.isolate()));
        let context = data.get_default_context(self.context_group_id);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(to_v8_string_u16(data.isolate(), self.name.p())),
                self.line_offset,
                self.column_offset,
                /* resource_is_shared_cross_origin */ true,
                /* script_id */ -1,
                /* source_map_url */ Local::<Value>::new(),
                /* resource_is_opaque */ false,
                /* is_wasm */ false,
                self.is_module,
                Local::new()
            )
        );
        let source: Local<String> = if self.expression.size() != 0 {
            to_v8_string_u16(data.isolate(), self.expression.p())
        } else {
            to_v8_string_string(data.isolate(), self.expression_utf8.p())
        };
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(source, origin, Ptr::null(), Ptr::null())
        );
        if !self.is_module {
            let mut script = Local::<Script>::new();
            if !ScriptCompiler::compile(
                context,
                script_source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            )
            .to_local(script.p())
            {
                return;
            }
            let result = script.run(context);
        } else {
            data.register_module(
                context,
                Ptr::to(&mut rt::scoped(vector::new_copy(self.name.p())).0),
                script_source.p(),
                self.evaluate,
            );
        }
    }
}

impl ExecuteWrappedStringTask {
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        let _handle_scope = rt::scoped(HandleScope::new(data.isolate()));
        let context = data.get_default_context(self.context_group_id);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(to_v8_string_u16(data.isolate(), self.name.p())),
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
        let source = to_v8_string_u16(data.isolate(), self.expression.p());
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(source, origin, Ptr::null(), Ptr::null())
        );
        let mut function = Local::<Function>::new();
        if !ScriptCompiler::compile_function(
            context,
            script_source.p(),
            0,
            Ptr::null(),
            0,
            Ptr::null(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        )
        .to_local(function.p())
        {
            return;
        }
        function.call(context, Local::from_local_object(context.global()), 0, Ptr::null());
    }
}
