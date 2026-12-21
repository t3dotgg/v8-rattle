// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/task-runner.cc, test/inspector/task-runner.h

use std::ptr;
use crate::imports::stderr;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_snapshot::StartupData;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::vector::VectorSetupGlobalTask;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::utils::locked_queue::LockedQueue;
use crate::test_::inspector::isolate_data::{InspectorIsolateData, WithInspector};
use rt::{Place as _, Ptr, Text as _};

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
    pub startup_data: Ptr<StartupData>,
    pub with_inspector: WithInspector,
    pub catch_exceptions: CatchExceptions,
    pub ready_semaphore: Ptr<Semaphore>,
    pub data: unique_ptr<InspectorIsolateData, default_delete<InspectorIsolateData>>,
    /// deferred_queue combined with queue (in this order) have all tasks in the
    /// correct order. Sometimes we skip non-protocol tasks by moving them from
    /// queue to deferred_queue.
    pub queue: LockedQueue<unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>>,
    pub deferred_queue: LockedQueue<unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>>,
    pub process_queue_semaphore: Semaphore,
    pub nested_loop_count: i32,
    pub is_terminated: atomic<i32, __atomic_base<i32>>,
}

rt::derives!(TaskRunner, base: Thread);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunnerTask {
    pub vptr: Ptr<rt::Table>,
}

impl TaskRunnerTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TaskRunnerTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn is_priority_task(&self) -> bool {
        ((*self.p().cast::<Ptr<TaskRunnerTaskVtable>>()).is_priority_task)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        ((*self.p().cast::<Ptr<TaskRunnerTaskVtable>>()).run)(self.p().raw(), data.raw())
    }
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
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TASK_RUNNER_TASK_VTABLE)) } }
}

pub static TASK_RUNNER_TASK_VTABLE: rt::Const<(rt::VTable<TaskRunnerTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TaskRunnerTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_priority_task: |p0| rt::pure_virtual(),
        run: |p0, p1| rt::pure_virtual(),
    },
},));

impl TaskRunner {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<InspectorIsolateData> { self.data.get() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.data.isolate() }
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
    unsafe fn destroy(this: *mut TaskRunner) { TaskRunner::destroy(&*this) }
}

pub static TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<TaskRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TaskRunnerVtable {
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

pub unsafe fn report_uncaught_exception(isolate: Ptr<Isolate>, try_catch: Ptr<TryCatch>) {
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        string,
        message = {
            rt::object!(t = Utf8Value::construct(isolate, Local::from_local(try_catch.message().get())));
            string::with_value((*t).deref_mut(), rt::zeroed!(allocator<i8>))
        }
    );
    let line = Ptr::to(&mut try_catch.message().get_line_number(isolate.get_current_context())).from_just_move();
    rt::scoped!(
        string,
        source_line = {
            let mut t = rt::room!(MaybeLocal<String>);
            rt::object!(
                t_2 = Utf8Value::construct(
                    isolate,
                    Local::from_local(
                        ({
                            t = try_catch.message().get_source_line(isolate.get_current_context());
                            t.p()
                        })
                        .to_local_checked()
                    )
                )
            );
            string::with_value((*t_2).deref_mut(), rt::zeroed!(allocator<i8>))
        }
    );
    rt::fprintf(
        *stderr.p(),
        c"Unhandled exception: %s @%s[%d]\n".p(),
        rt::va!(message.data_mut(), source_line.data_mut(), line),
    );
}

