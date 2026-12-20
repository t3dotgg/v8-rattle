// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/tasks.cc, test/inspector/tasks.h

use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::StringView;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, Number, String_};
use crate::include::v8_script::{
    Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_e37ca, make_unique_T_712, unique_ptr_ExecuteStringTask};
use crate::lib::__vector::vector::vector_u16;
use crate::lib::string::string;
use crate::src::base::macros::Use;
use crate::src::base::platform::semaphore::Semaphore;
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    make_unique_AsyncTask_unique_ptr_Task_0, make_unique_ExecuteStringTask_0_Isolate_ptr, make_unique_SyncTask_d273,
    make_unique_TaskWrapper_5b6f,
};
use crate::test_::inspector::isolate_data::{InspectorIsolateData, InspectorIsolateData_SetupGlobalTask};
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunner_Task, TaskRunner_Task_vtable};
use crate::test_::inspector::utils::{ToV8String, ToV8String_string_ref, ToV8String_vector_u16_ref, ToVector};

pub unsafe fn RunSyncTask(
    task_runner: *mut TaskRunner,
    callback: *mut __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>,
) {
    rt::local!(ready_semaphore, Semaphore);
    Semaphore::ctor(ready_semaphore, 0);
    let _ready_semaphore = rt::guard(ready_semaphore);
    TaskRunner::Append(
        task_runner,
        __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<RunSyncTask_SyncTask>(
            &mut rt::scoped(make_unique_SyncTask_d273(ready_semaphore, callback)).0,
        ),
    );
    Semaphore::Wait(ready_semaphore);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSyncTask_SyncTask {
    pub base: TaskRunner_Task,
    pub ready_semaphore_: *mut Semaphore,
    pub callback_: __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSyncTask_SyncTask_vtable {
    pub destroy: unsafe fn(*mut RunSyncTask_SyncTask),
    pub delete: unsafe fn(*mut RunSyncTask_SyncTask),
    pub is_priority_task: unsafe fn(*mut RunSyncTask_SyncTask) -> bool,
    pub Run: unsafe fn(*mut RunSyncTask_SyncTask, *mut InspectorIsolateData),
}

pub static RunSyncTask_SyncTask_VTABLE: rt::Const<(rt::VTable<RunSyncTask_SyncTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunSyncTask_SyncTask_vtable {
            destroy: RunSyncTask_SyncTask::dtor,
            delete: |p0| unsafe {
                RunSyncTask_SyncTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: RunSyncTask_SyncTask::is_priority_task,
            Run: RunSyncTask_SyncTask::Run,
        },
    },));

impl RunSyncTask_SyncTask {
    #[inline]
    pub unsafe fn new(
        ready_semaphore: *mut Semaphore,
        callback: *mut __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>,
    ) -> Self {
        let mut this = Self { base: TaskRunner_Task::new(), ready_semaphore_: ready_semaphore, callback_: __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_new_function_fn_ref_c540c(callback) };
        this.base.vptr = &raw const RunSyncTask_SyncTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const RunSyncTask_SyncTask_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_dtor_2f8d3(
            &raw mut (*this).callback_,
        );
        TaskRunner_Task::dtor(this as *mut TaskRunner_Task);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut InspectorIsolateData) {
        __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_call_T_const_fdabb(
            &raw const (*this).callback_,
            data,
        );
        if !(*this).ready_semaphore_.is_null() {
            Semaphore::Signal((*this).ready_semaphore_);
        }
    }
}

pub unsafe fn RunSimpleAsyncTask(
    task_runner: *mut TaskRunner,
    task: *mut __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>,
    callback: Local<Function>,
) {
    let context = Isolate::GetCurrentContext(Isolate::GetCurrent());
    let mut response_task_runner = InspectorIsolateData::task_runner(InspectorIsolateData::FromContext(context));
    let mut response_task = make_unique_T_712::<RunSimpleAsyncTask_DispatchResponseTask>(
        RunSimpleAsyncTask_DispatchResponseTask::new(callback),
    );
    let _response_task = rt::guard(&raw mut response_task);
    TaskRunner::Append(
        task_runner,
        __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<RunSimpleAsyncTask_TaskWrapper>(
            &mut rt::scoped(make_unique_TaskWrapper_5b6f(task, &raw mut response_task_runner, &raw mut response_task))
                .0,
        ),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSimpleAsyncTask_DispatchResponseTask {
    pub base: TaskRunner_Task,
    pub context_: Global<Context>,
    pub client_callback_: Global<Function>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSimpleAsyncTask_DispatchResponseTask_vtable {
    pub destroy: unsafe fn(*mut RunSimpleAsyncTask_DispatchResponseTask),
    pub delete: unsafe fn(*mut RunSimpleAsyncTask_DispatchResponseTask),
    pub is_priority_task: unsafe fn(*mut RunSimpleAsyncTask_DispatchResponseTask) -> bool,
    pub Run: unsafe fn(*mut RunSimpleAsyncTask_DispatchResponseTask, *mut InspectorIsolateData),
}

pub static RunSimpleAsyncTask_DispatchResponseTask_VTABLE: rt::Const<(
    rt::VTable<RunSimpleAsyncTask_DispatchResponseTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunSimpleAsyncTask_DispatchResponseTask_vtable {
        destroy: RunSimpleAsyncTask_DispatchResponseTask::dtor,
        delete: |p0| unsafe {
            RunSimpleAsyncTask_DispatchResponseTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: RunSimpleAsyncTask_DispatchResponseTask::is_priority_task,
        Run: RunSimpleAsyncTask_DispatchResponseTask::Run,
    },
},));

impl RunSimpleAsyncTask_DispatchResponseTask {
    #[inline]
    pub unsafe fn new(callback: Local<Function>) -> Self {
        let mut this = Self {
            base: TaskRunner_Task::new(),
            context_: Global::<Context>::new_Isolate_ptr_T_367(
                Isolate::GetCurrent(),
                Isolate::GetCurrentContext(Isolate::GetCurrent()),
            ),
            client_callback_: Global::<Function>::new_Isolate_ptr_T_367(Isolate::GetCurrent(), callback),
        };
        this.base.vptr = &raw const RunSimpleAsyncTask_DispatchResponseTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const RunSimpleAsyncTask_DispatchResponseTask_VTABLE.0.0.slots as *const rt::Table;
        Global::<Function>::dtor(&raw mut (*this).client_callback_);
        Global::<Context>::dtor(&raw mut (*this).context_);
        TaskRunner_Task::dtor(this as *mut TaskRunner_Task);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context =
            PersistentBase::<Context>::Get(&raw const (*this).context_.base, InspectorIsolateData::isolate(data));
        rt::local!(microtasks_scope, MicrotasksScope);
        MicrotasksScope::ctor(microtasks_scope, context, MicrotasksScope::kRunMicrotasks);
        let _microtasks_scope = rt::guard(microtasks_scope);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<MaybeLocal<Value>>(&mut Function::Call(
            Local::<Function>::op_arrow(&PersistentBase::<Function>::Get(
                &raw const (*this).client_callback_.base,
                InspectorIsolateData::isolate(data),
            )),
            context,
            Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const context))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ))];
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSimpleAsyncTask_TaskWrapper {
    pub base: TaskRunner_Task,
    pub task_: __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>,
    pub client_task_runner_: *mut TaskRunner,
    pub response_task_: __Cr_unique_ptr_Task_e37ca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSimpleAsyncTask_TaskWrapper_vtable {
    pub destroy: unsafe fn(*mut RunSimpleAsyncTask_TaskWrapper),
    pub delete: unsafe fn(*mut RunSimpleAsyncTask_TaskWrapper),
    pub is_priority_task: unsafe fn(*mut RunSimpleAsyncTask_TaskWrapper) -> bool,
    pub Run: unsafe fn(*mut RunSimpleAsyncTask_TaskWrapper, *mut InspectorIsolateData),
}

pub static RunSimpleAsyncTask_TaskWrapper_VTABLE: rt::Const<(rt::VTable<RunSimpleAsyncTask_TaskWrapper_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunSimpleAsyncTask_TaskWrapper_vtable {
            destroy: RunSimpleAsyncTask_TaskWrapper::dtor,
            delete: |p0| unsafe {
                RunSimpleAsyncTask_TaskWrapper::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: RunSimpleAsyncTask_TaskWrapper::is_priority_task,
            Run: RunSimpleAsyncTask_TaskWrapper::Run,
        },
    },));

impl RunSimpleAsyncTask_TaskWrapper {
    #[inline]
    pub unsafe fn new(
        task: *mut __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>,
        client_task_runner: *mut TaskRunner,
        mut response_task: __Cr_unique_ptr_Task_e37ca,
    ) -> Self {
        let _response_task = rt::guard(&raw mut response_task);
        let mut this = Self { base: TaskRunner_Task::new(), task_: __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_new_function_fn_ref_149b3(task), client_task_runner_: client_task_runner, response_task_: __Cr_unique_ptr_Task_e37ca::new(&raw mut response_task) };
        this.base.vptr = &raw const RunSimpleAsyncTask_TaskWrapper_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const RunSimpleAsyncTask_TaskWrapper_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Task_e37ca::__Cr_dtor_145d3(&raw mut (*this).response_task_);
        __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_dtor_2f8d3(
            &raw mut (*this).task_,
        );
        TaskRunner_Task::dtor(this as *mut TaskRunner_Task);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut InspectorIsolateData) {
        __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_call_T_const_fdabb(
            &raw const (*this).task_,
            data,
        );
        TaskRunner::Append(
            (*this).client_task_runner_,
            __Cr_unique_ptr_Task_e37ca::new(&raw mut (*this).response_task_),
        );
    }
}

impl ExecuteStringTask {
    pub unsafe fn Run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context = InspectorIsolateData::GetDefaultContext(data, (*this).context_group_id_);
        rt::local!(microtasks_scope, MicrotasksScope);
        MicrotasksScope::ctor(microtasks_scope, context, MicrotasksScope::kRunMicrotasks);
        let _microtasks_scope = rt::guard(microtasks_scope);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(ToV8String_vector_u16_ref(
                InspectorIsolateData::isolate(data),
                &raw const (*this).name_,
            )),
            (*this).line_offset_,
            (*this).column_offset_,
            true,
            -1,
            Local::<Value>::new(),
            false,
            false,
            (*this).is_module_,
            Local::<Data>::new(),
        );
        let source: Local<String_> = if vector_u16::size(&raw const (*this).expression_) != 0 {
            ToV8String_vector_u16_ref(InspectorIsolateData::isolate(data), &raw const (*this).expression_)
        } else {
            ToV8String_string_ref(InspectorIsolateData::isolate(data), &raw const (*this).expression_utf8_)
        };
        let mut scriptSource = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source,
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _scriptSource = rt::guard(&raw mut scriptSource);
        if !(*this).is_module_ {
            let mut script = Local::<Script>::new();
            if !MaybeLocal::<Script>::v8_ToLocal_T_const_756_2b9e9(
                &ScriptCompiler::Compile(
                    context,
                    &raw mut scriptSource,
                    ScriptCompiler::kNoCompileOptions,
                    ScriptCompiler::kNoCacheNoReason,
                ),
                &raw mut script,
            ) {
                return;
            }
            let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        } else {
            {
                rt::temp!(t_1, vector_u16);
                vector_u16::__Cr_ctor_T_b7b0f(t_1.p(), &raw const (*this).name_);
                InspectorIsolateData::RegisterModule(
                    data,
                    context,
                    t_1.live(),
                    &raw mut scriptSource,
                    (*this).evaluate_,
                );
            }
        }
    }
}

