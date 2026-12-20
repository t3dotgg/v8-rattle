// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-worker-threads-task-runner.cc, src/libplatform/default-worker-threads-task-runner.h

use crate::include::v8_platform::{TaskRunner, Task_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_IdleTask};
use crate::lib::__vector::vector::{vector_WorkerThread_ptr, vector_unique_ptr_WorkerThread};
use crate::lib::queue::queue_unique_ptr_Task;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, Thread_Options, Thread_Priority};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_WorkerThread_0;
use crate::src::libplatform::delayed_task_queue::{DelayedTaskQueue, DelayedTaskQueue_MaybeNextTask};

impl DefaultWorkerThreadsTaskRunner {
    pub unsafe fn ctor(
        this: *mut Self,
        thread_pool_size: u32,
        time_function: Option<unsafe fn() -> f64>,
        priority: Thread_Priority,
    ) {
        *(this as *mut TaskRunner) = TaskRunner::new();
        (*this).base.vptr = &raw const DefaultWorkerThreadsTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        (*this).terminated_ = false;
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).idle_threads_ = vector_WorkerThread_ptr::new();
        (*this).thread_pool_ = vector_unique_ptr_WorkerThread::new();
        DelayedTaskQueue::ctor(&raw mut (*this).queue_, time_function);
        (*this).task_queue_ = queue_unique_ptr_Task::new();
        (*this).time_function_ = time_function;
        for _ in 0..thread_pool_size {
            vector_unique_ptr_WorkerThread::__Cr_push_back_T_73067(
                &raw mut (*this).thread_pool_,
                &mut rt::scoped(make_unique_WorkerThread_0(this, priority)).0,
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultWorkerThreadsTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        queue_unique_ptr_Task::__Cr_dtor_85011(&raw mut (*this).task_queue_);
        DelayedTaskQueue::dtor(&raw mut (*this).queue_);
        vector_unique_ptr_WorkerThread::__Cr_dtor_823b8(&raw mut (*this).thread_pool_);
        vector_WorkerThread_ptr::__Cr_dtor_6810b(&raw mut (*this).idle_threads_);
        Mutex::dtor(&raw mut (*this).lock_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }

    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 { rt::known((*this).time_function_)() }

    pub unsafe fn Terminate(this: *mut Self) {
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
            (*this).terminated_ = true;
            DelayedTaskQueue::Terminate(&raw mut (*this).queue_);
            vector_WorkerThread_ptr::__Cr_clear_b473f(&raw mut (*this).idle_threads_);
        }
        // Clearing the thread pool lets all worker threads join.
        vector_unique_ptr_WorkerThread::__Cr_clear_f7412(&raw mut (*this).thread_pool_);
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        if (*this).terminated_ {
            return;
        }
        DelayedTaskQueue::Append(&raw mut (*this).queue_, __Cr_unique_ptr_Task_abff1::new(&raw mut task));
        if !vector_WorkerThread_ptr::empty(&raw const (*this).idle_threads_) {
            DefaultWorkerThreadsTaskRunner_WorkerThread::Notify(*vector_WorkerThread_ptr::back(
                &raw mut (*this).idle_threads_,
            ));
            vector_WorkerThread_ptr::__Cr_pop_back_a6347(&raw mut (*this).idle_threads_);
        }
    }

    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        if (*this).terminated_ {
            return;
        }
        DelayedTaskQueue::AppendDelayed(
            &raw mut (*this).queue_,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            delay_in_seconds,
        );
        if !vector_WorkerThread_ptr::empty(&raw const (*this).idle_threads_) {
            DefaultWorkerThreadsTaskRunner_WorkerThread::Notify(*vector_WorkerThread_ptr::back(
                &raw mut (*this).idle_threads_,
            ));
            vector_WorkerThread_ptr::__Cr_pop_back_a6347(&raw mut (*this).idle_threads_);
        }
    }

    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        // There are no idle worker tasks.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool {
        // There are no idle worker tasks.
        false
    }
}

