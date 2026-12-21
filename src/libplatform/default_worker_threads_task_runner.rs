// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-worker-threads-task-runner.cc, src/libplatform/default-worker-threads-task-runner.h

use std::ptr;
use crate::include::v8_platform::{IdleTask, Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::queue::QueueTask;
use crate::lib::vector::{VectorWorkerThread, erase, vector};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::memory_protection_key::{MemoryProtectionKey, MemoryProtectionKeyPermission};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions, ThreadPriority};
use crate::src::copies::lib::memory::make_unique_worker_thread;
use crate::src::libplatform::delayed_task_queue::{DelayedTaskQueue, MaybeNextTask};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunner {
    pub base: TaskRunner,
    pub thread_pool_size: u32,
    pub priority: ThreadPriority,
    pub thread_isolation_key: i32,
    pub terminated: bool,
    pub lock: Mutex,
    /// Vector of idle threads -- these are pushed in LIFO order, so that the most
    /// recently active thread is the first to be reactivated.
    pub idle_threads: vector<
        Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread>,
        allocator<Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread>>,
    >,
    pub thread_pool: VectorWorkerThread,
    /// Worker threads access this queue, so we can only destroy it after all
    /// workers stopped.
    pub queue: DelayedTaskQueue,
    pub task_queue: QueueTask,
    pub time_function: Option<unsafe fn() -> f64>,
}

rt::derives!(DefaultWorkerThreadsTaskRunner, base: TaskRunner);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerWorkerThread {
    pub base: Thread,
    pub runner: Ptr<DefaultWorkerThreadsTaskRunner>,
    pub condition_var: ConditionVariable,
    pub joinable: bool,
}

rt::derives!(DefaultWorkerThreadsTaskRunnerWorkerThread, base: Thread);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerWorkerThreadVtable {
    pub destroy: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
    pub delete: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
    pub run: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
    pub dispatch: unsafe fn(*mut DefaultWorkerThreadsTaskRunnerWorkerThread),
}

#[cfg(not(feature = "libv8.so"))]
impl DefaultWorkerThreadsTaskRunner {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<DefaultWorkerThreadsTaskRunnerVtable>>()).destroy)(self.p().raw())
    }
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_WORKER_THREAD_VTABLE: rt::Const<(
    rt::VTable<DefaultWorkerThreadsTaskRunnerWorkerThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultWorkerThreadsTaskRunnerWorkerThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[cfg(not(feature = "libv8.so"))]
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
    unsafe fn destroy(this: *mut DefaultWorkerThreadsTaskRunner) { DefaultWorkerThreadsTaskRunner::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<DefaultWorkerThreadsTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultWorkerThreadsTaskRunnerVtable {
            idle_tasks_enabled: |p0| unsafe { (*p0).idle_tasks_enabled() },
            non_nestable_tasks_enabled: |p0| unsafe { Ptr::new(p0 as *mut TaskRunner).non_nestable_tasks_enabled() },
            non_nestable_delayed_tasks_enabled: |p0| unsafe {
                Ptr::new(p0 as *mut TaskRunner).non_nestable_delayed_tasks_enabled()
            },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            post_task_impl: |p0, p1, p2| unsafe { (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut TaskRunner).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut TaskRunner).post_non_nestable_delayed_task_impl(
                    rt::same_bytes(p1),
                    p2,
                    Ptr::new(p3),
                )
            },
            post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
        },
    },));

