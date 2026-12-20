// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/task-runner.cc, test/inspector/task-runner.h

use crate::imports::stderr;
use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::Message;
use crate::include::v8_primitive::{String_, String__Utf8Value};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_e37ca, unique_ptr_InspectorIsolateData};
use crate::lib::__vector::vector::vector_unique_ptr_SetupGlobalTask;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::src::utils::locked_queue::LockedQueue;
use crate::test_::inspector::isolate_data::{InspectorIsolateData, WithInspector};

pub unsafe fn ReportUncaughtException(isolate: *mut Isolate, try_catch: *const TryCatch) {
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(message, basic_string<i8>);
    {
        let mut t_2 = rt::room!(Local<Message>);
        rt::temp!(t_1, String__Utf8Value);
        String__Utf8Value::ctor(
            t_1.p(),
            isolate,
            Local::<Value>::new_T_373::<String_>(Message::Get(Local::<Message>::op_arrow({
                t_2 = TryCatch::Message(try_catch);
                &raw const t_2
            }))),
        );
        <basic_string<i8>>::ctor_0(message, String__Utf8Value::op_deref(t_1.live()), rt::zeroed!(allocator<i8>));
    }
    let _message = rt::guard(message);
    let line = Maybe::<i32>::v8_FromJust_d919d(&mut Message::GetLineNumber(
        Local::<Message>::op_arrow(&TryCatch::Message(try_catch)),
        Isolate::GetCurrentContext(isolate),
    ));
    rt::local!(source_line, basic_string<i8>);
    {
        let mut t_4 = rt::room!(Local<Message>);
        let mut t_5 = rt::room!(MaybeLocal<String_>);
        rt::temp!(t_3, String__Utf8Value);
        String__Utf8Value::ctor(
            t_3.p(),
            isolate,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked({
                t_4 = TryCatch::Message(try_catch);
                t_5 = Message::GetSourceLine(
                    Local::<Message>::op_arrow(&raw const t_4),
                    Isolate::GetCurrentContext(isolate),
                );
                &raw mut t_5
            })),
        );
        <basic_string<i8>>::ctor_0(source_line, String__Utf8Value::op_deref(t_3.live()), rt::zeroed!(allocator<i8>));
    }
    let _source_line = rt::guard(source_line);
    rt::fprintf(
        *stderr.p(),
        c"Unhandled exception: %s @%s[%d]\n".as_ptr(),
        rt::va!(<basic_string<i8>>::__Cr_data_2ff9e(message), <basic_string<i8>>::__Cr_data_2ff9e(source_line), line),
    );
}

