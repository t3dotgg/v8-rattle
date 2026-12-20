// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-worker-threads-task-runner.cc, src/libplatform/default-worker-threads-task-runner.h

use crate::include::v8_platform::{TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{UniquePtrIdleTask, UniquePtrTask};
use crate::lib::queue::QueueTask;
use crate::lib::vector::{VectorWorkerThreadPtrAllocator, VectorWorkerThreadUniquePtrAllocator};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, ThreadOptions, ThreadPriority};
use crate::src::copies::lib::memory::make_unique_worker_thread;
use crate::src::libplatform::delayed_task_queue::{DelayedTaskQueue, MaybeNextTask};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunner {
    pub base: TaskRunner,
    pub terminated: bool,
    pub lock: Mutex,
    /// Vector of idle threads -- these are pushed in LIFO order, so that the most
    /// recently active thread is the first to be reactivated.
    pub idle_threads: VectorWorkerThreadPtrAllocator,
    pub thread_pool: VectorWorkerThreadUniquePtrAllocator,
    /// Worker threads access this queue, so we can only destroy it after all
    /// workers stopped.
    pub queue: DelayedTaskQueue,
    pub task_queue: QueueTask,
    pub time_function: Option<unsafe fn() -> f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerWorkerThread {
    pub base: Thread,
    pub runner: *mut DefaultWorkerThreadsTaskRunner,
    pub condition_var: ConditionVariable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerWorkerThreadVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
    pub run: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
    pub dispatch: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_WORKER_THREAD_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerWorkerThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerWorkerThreadVtable {
        destroy: DefaultWorkerThreadsTaskRunnerWorkerThread::destroy,
        delete: |p0| unsafe {
            DefaultWorkerThreadsTaskRunnerWorkerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DefaultWorkerThreadsTaskRunnerWorkerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut DefaultWorkerThreadsTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const DefaultWorkerThreadsTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const DefaultWorkerThreadsTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunner),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunner),
    pub post_task_impl: unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl:
        unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut DefaultWorkerThreadsTaskRunner, usize, *const SourceLocation),
}

impl rt::Destroy for DefaultWorkerThreadsTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultWorkerThreadsTaskRunner) { DefaultWorkerThreadsTaskRunner::destroy(this) }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<DefaultWorkerThreadsTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultWorkerThreadsTaskRunnerVtable {
            idle_tasks_enabled: DefaultWorkerThreadsTaskRunner::idle_tasks_enabled,
            non_nestable_tasks_enabled: |p0| unsafe { TaskRunner::non_nestable_tasks_enabled(p0 as *const TaskRunner) },
            non_nestable_delayed_tasks_enabled: |p0| unsafe {
                TaskRunner::non_nestable_delayed_tasks_enabled(p0 as *const TaskRunner)
            },
            destroy: DefaultWorkerThreadsTaskRunner::destroy,
            delete: |p0| unsafe {
                DefaultWorkerThreadsTaskRunner::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            post_task_impl: |p0, p1, p2| unsafe {
                DefaultWorkerThreadsTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2)
            },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                TaskRunner::post_non_nestable_task_impl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2)
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                DefaultWorkerThreadsTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                TaskRunner::post_non_nestable_delayed_task_impl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2, p3)
            },
            post_idle_task_impl: |p0, p1, p2| unsafe {
                DefaultWorkerThreadsTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
            },
        },
    },));