impl DefaultWorkerThreadsTaskRunner {
    /// The threads can't write memory with the |thread_isolation_key| (see
    /// v8::ThreadIsolatedAllocator) unless a task changes that. -1 means no key.
    pub unsafe fn construct(
        &self,
        thread_pool_size: u32,
        time_function: Option<unsafe fn() -> f64>,
        priority: ThreadPriority,
        thread_isolation_key: i32,
    ) {
        *self.p().cast::<TaskRunner>().m() = TaskRunner::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE));
        self.m().thread_pool_size = thread_pool_size;
        self.m().priority = priority;
        self.m().thread_isolation_key = thread_isolation_key;
        self.m().terminated = false;
        self.lock.construct();
        self.m().idle_threads = vector::<
            Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread>,
            allocator<Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread>>,
        >::new();
        self.m().thread_pool = VectorWorkerThread::new();
        self.queue.construct(time_function);
        self.m().task_queue = QueueTask::new();
        self.m().time_function = time_function;
    }

    /// Takes an idle thread, if there is one, to be notified after |lock| is
    /// released: A thread that wakes up needs the lock. If it is held, the thread
    /// goes on sleeping in the lock's queue, and that wakes one after the other.
    /// The last one of several tasks in a row would start late. If all threads are
    /// busy, it starts one more. Needs |lock|.
    pub unsafe fn take_idle_thread(&self) -> Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread> {
        if !self.idle_threads.empty() {
            let mut thread = *self.idle_threads.back_mut();
            self.idle_threads.pop_back();
            return thread;
        }
        if self.thread_pool.size() < self.thread_pool_size as usize {
            // A thread costs about 30 us and most programs need few of them, so none
            // starts before there is work for it.
            rt::scoped!(unique_ptr<DefaultWorkerThreadsTaskRunnerWorkerThread, default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>>, thread = make_unique_worker_thread(self.p(), self.priority));
            if thread.try_start() {
                self.thread_pool.push_back(thread.p());
            } else {
                // The process can have no room for one more thread by now. Then those
                // that it has do the work.
                check!(!self.thread_pool.empty(), c"!thread_pool_.empty()");
            }
        }
        Ptr::null()
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE));
        self.task_queue.destroy::<64, 64>();
        self.queue.destroy();
        self.thread_pool.destroy_2();
        self.idle_threads.destroy();
        self.lock.destroy();
        TaskRunner::destroy(self);
    }

    pub unsafe fn monotonically_increasing_time(&self) -> f64 { rt::known(self.time_function)() }

    pub unsafe fn terminate(&self) {
        {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            self.m().terminated = true;
            self.queue.terminate();
            self.idle_threads.clear();
        }
        // The objects of the threads live as long as |this|, since another thread
        // that has just posted a task can be about to notify one of them.
        for thread in rt::each(self.thread_pool.begin_mut().__i, self.thread_pool.end_mut().__i) {
            thread.notify_and_join();
        }
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn post_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        let idle_thread: Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread> = {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            if self.terminated {
                return;
            }
            self.queue.append(unique_ptr::new_move(task.p()));
            self.take_idle_thread()
        };
        if !idle_thread.is_null() {
            idle_thread.notify();
        }
    }

    pub unsafe fn post_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        let idle_thread: Ptr<DefaultWorkerThreadsTaskRunnerWorkerThread> = {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            if self.terminated {
                return;
            }
            self.queue.append_delayed(unique_ptr::new_move(task.p()), delay_in_seconds);
            self.take_idle_thread()
        };
        if !idle_thread.is_null() {
            idle_thread.notify();
        }
    }

    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        // There are no idle worker tasks.
        unreachable!()
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn idle_tasks_enabled(&self) -> bool {
        // There are no idle worker tasks.
        false
    }
}

impl DefaultWorkerThreadsTaskRunnerWorkerThread {
    pub unsafe fn construct(&self, runner: Ptr<DefaultWorkerThreadsTaskRunner>, priority: ThreadPriority) {
        Thread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name_and_priority(
                c"V8 DefaultWorkerThreadsTaskRunner WorkerThread".p(),
                priority,
                0,
            )),
        );
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_WORKER_THREAD_VTABLE));
        self.m().runner = runner;
        self.condition_var.construct();
        self.m().joinable = false;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DefaultWorkerThreadsTaskRunnerWorkerThreadVtable>>()).delete)(self.p().raw())
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_WORKER_THREADS_TASK_RUNNER_WORKER_THREAD_VTABLE));
        self.notify_and_join();
        self.condition_var.destroy();
        Thread::destroy(self);
    }

    /// Returns false if the system has no room for one more thread.
    pub unsafe fn try_start(&self) -> bool {
        self.m().joinable = self.start();
        self.joinable
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This thread attempts to get tasks in a loop from |runner| and run them.
    pub unsafe fn run(&self) {
        // A thread inherits the permissions of the one that starts it, and that one
        // could be about to write code.
        if self.runner.thread_isolation_key != MemoryProtectionKey::NO_MEMORY_PROTECTION_KEY {
            MemoryProtectionKey::set_permissions_for_key(
                self.runner.thread_isolation_key,
                MemoryProtectionKeyPermission::DisableWrite,
            );
        }
        let _guard = rt::scoped(MutexGuard::new(self.runner.lock.p()));
        loop {
            rt::scoped!(MaybeNextTask, next_task = self.runner.queue.try_get_next());
            match next_task.state {
                MaybeNextTask::TASK => {
                    Mutex::unlock(self.runner.lock.p().raw());
                    next_task.task.run();
                    Mutex::lock(self.runner.lock.p().raw());
                }
                MaybeNextTask::TERMINATED => return,
                MaybeNextTask::WAIT_INDEFINITE => {
                    self.runner.idle_threads.push_back_move(self.p());
                    self.condition_var.wait(self.runner.lock.p());
                    erase(self.runner.idle_threads.p(), Ptr::to(&mut { self.p() }));
                }
                MaybeNextTask::WAIT_DELAYED => {
                    // wait_for unfortunately doesn't care about our fake time and will wait
                    // the 'real' amount of time, based on whatever clock the system call
                    // uses.
                    self.runner.idle_threads.push_back_move(self.p());
                    self.condition_var.wait_for(self.runner.lock.p(), next_task.wait_time.p());
                    // Nobody has done that if the time is over. A busy thread in the list
                    // would be woken in place of an idle or a new one.
                    erase(self.runner.idle_threads.p(), Ptr::to(&mut { self.p() }));
                }
                _ => {}
            }
        }
    }

    pub unsafe fn notify(&self) { self.condition_var.notify_all(); }

    /// Waits until the thread has ended, if it has started at all. It ends if
    /// |runner| is terminated.
    pub unsafe fn notify_and_join(&self) {
        if !self.joinable {
            return;
        }
        self.m().joinable = false;
        self.notify();
        self.join();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/default_worker_threads_task_runner.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
