// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/task-runner.cc, test/inspector/task-runner.h

use crate::imports::stderr;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::Message;
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBaseI32, AtomicBaseTrue, AtomicI32};
use crate::lib::memory::{UniquePtrInspectorIsolateData, UniquePtrTaskRunnerTask, allocator};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorSetupGlobalTask;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::utils::locked_queue::LockedQueue;
use crate::test_::inspector::isolate_data::{InspectorIsolateData, WithInspector};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CatchExceptions {
    FailOnUncaughtExceptions,
    StandardPropagateUncaughtExceptions,
    SuppressUncaughtExceptions,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunner {
    pub base: Thread,
    pub setup_global_tasks: VectorSetupGlobalTask,
    pub startup_data: *mut StartupData,
    pub with_inspector: WithInspector,
    pub catch_exceptions: CatchExceptions,
    pub ready_semaphore: *mut Semaphore,
    pub data: UniquePtrInspectorIsolateData,
    /// deferred_queue combined with queue (in this order) have all tasks in the
    /// correct order. Sometimes we skip non-protocol tasks by moving them from
    /// queue to deferred_queue.
    pub queue: LockedQueue<UniquePtrTaskRunnerTask>,
    pub deferred_queue: LockedQueue<UniquePtrTaskRunnerTask>,
    pub process_queue_semaphore: Semaphore,
    pub nested_loop_count: i32,
    pub is_terminated: AtomicI32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunnerTask {
    pub vptr: *const rt::Table,
}

impl TaskRunnerTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunnerTaskVtable {
    pub destroy: unsafe fn(*mut TaskRunnerTask),
    pub delete: unsafe fn(*mut TaskRunnerTask),
    pub is_priority_task: unsafe fn(*mut TaskRunnerTask) -> bool,
    pub run: unsafe fn(*mut TaskRunnerTask, *mut InspectorIsolateData),
}

impl TaskRunnerTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TASK_RUNNER_TASK_VTABLE.0.0.slots as *const rt::Table } }
}

pub static TASK_RUNNER_TASK_VTABLE: rt::Const<(rt::VTable<TaskRunnerTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskRunnerTaskVtable {
        destroy: TaskRunnerTask::destroy,
        delete: |p0| unsafe {
            TaskRunnerTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: |p0| rt::pure_virtual(),
        run: |p0, p1| rt::pure_virtual(),
    },
},));