impl DefaultWorkerThreadsTaskRunner {
    pub unsafe fn construct(
        this: *mut Self,
        thread_pool_size: u32,
        time_function: Option<unsafe fn() -> f64>,
        priority: ThreadPriority,
    ) {
        *(this as *mut TaskRunner) = TaskRunner::new();
        (*this).base.vptr = &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        (*this).terminated = false;
        Mutex::construct(&raw mut (*this).lock);
        (*this).idle_threads = VectorWorkerThreadPtrAllocator::new();
        (*this).thread_pool = VectorWorkerThreadUniquePtrAllocator::new();
        DelayedTaskQueue::construct(&raw mut (*this).queue, time_function);
        (*this).task_queue = QueueTask::new();
        (*this).time_function = time_function;
        for _ in 0..thread_pool_size {
            VectorWorkerThreadUniquePtrAllocator::push_back_move(
                &raw mut (*this).thread_pool,
                &mut rt::scoped(make_unique_worker_thread(this, priority)).0,
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        QueueTask::destroy(&raw mut (*this).task_queue);
        DelayedTaskQueue::destroy(&raw mut (*this).queue);
        VectorWorkerThreadUniquePtrAllocator::destroy_2(&raw mut (*this).thread_pool);
        VectorWorkerThreadPtrAllocator::destroy(&raw mut (*this).idle_threads);
        Mutex::destroy(&raw mut (*this).lock);
        TaskRunner::destroy(this as *mut TaskRunner);
    }

    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 { rt::known((*this).time_function)() }

    pub unsafe fn terminate(this: *mut Self) {
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
            (*this).terminated = true;
            DelayedTaskQueue::terminate(&raw mut (*this).queue);
            VectorWorkerThreadPtrAllocator::clear(&raw mut (*this).idle_threads);
        }
        // Clearing the thread pool lets all worker threads join.
        VectorWorkerThreadUniquePtrAllocator::clear_2(&raw mut (*this).thread_pool);
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn post_task_impl(this: *mut Self, mut task: UniquePtrTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        if (*this).terminated {
            return;
        }
        DelayedTaskQueue::append(&raw mut (*this).queue, UniquePtrTask::new_move(&raw mut task));
        if !VectorWorkerThreadPtrAllocator::empty(&raw const (*this).idle_threads) {
            DefaultWorkerThreadsTaskRunnerWorkerThread::notify(*VectorWorkerThreadPtrAllocator::back(
                &raw mut (*this).idle_threads,
            ));
            VectorWorkerThreadPtrAllocator::pop_back(&raw mut (*this).idle_threads);
        }
    }

    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut task: UniquePtrTask,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        if (*this).terminated {
            return;
        }
        DelayedTaskQueue::append_delayed(
            &raw mut (*this).queue,
            UniquePtrTask::new_move(&raw mut task),
            delay_in_seconds,
        );
        if !VectorWorkerThreadPtrAllocator::empty(&raw const (*this).idle_threads) {
            DefaultWorkerThreadsTaskRunnerWorkerThread::notify(*VectorWorkerThreadPtrAllocator::back(
                &raw mut (*this).idle_threads,
            ));
            VectorWorkerThreadPtrAllocator::pop_back(&raw mut (*this).idle_threads);
        }
    }

    pub unsafe fn post_idle_task_impl(this: *mut Self, mut task: UniquePtrIdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        // There are no idle worker tasks.
        unreachable!()
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool {
        // There are no idle worker tasks.
        false
    }
}

impl DefaultWorkerThreadsTaskRunnerWorkerThread {
    pub unsafe fn construct(this: *mut Self, runner: *mut DefaultWorkerThreadsTaskRunner, priority: ThreadPriority) {
        Thread::construct(
            this as *mut Thread,
            &ThreadOptions::with_name_and_priority(
                c"V8 DefaultWorkerThreadsTaskRunner WorkerThread".as_ptr(),
                priority,
                0,
            ),
        );
        (*this).base.vptr =
            &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_WORKER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).runner = runner;
        ConditionVariable::construct(&raw mut (*this).condition_var);
        check!(Thread::start(this as *mut Thread), c"Start()");
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const DEFAULT_WORKER_THREADS_TASK_RUNNER_WORKER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        ConditionVariable::notify_all(&raw mut (*this).condition_var);
        Thread::join(this as *mut Thread);
        ConditionVariable::destroy(&raw mut (*this).condition_var);
        Thread::destroy(this as *mut Thread);
    }

    /// This thread attempts to get tasks in a loop from |runner| and run them.
    pub unsafe fn run(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).runner).lock));
        loop {
            rt::scoped!(MaybeNextTask, next_task = DelayedTaskQueue::try_get_next(&raw mut (*(*this).runner).queue));
            match next_task.state {
                MaybeNextTask::TASK => {
                    Mutex::unlock(&raw mut (*(*this).runner).lock);
                    let object = next_task.task.arrow();
                    ((**(object as *const *const TaskVtable)).run)(object);
                    Mutex::lock(&raw mut (*(*this).runner).lock);
                }
                MaybeNextTask::TERMINATED => return,
                MaybeNextTask::WAIT_INDEFINITE => {
                    VectorWorkerThreadPtrAllocator::push_back_move_move(&raw mut (*(*this).runner).idle_threads, this);
                    ConditionVariable::wait(&raw mut (*this).condition_var, &raw mut (*(*this).runner).lock);
                }
                MaybeNextTask::WAIT_DELAYED => {
                    // wait_for unfortunately doesn't care about our fake time and will wait
                    // the 'real' amount of time, based on whatever clock the system call
                    // uses.
                    VectorWorkerThreadPtrAllocator::push_back_move_move(&raw mut (*(*this).runner).idle_threads, this);
                    ConditionVariable::wait_for(
                        &raw mut (*this).condition_var,
                        &raw mut (*(*this).runner).lock,
                        &raw const next_task.wait_time,
                    );
                }
                _ => {}
            }
        }
    }

    pub unsafe fn notify(this: *mut Self) { ConditionVariable::notify_all(&raw mut (*this).condition_var); }
}