impl TaskRunner {
    pub unsafe fn ctor(
        this: *mut Self,
        setup_global_tasks: *mut vector_unique_ptr_SetupGlobalTask,
        catch_exceptions: CatchExceptions,
        ready_semaphore: *mut Semaphore,
        startup_data: *mut StartupData,
        with_inspector: WithInspector,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"Task Runner".as_ptr(), 0));
        (*this).base.vptr = &raw const TaskRunner_VTABLE.0.0.slots as *const rt::Table;
        (*this).setup_global_tasks_ = vector_unique_ptr_SetupGlobalTask::__Cr_new_T_8c437(setup_global_tasks);
        (*this).startup_data_ = startup_data;
        (*this).with_inspector_ = with_inspector;
        (*this).catch_exceptions_ = catch_exceptions;
        (*this).ready_semaphore_ = ready_semaphore;
        (*this).data_ = unique_ptr_InspectorIsolateData::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        LockedQueue::<__Cr_unique_ptr_Task_e37ca>::internal_ctor_72ca5(&raw mut (*this).queue_);
        LockedQueue::<__Cr_unique_ptr_Task_e37ca>::internal_ctor_72ca5(&raw mut (*this).deferred_queue_);
        Semaphore::ctor(&raw mut (*this).process_queue_semaphore_, 0);
        (*this).nested_loop_count_ = 0;
        (*this).is_terminated_ = atomic_i32::__Cr_new_T_c444d(0);
        rt::check!(Thread::Start(this as *mut Thread), V8_Fatal, c"Start()");
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TaskRunner_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).process_queue_semaphore_);
        LockedQueue::<__Cr_unique_ptr_Task_e37ca>::internal_dtor_1b6aa(&raw mut (*this).deferred_queue_);
        LockedQueue::<__Cr_unique_ptr_Task_e37ca>::internal_dtor_1b6aa(&raw mut (*this).queue_);
        unique_ptr_InspectorIsolateData::__Cr_dtor_951ab(&raw mut (*this).data_);
        vector_unique_ptr_SetupGlobalTask::__Cr_dtor_5a7db(&raw mut (*this).setup_global_tasks_);
        Thread::dtor(this as *mut Thread);
    }

    /// Thread implementation.
    pub unsafe fn Run(this: *mut Self) {
        {
            rt::temp!(t_2, vector_unique_ptr_SetupGlobalTask);
            let p_1 = rt::operator_new(size_of::<InspectorIsolateData>()) as *mut InspectorIsolateData;
            *t_2.p() = vector_unique_ptr_SetupGlobalTask::__Cr_new_T_8c437(&raw mut (*this).setup_global_tasks_);
            InspectorIsolateData::ctor(p_1, this, t_2.live(), (*this).startup_data_, (*this).with_inspector_);
            unique_ptr_InspectorIsolateData::reset_InspectorIsolateData_ptr(&raw mut (*this).data_, p_1);
        }
        if !(*this).ready_semaphore_.is_null() {
            Semaphore::Signal((*this).ready_semaphore_);
        }
        Self::RunMessageLoop(this, false);
    }

    /// Should be called from the same thread and only from task.
    pub unsafe fn RunMessageLoop(this: *mut Self, only_protocol: bool) {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(Self::isolate(this)));
        (*this).nested_loop_count_ = (*this).nested_loop_count_.wrapping_add(1);
        let loop_number = (*this).nested_loop_count_;
        while (*this).nested_loop_count_ == loop_number
            && <__Cr___atomic_base_65f19<i32>>::to_i32(&raw const (*this).is_terminated_.base.base) == 0
            && !Isolate::IsExecutionTerminating(Self::isolate(this))
        {
            let mut task = Self::GetNext(this, only_protocol);
            let _task = rt::guard(&raw mut task);
            if !task.to_bool() {
                return;
            }
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(try_catch, Self::isolate(this));
            let _try_catch = rt::guard(try_catch);
            if (*this).catch_exceptions_ == kStandardPropagateUncaughtExceptions {
                TryCatch::SetVerbose(try_catch, true);
            }
            let this_1 = task.op_arrow();
            ((**(this_1 as *const *const TaskRunner_Task_vtable)).Run)(this_1, (*this).data_.get());
            if (*this).catch_exceptions_ == kFailOnUncaughtExceptions
                && TryCatch::HasCaught(try_catch)
                && !TryCatch::HasTerminated(try_catch)
            {
                ReportUncaughtException(Self::isolate(this), try_catch);
                OS::ExitProcess(0);
            }
            TryCatch::Reset(try_catch);
            __Cr_unique_ptr_Task_e37ca::__Cr_reset_Task_ptr_4bd76(
                &raw mut task,
                std::ptr::null_mut::<TaskRunner_Task>(),
            );
            // Also pump isolate's foreground task queue to ensure progress.
            // This can be removed once https://crbug.com/v8/10747 is fixed.
            // TODO(10748): Enable --stress-incremental-marking after the existing
            // tests are fixed.
            if !(*v8_flags.p()).stress_incremental_marking.to_bool()
                && !Isolate::IsExecutionTerminating(Self::isolate(this))
            {
                while PumpMessageLoop(
                    V8::GetCurrentPlatform(),
                    Self::isolate(this),
                    if Isolate::HasPendingBackgroundTasks(Self::isolate(this)) {
                        message_loop_behavior::kWaitForWork
                    } else {
                        message_loop_behavior::kDoNotWait
                    },
                ) {}
            }
        }
    }
}

pub unsafe fn RunMessageLoopInInterrupt(isolate: *mut Isolate, task_runner: *mut rt::c_void) {
    let runner = task_runner as *mut TaskRunner;
    TaskRunner::RunMessageLoop(runner, true);
}

impl TaskRunner {
    pub unsafe fn InterruptForMessages(this: *mut Self) {
        Isolate::RequestInterrupt(Self::isolate(this), Some(RunMessageLoopInInterrupt), this as *mut rt::c_void);
    }

    pub unsafe fn QuitMessageLoop(this: *mut Self) {
        (*this).nested_loop_count_ = (*this).nested_loop_count_.wrapping_sub(1);
    }

    pub unsafe fn Append(this: *mut Self, mut task: __Cr_unique_ptr_Task_e37ca) {
        let _task = rt::guard(&raw mut task);
        LockedQueue::<__Cr_unique_ptr_Task_e37ca>::Enqueue_unique_ptr_Task(
            &raw mut (*this).queue_,
            __Cr_unique_ptr_Task_e37ca::new(&raw mut task),
        );
        Semaphore::Signal(&raw mut (*this).process_queue_semaphore_);
    }

    pub unsafe fn Terminate(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(&raw mut (*this).is_terminated_.base, 0);
        Isolate::TerminateExecution(Self::isolate(this));
        Semaphore::Signal(&raw mut (*this).process_queue_semaphore_);
    }