impl ExecuteWrappedStringTask {
    pub unsafe fn Run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context = InspectorIsolateData::GetDefaultContext(data, (*this).context_group_id_);
        rt::local!(microtasks_scope, MicrotasksScope);
        MicrotasksScope::ctor(microtasks_scope, context, MicrotasksScope::kRunMicrotasks);
        let _microtasks_scope = rt::guard(microtasks_scope);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(ToV8String_vector_u16_ref(
                InspectorIsolateData::isolate(data),
                &raw const (*this).name_,
            )),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let source = ToV8String_vector_u16_ref(InspectorIsolateData::isolate(data), &raw const (*this).expression_);
        let mut scriptSource = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source,
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _scriptSource = rt::guard(&raw mut scriptSource);
        let mut function = Local::<Function>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &ScriptCompiler::CompileFunction(
                context,
                &raw mut scriptSource,
                0,
                std::ptr::null_mut::<Local<String_>>(),
                0,
                std::ptr::null_mut::<Local<Object>>(),
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ),
            &raw mut function,
        ) {
            return;
        }
        Function::Call(
            Local::<Function>::op_arrow(&raw const function),
            context,
            Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const context))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SendMessageToBackendTask {
    pub base: TaskRunner_Task,
    pub session_id_: i32,
    pub message_: vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SendMessageToBackendTask_vtable {
    pub destroy: unsafe fn(*mut SendMessageToBackendTask),
    pub delete: unsafe fn(*mut SendMessageToBackendTask),
    pub is_priority_task: unsafe fn(*mut SendMessageToBackendTask) -> bool,
    pub Run: unsafe fn(*mut SendMessageToBackendTask, *mut InspectorIsolateData),
}

pub static SendMessageToBackendTask_VTABLE: rt::Const<(rt::VTable<SendMessageToBackendTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SendMessageToBackendTask_vtable {
            destroy: SendMessageToBackendTask::dtor,
            delete: |p0| unsafe {
                SendMessageToBackendTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: SendMessageToBackendTask::is_priority_task,
            Run: SendMessageToBackendTask::Run,
        },
    },));