impl TaskRunner {
    pub unsafe fn construct(
        &self,
        setup_global_tasks: Ptr<VectorSetupGlobalTask>,
        catch_exceptions: CatchExceptions,
        ready_semaphore: Ptr<Semaphore>,
        startup_data: Ptr<StartupData>,
        with_inspector: WithInspector,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"Task Runner".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(TASK_RUNNER_VTABLE));
        self.m().setup_global_tasks = VectorSetupGlobalTask::new_move(setup_global_tasks);
        self.m().startup_data = startup_data;
        self.m().with_inspector = with_inspector;
        self.m().catch_exceptions = catch_exceptions;
        self.m().ready_semaphore = ready_semaphore;
        self.m().data =
            unique_ptr::<InspectorIsolateData, default_delete<InspectorIsolateData>>::from_ptrrtcvoid(Ptr::null());
        self.queue.construct();
        self.deferred_queue.construct();
        self.process_queue_semaphore.construct(0);
        self.m().nested_loop_count = 0;
        self.m().is_terminated = atomic::<i32, __atomic_base<i32>>::from_value(0);
        check!(self.start(), c"Start()");
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TASK_RUNNER_VTABLE));
        self.process_queue_semaphore.destroy();
        self.deferred_queue.destroy();
        self.queue.destroy();
        self.data.destroy::<(), (), (), ()>();
        self.setup_global_tasks.destroy_2();
        Thread::destroy(self);
    }

    /// Thread implementation.
    pub unsafe fn run(&self) {
        {
            let p = rt::operator_new(size_of::<InspectorIsolateData>()).cast::<InspectorIsolateData>();
            rt::scoped!(VectorSetupGlobalTask, t = VectorSetupGlobalTask::new_move(self.setup_global_tasks.p()));
            p.construct(self.p(), t.p(), self.startup_data, self.with_inspector);
            self.data.reset::<(), (), (), ()>(p);
        }
        if !self.ready_semaphore.is_null() {
            self.ready_semaphore.signal();
        }
        self.run_message_loop(false);
    }

    /// Should be called from the same thread and only from task.
    pub unsafe fn run_message_loop(&self, only_protocol: bool) {
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate()));
        self.m().nested_loop_count = self.nested_loop_count.wrapping_add(1);
        let loop_number = self.nested_loop_count;
        while self.nested_loop_count == loop_number
            && self.is_terminated.to_value() == 0
            && !self.isolate().is_execution_terminating()
        {
            rt::scoped!(unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>, task = self.get_next(only_protocol));
            if !task.to_bool() {
                return;
            }
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            if matches!(self.catch_exceptions, CatchExceptions::StandardPropagateUncaughtExceptions) {
                try_catch.set_verbose(true);
            }
            task.run(self.data.get());
            if matches!(self.catch_exceptions, CatchExceptions::FailOnUncaughtExceptions)
                && try_catch.has_caught()
                && !try_catch.has_terminated()
            {
                report_uncaught_exception(self.isolate(), try_catch);
                OS::exit_process(0);
            }
            try_catch.reset();
            task.reset::<(), (), (), ()>(Ptr::null());
            // Also pump isolate's foreground task queue to ensure progress.
            // This can be removed once https://crbug.com/v8/10747 is fixed.
            // TODO(10748): Enable --stress-incremental-marking after the existing
            // tests are fixed.
            if !V8_FLAGS.stress_incremental_marking.to_value() && !self.isolate().is_execution_terminating() {
                while pump_message_loop(
                    V8::get_current_platform(),
                    self.isolate(),
                    if self.isolate().has_pending_background_tasks() {
                        MessageLoopBehavior::WaitForWork
                    } else {
                        MessageLoopBehavior::DoNotWait
                    },
                ) {}
            }
        }
    }
}

pub unsafe fn run_message_loop_in_interrupt(isolate: Ptr<Isolate>, task_runner: Ptr<rt::c_void>) {
    let runner = task_runner.cast::<TaskRunner>();
    runner.run_message_loop(true);
}

pub unsafe fn run_message_loop_in_interrupt_plain(p0: *mut Isolate, p1: *mut rt::c_void) {
    run_message_loop_in_interrupt(Ptr::new(p0), Ptr::new(p1))
}

impl TaskRunner {
    pub unsafe fn interrupt_for_messages(&self) {
        self.isolate().request_interrupt(Some(run_message_loop_in_interrupt_plain), self.p().cast());
    }

    pub unsafe fn quit_message_loop(&self) {
        rt::dcheck!(0 < self.nested_loop_count);
        self.m().nested_loop_count = self.nested_loop_count.wrapping_sub(1);
    }

    pub unsafe fn append(&self, mut task: unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>) {
        let _task = rt::guard(task.p());
        self.queue.enqueue(unique_ptr::new_move(task.p()));
        self.process_queue_semaphore.signal();
    }

    pub unsafe fn terminate(&self) {
        self.is_terminated.post_inc(0);
        self.isolate().terminate_execution();
        self.process_queue_semaphore.signal();
    }

    pub unsafe fn get_next(&self, only_protocol: bool) -> unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>> {
        loop {
            if self.is_terminated.to_value() != 0 {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
            if only_protocol {
                let mut task = unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::new();
                let _task = rt::guard(task.p());
                if self.queue.dequeue(task.p()) {
                    if task.is_priority_task() {
                        core::mem::forget(_task);
                        return task;
                    }
                    self.deferred_queue.enqueue(unique_ptr::new_move(task.p()));
                }
            } else {
                let mut task = unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::new();
                let _task = rt::guard(task.p());
                if self.deferred_queue.dequeue(task.p()) {
                    core::mem::forget(_task);
                    return task;
                }
                if self.queue.dequeue(task.p()) {
                    core::mem::forget(_task);
                    return task;
                }
            }
            self.isolate()
                .cast::<isolate::Isolate>()
                .main_thread_local_heap()
                .execute_while_parked(GetNextClosure { this_: self.p() });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNextClosure {
    pub this_: Ptr<TaskRunner>,
}

impl GetNextClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.process_queue_semaphore.wait(); }
}