    pub unsafe fn GetNext(this: *mut Self, only_protocol: bool) -> __Cr_unique_ptr_Task_e37ca {
        loop {
            if <__Cr___atomic_base_65f19<i32>>::to_i32(&raw const (*this).is_terminated_.base.base) != 0 {
                return __Cr_unique_ptr_Task_e37ca::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if only_protocol {
                let mut task = __Cr_unique_ptr_Task_e37ca::new_157();
                let _task = rt::guard(&raw mut task);
                if LockedQueue::<__Cr_unique_ptr_Task_e37ca>::Dequeue_unique_ptr_Task_ptr(
                    &raw mut (*this).queue_,
                    &raw mut task,
                ) {
                    let this_1 = task.op_arrow();
                    if ((**(this_1 as *const *const TaskRunner_Task_vtable)).is_priority_task)(this_1) {
                        core::mem::forget(_task);
                        return task;
                    }
                    LockedQueue::<__Cr_unique_ptr_Task_e37ca>::Enqueue_unique_ptr_Task(
                        &raw mut (*this).deferred_queue_,
                        __Cr_unique_ptr_Task_e37ca::new(&raw mut task),
                    );
                }
            } else {
                let mut task = __Cr_unique_ptr_Task_e37ca::new_157();
                let _task_2 = rt::guard(&raw mut task);
                if LockedQueue::<__Cr_unique_ptr_Task_e37ca>::Dequeue_unique_ptr_Task_ptr(
                    &raw mut (*this).deferred_queue_,
                    &raw mut task,
                ) {
                    core::mem::forget(_task_2);
                    return task;
                }
                if LockedQueue::<__Cr_unique_ptr_Task_e37ca>::Dequeue_unique_ptr_Task_ptr(
                    &raw mut (*this).queue_,
                    &raw mut task,
                ) {
                    core::mem::forget(_task_2);
                    return task;
                }
            }
            LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_aaeb7(
                crate::src::execution::isolate::Isolate::main_thread_local_heap(
                    Self::isolate(this) as *mut crate::src::execution::isolate::Isolate
                ),
                TaskRunner_GetNext_Lambda { this_: this },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunner_GetNext_Lambda {
    pub this_: *mut TaskRunner,
}

impl TaskRunner_GetNext_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::Wait(&raw mut (*(*this).this_).process_queue_semaphore_); }
}

pub type CatchExceptions = u32;
pub const kFailOnUncaughtExceptions: CatchExceptions = 0;
pub const kStandardPropagateUncaughtExceptions: CatchExceptions = 1;
pub const kSuppressUncaughtExceptions: CatchExceptions = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunner {
    pub base: Thread,
    pub setup_global_tasks_: vector_unique_ptr_SetupGlobalTask,
    pub startup_data_: *mut StartupData,
    pub with_inspector_: WithInspector,
    pub catch_exceptions_: CatchExceptions,
    pub ready_semaphore_: *mut Semaphore,
    pub data_: unique_ptr_InspectorIsolateData,
    /// deferred_queue_ combined with queue_ (in this order) have all tasks in the
    /// correct order. Sometimes we skip non-protocol tasks by moving them from
    /// queue_ to deferred_queue_.
    pub queue_: LockedQueue<__Cr_unique_ptr_Task_e37ca>,
    pub deferred_queue_: LockedQueue<__Cr_unique_ptr_Task_e37ca>,
    pub process_queue_semaphore_: Semaphore,
    pub nested_loop_count_: i32,
    pub is_terminated_: atomic_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunner_vtable {
    pub destroy: unsafe fn(*mut TaskRunner),
    pub delete: unsafe fn(*mut TaskRunner),
    pub Run: unsafe fn(*mut TaskRunner),
    pub NotifyStartedAndDispatch: unsafe fn(*mut TaskRunner),
    pub Dispatch: unsafe fn(*mut TaskRunner),
}

impl rt::Destroy for TaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut TaskRunner) { TaskRunner::dtor(this) }
}

pub static TaskRunner_VTABLE: rt::Const<(rt::VTable<TaskRunner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskRunner_vtable {
        destroy: TaskRunner::dtor,
        delete: |p0| unsafe {
            TaskRunner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: TaskRunner::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunner_Task_vtable {
    pub destroy: unsafe fn(*mut TaskRunner_Task),
    pub delete: unsafe fn(*mut TaskRunner_Task),
    pub is_priority_task: unsafe fn(*mut TaskRunner_Task) -> bool,
    pub Run: unsafe fn(*mut TaskRunner_Task, *mut InspectorIsolateData),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunner_Task {
    pub vptr: *const rt::Table,
}

pub static TaskRunner_Task_VTABLE: rt::Const<(rt::VTable<TaskRunner_Task_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskRunner_Task_vtable {
        destroy: TaskRunner_Task::dtor,
        delete: |p0| unsafe {
            TaskRunner_Task::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: |p0| rt::pure_virtual(),
        Run: |p0, p1| rt::pure_virtual(),
    },
},));

impl TaskRunner_Task {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TaskRunner_Task_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl TaskRunner {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut InspectorIsolateData { (*this).data_.get() }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { InspectorIsolateData::isolate((*this).data_.op_arrow()) }
}