impl DefaultWorkerThreadsTaskRunner_WorkerThread {
    pub unsafe fn ctor(this: *mut Self, runner: *mut DefaultWorkerThreadsTaskRunner, priority: Thread_Priority) {
        Thread::ctor(
            this as *mut Thread,
            &Thread_Options::new_i8_ptr_Priority_i32(
                c"V8 DefaultWorkerThreadsTaskRunner WorkerThread".as_ptr(),
                priority,
                0,
            ),
        );
        (*this).base.vptr = &raw const DefaultWorkerThreadsTaskRunner_WorkerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).runner_ = runner;
        ConditionVariable::ctor(&raw mut (*this).condition_var_);
        rt::check!(Thread::Start(this as *mut Thread), V8_Fatal, c"Start()");
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultWorkerThreadsTaskRunner_WorkerThread_VTABLE.0.0.slots as *const rt::Table;
        ConditionVariable::NotifyAll(&raw mut (*this).condition_var_);
        Thread::Join(this as *mut Thread);
        ConditionVariable::dtor(&raw mut (*this).condition_var_);
        Thread::dtor(this as *mut Thread);
    }

    /// This thread attempts to get tasks in a loop from |runner_| and run them.
    pub unsafe fn Run(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).runner_).lock_));
        loop {
            let mut next_task = DelayedTaskQueue::TryGetNext(&raw mut (*(*this).runner_).queue_);
            let _next_task = rt::guard(&raw mut next_task);
            match next_task.state {
                DelayedTaskQueue_MaybeNextTask::kTask => {
                    Mutex::Unlock(&raw mut (*(*this).runner_).lock_);
                    let this_1 = next_task.task.op_arrow();
                    ((**(this_1 as *const *const Task_vtable)).Run)(this_1);
                    Mutex::Lock(&raw mut (*(*this).runner_).lock_);
                }
                DelayedTaskQueue_MaybeNextTask::kTerminated => return,
                DelayedTaskQueue_MaybeNextTask::kWaitIndefinite => {
                    vector_WorkerThread_ptr::__Cr_push_back_T_780bf(&raw mut (*(*this).runner_).idle_threads_, this);
                    ConditionVariable::Wait(&raw mut (*this).condition_var_, &raw mut (*(*this).runner_).lock_);
                }
                DelayedTaskQueue_MaybeNextTask::kWaitDelayed => {
                    // WaitFor unfortunately doesn't care about our fake time and will wait
                    // the 'real' amount of time, based on whatever clock the system call
                    // uses.
                    vector_WorkerThread_ptr::__Cr_push_back_T_780bf(&raw mut (*(*this).runner_).idle_threads_, this);
                    ConditionVariable::WaitFor(
                        &raw mut (*this).condition_var_,
                        &raw mut (*(*this).runner_).lock_,
                        &raw const next_task.wait_time,
                    );
                }
                _ => {}
            }
        }
    }

    pub unsafe fn Notify(this: *mut Self) { ConditionVariable::NotifyAll(&raw mut (*this).condition_var_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut DefaultWorkerThreadsTaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const DefaultWorkerThreadsTaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const DefaultWorkerThreadsTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunner),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunner),
    pub PostTaskImpl: unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl:
        unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunner {
    pub base: TaskRunner,
    pub terminated_: bool,
    pub lock_: Mutex,
    /// Vector of idle threads -- these are pushed in LIFO order, so that the most
    /// recently active thread is the first to be reactivated.
    pub idle_threads_: vector_WorkerThread_ptr,
    pub thread_pool_: vector_unique_ptr_WorkerThread,
    /// Worker threads access this queue, so we can only destroy it after all
    /// workers stopped.
    pub queue_: DelayedTaskQueue,
    pub task_queue_: queue_unique_ptr_Task,
    pub time_function_: Option<unsafe fn() -> f64>,
}

impl rt::Destroy for DefaultWorkerThreadsTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultWorkerThreadsTaskRunner) { DefaultWorkerThreadsTaskRunner::dtor(this) }
}

pub static DefaultWorkerThreadsTaskRunner_VTABLE: rt::Const<(rt::VTable<DefaultWorkerThreadsTaskRunner_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultWorkerThreadsTaskRunner_vtable {
            IdleTasksEnabled: DefaultWorkerThreadsTaskRunner::IdleTasksEnabled,
            NonNestableTasksEnabled: |p0| unsafe { TaskRunner::NonNestableTasksEnabled(p0 as *const TaskRunner) },
            NonNestableDelayedTasksEnabled: |p0| unsafe {
                TaskRunner::NonNestableDelayedTasksEnabled(p0 as *const TaskRunner)
            },
            destroy: DefaultWorkerThreadsTaskRunner::dtor,
            delete: |p0| unsafe {
                DefaultWorkerThreadsTaskRunner::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PostTaskImpl: |p0, p1, p2| unsafe {
                DefaultWorkerThreadsTaskRunner::PostTaskImpl(p0, rt::same_bytes(p1), p2)
            },
            PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
                TaskRunner::PostNonNestableTaskImpl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2)
            },
            PostDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
                DefaultWorkerThreadsTaskRunner::PostDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
            },
            PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
                TaskRunner::PostNonNestableDelayedTaskImpl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2, p3)
            },
            PostIdleTaskImpl: |p0, p1, p2| unsafe {
                DefaultWorkerThreadsTaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunner_WorkerThread {
    pub base: Thread,
    pub runner_: *mut DefaultWorkerThreadsTaskRunner,
    pub condition_var_: ConditionVariable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunner_WorkerThread_vtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunner_WorkerThread),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunner_WorkerThread),
    pub Run: unsafe fn(*mut DefaultWorkerThreadsTaskRunner_WorkerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut DefaultWorkerThreadsTaskRunner_WorkerThread),
    pub Dispatch: unsafe fn(*mut DefaultWorkerThreadsTaskRunner_WorkerThread),
}

pub static DefaultWorkerThreadsTaskRunner_WorkerThread_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunner_WorkerThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunner_WorkerThread_vtable {
        destroy: DefaultWorkerThreadsTaskRunner_WorkerThread::dtor,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunner_WorkerThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DefaultWorkerThreadsTaskRunner_WorkerThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));