impl SendMessageToBackendTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SendMessageToBackendTask_VTABLE.0.0.slots as *const rt::Table;
        vector_u16::__Cr_dtor_6810b(&raw mut (*this).message_);
        TaskRunner_Task::dtor(this as *mut TaskRunner_Task);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, session_id: i32, message: *const vector_u16) {
        *(this as *mut TaskRunner_Task) = TaskRunner_Task::new();
        (*this).base.vptr = &raw const SendMessageToBackendTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).session_id_ = session_id;
        vector_u16::__Cr_ctor_T_b7b0f(&raw mut (*this).message_, message);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut InspectorIsolateData) {
        let message_view = StringView::new_u16_ptr(
            vector_u16::data(&raw mut (*this).message_),
            vector_u16::size(&raw const (*this).message_),
        );
        InspectorIsolateData::SendMessage(data, (*this).session_id_, &raw const message_view);
    }
}

#[inline]
pub unsafe fn RunAsyncTask(
    task_runner: *mut TaskRunner,
    task_name: *const StringView,
    mut task: __Cr_unique_ptr_Task_e37ca,
) {
    let _task = rt::guard(&raw mut task);
    InspectorIsolateData::AsyncTaskScheduled(
        TaskRunner::data(task_runner),
        task_name,
        task.get() as *mut rt::c_void,
        false,
    );
    TaskRunner::Append(
        task_runner,
        __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<RunAsyncTask_AsyncTask>(
            &mut rt::scoped(make_unique_AsyncTask_unique_ptr_Task_0(&raw mut task)).0,
        ),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunAsyncTask_AsyncTask {
    pub base: TaskRunner_Task,
    pub inner_: __Cr_unique_ptr_Task_e37ca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunAsyncTask_AsyncTask_vtable {
    pub destroy: unsafe fn(*mut RunAsyncTask_AsyncTask),
    pub delete: unsafe fn(*mut RunAsyncTask_AsyncTask),
    pub is_priority_task: unsafe fn(*mut RunAsyncTask_AsyncTask) -> bool,
    pub Run: unsafe fn(*mut RunAsyncTask_AsyncTask, *mut InspectorIsolateData),
}

pub static RunAsyncTask_AsyncTask_VTABLE: rt::Const<(rt::VTable<RunAsyncTask_AsyncTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunAsyncTask_AsyncTask_vtable {
            destroy: RunAsyncTask_AsyncTask::dtor,
            delete: |p0| unsafe {
                RunAsyncTask_AsyncTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: RunAsyncTask_AsyncTask::is_priority_task,
            Run: RunAsyncTask_AsyncTask::Run,
        },
    },));

impl RunAsyncTask_AsyncTask {
    #[inline]
    pub unsafe fn new(mut inner: __Cr_unique_ptr_Task_e37ca) -> Self {
        let _inner = rt::guard(&raw mut inner);
        let mut this = Self { base: TaskRunner_Task::new(), inner_: __Cr_unique_ptr_Task_e37ca::new(&raw mut inner) };
        this.base.vptr = &raw const RunAsyncTask_AsyncTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const RunAsyncTask_AsyncTask_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Task_e37ca::__Cr_dtor_145d3(&raw mut (*this).inner_);
        TaskRunner_Task::dtor(this as *mut TaskRunner_Task);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool {
        let this_1 = (*this).inner_.op_arrow();
        ((**(this_1 as *const *const TaskRunner_Task_vtable)).is_priority_task)(this_1)
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut InspectorIsolateData) {
        InspectorIsolateData::AsyncTaskStarted(data, (*this).inner_.get() as *mut rt::c_void);
        let this_1 = (*this).inner_.op_arrow();
        ((**(this_1 as *const *const TaskRunner_Task_vtable)).Run)(this_1, data);
        InspectorIsolateData::AsyncTaskFinished(data, (*this).inner_.get() as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteStringTask {
    pub base: TaskRunner_Task,
    pub expression_: vector_u16,
    pub expression_utf8_: string,
    pub name_: vector_u16,
    pub line_offset_: i32,
    pub column_offset_: i32,
    pub is_module_: bool,
    pub evaluate_: bool,
    pub context_group_id_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteStringTask_vtable {
    pub destroy: unsafe fn(*mut ExecuteStringTask),
    pub delete: unsafe fn(*mut ExecuteStringTask),
    pub is_priority_task: unsafe fn(*mut ExecuteStringTask) -> bool,
    pub Run: unsafe fn(*mut ExecuteStringTask, *mut InspectorIsolateData),
}

impl rt::Destroy for ExecuteStringTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecuteStringTask) { ExecuteStringTask::dtor(this) }
}

pub static ExecuteStringTask_VTABLE: rt::Const<(rt::VTable<ExecuteStringTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExecuteStringTask_vtable {
            destroy: ExecuteStringTask::dtor,
            delete: |p0| unsafe {
                ExecuteStringTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: ExecuteStringTask::is_priority_task,
            Run: ExecuteStringTask::Run,
        },
    },));

impl ExecuteStringTask {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        context_group_id: i32,
        expression: *const vector_u16,
        name: Local<String_>,
        line_offset: Local<Integer>,
        column_offset: Local<Integer>,
        is_module: Local<Boolean>,
        evaluate: bool,
    ) {
        *(this as *mut TaskRunner_Task) = TaskRunner_Task::new();
        (*this).base.vptr = &raw const ExecuteStringTask_VTABLE.0.0.slots as *const rt::Table;
        vector_u16::__Cr_ctor_T_b7b0f(&raw mut (*this).expression_, expression);
        string::ctor(&raw mut (*this).expression_utf8_);
        ToVector(&raw mut (*this).name_, isolate, name);
        (*this).line_offset_ = Int32::Value(Local::<Int32>::op_arrow(&line_offset.v8_As_const_432_fa655::<Int32>()));
        (*this).column_offset_ =
            Int32::Value(Local::<Int32>::op_arrow(&column_offset.v8_As_const_432_fa655::<Int32>()));
        (*this).is_module_ = Boolean::Value(Local::<Boolean>::op_arrow(&raw const is_module));
        (*this).evaluate_ = evaluate;
        (*this).context_group_id_ = context_group_id;
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, expression: *const string, context_group_id: i32) {
        *(this as *mut TaskRunner_Task) = TaskRunner_Task::new();
        (*this).base.vptr = &raw const ExecuteStringTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).expression_ = vector_u16::new();
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).expression_utf8_, expression);
        (*this).name_ = vector_u16::new();
        (*this).line_offset_ = 0;
        (*this).column_offset_ = 0;
        (*this).is_module_ = false;
        (*this).evaluate_ = true;
        (*this).context_group_id_ = context_group_id;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ExecuteStringTask_VTABLE.0.0.slots as *const rt::Table;
        vector_u16::__Cr_dtor_6810b(&raw mut (*this).name_);
        string::__Cr_dtor_8796b(&raw mut (*this).expression_utf8_);
        vector_u16::__Cr_dtor_6810b(&raw mut (*this).expression_);
        TaskRunner_Task::dtor(this as *mut TaskRunner_Task);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteWrappedStringTask {
    pub base: TaskRunner_Task,
    pub expression_: vector_u16,
    pub name_: vector_u16,
    pub context_group_id_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteWrappedStringTask_vtable {
    pub destroy: unsafe fn(*mut ExecuteWrappedStringTask),
    pub delete: unsafe fn(*mut ExecuteWrappedStringTask),
    pub is_priority_task: unsafe fn(*mut ExecuteWrappedStringTask) -> bool,
    pub Run: unsafe fn(*mut ExecuteWrappedStringTask, *mut InspectorIsolateData),
}

pub static ExecuteWrappedStringTask_VTABLE: rt::Const<(rt::VTable<ExecuteWrappedStringTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExecuteWrappedStringTask_vtable {
            destroy: ExecuteWrappedStringTask::dtor,
            delete: |p0| unsafe {
                ExecuteWrappedStringTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_priority_task: ExecuteWrappedStringTask::is_priority_task,
            Run: ExecuteWrappedStringTask::Run,
        },
    },));

impl ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        context_group_id: i32,
        expression: *const vector_u16,
        name: Local<String_>,
    ) {
        *(this as *mut TaskRunner_Task) = TaskRunner_Task::new();
        (*this).base.vptr = &raw const ExecuteWrappedStringTask_VTABLE.0.0.slots as *const rt::Table;
        vector_u16::__Cr_ctor_T_b7b0f(&raw mut (*this).expression_, expression);
        ToVector(&raw mut (*this).name_, isolate, name);
        (*this).context_group_id_ = context_group_id;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ExecuteWrappedStringTask_VTABLE.0.0.slots as *const rt::Table;
        vector_u16::__Cr_dtor_6810b(&raw mut (*this).name_);
        vector_u16::__Cr_dtor_6810b(&raw mut (*this).expression_);
        TaskRunner_Task::dtor(this as *mut TaskRunner_Task);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTask {
    pub base: TaskRunner_Task,
    pub function_: Global<Function>,
    pub context_group_id_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutTask_vtable {
    pub destroy: unsafe fn(*mut SetTimeoutTask),
    pub delete: unsafe fn(*mut SetTimeoutTask),
    pub is_priority_task: unsafe fn(*mut SetTimeoutTask) -> bool,
    pub Run: unsafe fn(*mut SetTimeoutTask, *mut InspectorIsolateData),
}

pub static SetTimeoutTask_VTABLE: rt::Const<(rt::VTable<SetTimeoutTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetTimeoutTask_vtable {
        destroy: SetTimeoutTask::dtor,
        delete: |p0| unsafe {
            SetTimeoutTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: SetTimeoutTask::is_priority_task,
        Run: SetTimeoutTask::Run,
    },
},));

impl SetTimeoutTask {
    #[inline]
    pub unsafe fn new(context_group_id: i32, isolate: *mut Isolate, function: Local<Function>) -> Self {
        let mut this = Self {
            base: TaskRunner_Task::new(),
            function_: Global::<Function>::new_Isolate_ptr_T_367(isolate, function),
            context_group_id_: context_group_id,
        };
        this.base.vptr = &raw const SetTimeoutTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SetTimeoutTask_VTABLE.0.0.slots as *const rt::Table;
        Global::<Function>::dtor(&raw mut (*this).function_);
        TaskRunner_Task::dtor(this as *mut TaskRunner_Task);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context = InspectorIsolateData::GetDefaultContext(data, (*this).context_group_id_);
        rt::local!(microtasks_scope, MicrotasksScope);
        MicrotasksScope::ctor(microtasks_scope, context, MicrotasksScope::kRunMicrotasks);
        let _microtasks_scope = rt::guard(microtasks_scope);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let function =
            PersistentBase::<Function>::Get(&raw const (*this).function_.base, InspectorIsolateData::isolate(data));
        let result = Function::Call(
            Local::<Function>::op_arrow(&raw const function),
            context,
            Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const context))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutExtension {
    pub base: InspectorIsolateData_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetTimeoutExtension_vtable {
    pub destroy: unsafe fn(*mut SetTimeoutExtension),
    pub delete: unsafe fn(*mut SetTimeoutExtension),
    pub Run: unsafe fn(*mut SetTimeoutExtension, *mut Isolate, usize),
}

pub static SetTimeoutExtension_VTABLE: rt::Const<(rt::VTable<SetTimeoutExtension_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetTimeoutExtension_vtable {
            destroy: SetTimeoutExtension::dtor,
            delete: |p0| unsafe {
                SetTimeoutExtension::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1, p2| unsafe { SetTimeoutExtension::Run(p0, p1, rt::same_bytes(p2)) },
        },
    },));

impl SetTimeoutExtension {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: InspectorIsolateData_SetupGlobalTask::new() };
        this.base.vptr = &raw const SetTimeoutExtension_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InspectorIsolateData_SetupGlobalTask::dtor(this as *mut InspectorIsolateData_SetupGlobalTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, isolate: *mut Isolate, global: Local<ObjectTemplate>) {
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Local::<Name>::new_T_373::<String_>(ToV8String(isolate, c"setTimeout".as_ptr())),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::SetTimeout),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
    }

    #[inline]
    pub unsafe fn SetTimeout(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::Length(info) != 2
            || !Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
            || (!Value::IsFunction(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
                && !Value::IsString(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0))))
            || Number::Value(Local::<Number>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)
                .v8_As_const_432_fa655::<Number>(),
            )) != 0.0
        {
            return;
        }
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let context = Isolate::GetCurrentContext(isolate);
        let data = InspectorIsolateData::FromContext(context);
        let context_group_id = InspectorIsolateData::GetContextGroupId(data, context);
        let task_name: *const i8 = c"setTimeout".as_ptr();
        let task_name_view = StringView::new_u8_ptr(task_name as *const u8, rt::strlen(task_name));
        if Value::IsFunction(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
        {
            RunAsyncTask(
                InspectorIsolateData::task_runner(data),
                &raw const task_name_view,
                __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<SetTimeoutTask>(
                    &mut rt::scoped(make_unique_T_712::<SetTimeoutTask>(SetTimeoutTask::new(
                        context_group_id,
                        isolate,
                        Local::<Function>::v8_Cast_T_416_d5435::<Value>(FunctionCallbackInfo::<Value>::op_index::<
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                        >(info, 0)),
                    )))
                    .0,
                ),
            );
        } else {
            {
                rt::temp!(t_1, vector_u16);
                rt::temp!(t_7, unique_ptr_ExecuteStringTask);
                RunAsyncTask(
                    InspectorIsolateData::task_runner(data),
                    &raw const task_name_view,
                    __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<ExecuteStringTask>({
                        ToVector(
                            t_1.p(),
                            isolate,
                            FunctionCallbackInfo::<Value>::op_index::<
                                {
                                    FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex
                                },
                                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                            >(info, 0)
                            .v8_As_const_432_fa655::<String_>(),
                        );
                        let p_2 = t_1.live();
                        let a_3 = String_::Empty(isolate);
                        let a_4 = Integer::New(isolate, 0);
                        let a_5 = Integer::New(isolate, 0);
                        let a_6 = Boolean::New(isolate, false);
                        *t_7.p() = make_unique_ExecuteStringTask_0_Isolate_ptr(
                            isolate,
                            context_group_id,
                            p_2,
                            a_3,
                            a_4,
                            a_5,
                            a_6,
                            true,
                        );
                        t_7.live()
                    }),
                );
            }
        }
    }
}