impl TaskRunner {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut InspectorIsolateData { (*this).data.get() }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { InspectorIsolateData::isolate((*this).data.arrow()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunnerVtable {
    pub destroy: unsafe fn(*mut TaskRunner),
    pub delete: unsafe fn(*mut TaskRunner),
    pub run: unsafe fn(*mut TaskRunner),
    pub notify_started_and_dispatch: unsafe fn(*mut TaskRunner),
    pub dispatch: unsafe fn(*mut TaskRunner),
}

impl rt::Destroy for TaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut TaskRunner) { TaskRunner::destroy(this) }
}

pub static TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<TaskRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskRunnerVtable {
        destroy: TaskRunner::destroy,
        delete: |p0| unsafe {
            TaskRunner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: TaskRunner::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

pub unsafe fn report_uncaught_exception(isolate: *mut Isolate, try_catch: *const TryCatch) {
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(message, basic_string<i8>);
    {
        let mut t = rt::room!(Local<Message>);
        rt::temp!(t_2, Utf8Value);
        Utf8Value::construct(
            t_2.p(),
            isolate,
            Local::<Value>::from_local(Message::get(Local::<Message>::arrow({
                t = TryCatch::message(try_catch);
                &raw const t
            }))),
        );
        <basic_string<i8>>::construct_with_s(message, Utf8Value::deref(t_2.live()), rt::zeroed!(allocator<i8>));
    }
    let _message = rt::guard(message);
    let line = Maybe::<i32>::from_just_mut(&mut Message::get_line_number(
        Local::<Message>::arrow(&TryCatch::message(try_catch)),
        Isolate::get_current_context(isolate),
    ));
    rt::local!(source_line, basic_string<i8>);
    {
        let mut t = rt::room!(Local<Message>);
        let mut t_2 = rt::room!(MaybeLocal<String>);
        rt::temp!(t_3, Utf8Value);
        Utf8Value::construct(
            t_3.p(),
            isolate,
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked({
                t = TryCatch::message(try_catch);
                t_2 = Message::get_source_line(
                    Local::<Message>::arrow(&raw const t),
                    Isolate::get_current_context(isolate),
                );
                &raw mut t_2
            })),
        );
        <basic_string<i8>>::construct_with_s(source_line, Utf8Value::deref(t_3.live()), rt::zeroed!(allocator<i8>));
    }
    let _source_line = rt::guard(source_line);
    rt::fprintf(
        *stderr.p(),
        c"Unhandled exception: %s @%s[%d]\n".as_ptr(),
        rt::va!(<basic_string<i8>>::data_mut(message), <basic_string<i8>>::data_mut(source_line), line),
    );
}

impl TaskRunner {
    pub unsafe fn construct(
        this: *mut Self,
        setup_global_tasks: *mut VectorSetupGlobalTask,
        catch_exceptions: CatchExceptions,
        ready_semaphore: *mut Semaphore,
        startup_data: *mut StartupData,
        with_inspector: WithInspector,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"Task Runner".as_ptr(), 0));
        (*this).base.vptr = &raw const TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        (*this).setup_global_tasks = VectorSetupGlobalTask::new_move(setup_global_tasks);
        (*this).startup_data = startup_data;
        (*this).with_inspector = with_inspector;
        (*this).catch_exceptions = catch_exceptions;
        (*this).ready_semaphore = ready_semaphore;
        (*this).data = UniquePtrInspectorIsolateData::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        LockedQueue::<UniquePtrTaskRunnerTask>::construct(&raw mut (*this).queue);
        LockedQueue::<UniquePtrTaskRunnerTask>::construct(&raw mut (*this).deferred_queue);
        Semaphore::construct(&raw mut (*this).process_queue_semaphore, 0);
        (*this).nested_loop_count = 0;
        (*this).is_terminated = AtomicI32::from_d(0);
        check!(Thread::start(this as *mut Thread), c"Start()");
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::destroy(&raw mut (*this).process_queue_semaphore);
        LockedQueue::<UniquePtrTaskRunnerTask>::destroy(&raw mut (*this).deferred_queue);
        LockedQueue::<UniquePtrTaskRunnerTask>::destroy(&raw mut (*this).queue);
        UniquePtrInspectorIsolateData::destroy::<(), (), ()>(&raw mut (*this).data);
        VectorSetupGlobalTask::destroy_2(&raw mut (*this).setup_global_tasks);
        Thread::destroy(this as *mut Thread);
    }

    /// Thread implementation.
    pub unsafe fn run(this: *mut Self) {
        {
            rt::temp!(t, VectorSetupGlobalTask);
            let p = rt::operator_new(size_of::<InspectorIsolateData>()) as *mut InspectorIsolateData;
            *t.p() = VectorSetupGlobalTask::new_move(&raw mut (*this).setup_global_tasks);
            InspectorIsolateData::construct(p, this, t.live(), (*this).startup_data, (*this).with_inspector);
            UniquePtrInspectorIsolateData::reset_inspector_isolate_data(&raw mut (*this).data, p);
        }
        if !(*this).ready_semaphore.is_null() {
            Semaphore::signal((*this).ready_semaphore);
        }
        Self::run_message_loop(this, false);
    }

    /// Should be called from the same thread and only from task.
    pub unsafe fn run_message_loop(this: *mut Self, only_protocol: bool) {
        let _isolate_scope = rt::scoped(IsolateScope::new(Self::isolate(this)));
        (*this).nested_loop_count = (*this).nested_loop_count.wrapping_add(1);
        let loop_number = (*this).nested_loop_count;
        while (*this).nested_loop_count == loop_number
            && AtomicBaseI32::to_i32(&raw const (*this).is_terminated.base.base) == 0
            && !Isolate::is_execution_terminating(Self::isolate(this))
        {
            rt::scoped!(UniquePtrTaskRunnerTask, task = Self::get_next(this, only_protocol));
            if !task.to_bool() {
                return;
            }
            rt::object!(try_catch = TryCatch::construct(Self::isolate(this)));
            if matches!((*this).catch_exceptions, CatchExceptions::StandardPropagateUncaughtExceptions) {
                TryCatch::set_verbose(try_catch, true);
            }
            let object = task.arrow();
            ((**(object as *const *const TaskRunnerTaskVtable)).run)(object, (*this).data.get());
            if matches!((*this).catch_exceptions, CatchExceptions::FailOnUncaughtExceptions)
                && TryCatch::has_caught(try_catch)
                && !TryCatch::has_terminated(try_catch)
            {
                report_uncaught_exception(Self::isolate(this), try_catch);
                OS::exit_process(0);
            }
            TryCatch::reset(try_catch);
            UniquePtrTaskRunnerTask::reset_task_runner_task(&raw mut task, std::ptr::null_mut::<TaskRunnerTask>());
            // Also pump isolate's foreground task queue to ensure progress.
            // This can be removed once https://crbug.com/v8/10747 is fixed.
            // TODO(10748): Enable --stress-incremental-marking after the existing
            // tests are fixed.
            if !(*V8_FLAGS.p()).stress_incremental_marking.to_bool()
                && !Isolate::is_execution_terminating(Self::isolate(this))
            {
                while pump_message_loop(
                    V8::get_current_platform(),
                    Self::isolate(this),
                    if Isolate::has_pending_background_tasks(Self::isolate(this)) {
                        MessageLoopBehavior::WaitForWork
                    } else {
                        MessageLoopBehavior::DoNotWait
                    },
                ) {}
            }
        }
    }
}

pub unsafe fn run_message_loop_in_interrupt(isolate: *mut Isolate, task_runner: *mut rt::c_void) {
    let runner = task_runner as *mut TaskRunner;
    TaskRunner::run_message_loop(runner, true);
}

impl TaskRunner {
    pub unsafe fn interrupt_for_messages(this: *mut Self) {
        Isolate::request_interrupt(Self::isolate(this), Some(run_message_loop_in_interrupt), this as *mut rt::c_void);
    }

    pub unsafe fn quit_message_loop(this: *mut Self) {
        (*this).nested_loop_count = (*this).nested_loop_count.wrapping_sub(1);
    }

    pub unsafe fn append(this: *mut Self, mut task: UniquePtrTaskRunnerTask) {
        let _task = rt::guard(&raw mut task);
        LockedQueue::<UniquePtrTaskRunnerTask>::enqueue_unique_ptr(
            &raw mut (*this).queue,
            UniquePtrTaskRunnerTask::new_move(&raw mut task),
        );
        Semaphore::signal(&raw mut (*this).process_queue_semaphore);
    }

    pub unsafe fn terminate(this: *mut Self) {
        AtomicBaseTrue::<i32>::post_inc(&raw mut (*this).is_terminated.base, 0);
        Isolate::terminate_execution(Self::isolate(this));
        Semaphore::signal(&raw mut (*this).process_queue_semaphore);
    }

    pub unsafe fn get_next(this: *mut Self, only_protocol: bool) -> UniquePtrTaskRunnerTask {
        loop {
            if AtomicBaseI32::to_i32(&raw const (*this).is_terminated.base.base) != 0 {
                return UniquePtrTaskRunnerTask::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if only_protocol {
                let mut task = UniquePtrTaskRunnerTask::new();
                let _task = rt::guard(&raw mut task);
                if LockedQueue::<UniquePtrTaskRunnerTask>::dequeue(&raw mut (*this).queue, &raw mut task) {
                    let object = task.arrow();
                    if ((**(object as *const *const TaskRunnerTaskVtable)).is_priority_task)(object) {
                        core::mem::forget(_task);
                        return task;
                    }
                    LockedQueue::<UniquePtrTaskRunnerTask>::enqueue_unique_ptr(
                        &raw mut (*this).deferred_queue,
                        UniquePtrTaskRunnerTask::new_move(&raw mut task),
                    );
                }
            } else {
                let mut task = UniquePtrTaskRunnerTask::new();
                let _task = rt::guard(&raw mut task);
                if LockedQueue::<UniquePtrTaskRunnerTask>::dequeue(&raw mut (*this).deferred_queue, &raw mut task) {
                    core::mem::forget(_task);
                    return task;
                }
                if LockedQueue::<UniquePtrTaskRunnerTask>::dequeue(&raw mut (*this).queue, &raw mut task) {
                    core::mem::forget(_task);
                    return task;
                }
            }
            LocalHeap::execute_while_parked::<GetNextClosure>(
                isolate::Isolate::main_thread_local_heap(Self::isolate(this) as *mut isolate::Isolate),
                GetNextClosure { this_: this },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNextClosure {
    pub this_: *mut TaskRunner,
}

impl GetNextClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::wait(&raw mut (*(*this).this_).process_queue_semaphore); }
}

impl Call_2 for GetNextClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { GetNextClosure::call(this) }
}
