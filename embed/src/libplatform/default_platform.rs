// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-platform.cc, src/libplatform/default-platform.h
// What libv8.so has in another form than src/libplatform/default_platform.rs, or alone.

use super::*;
use crate::include::v8_platform::{IdleTaskVtable, TaskVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformVtable {
    pub destroy: unsafe extern "C" fn(*mut DefaultPlatform),
    pub delete: unsafe extern "C" fn(*mut DefaultPlatform),
    pub get_page_allocator: unsafe extern "C" fn(*mut DefaultPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe extern "C" fn(*mut DefaultPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe extern "C" fn(*mut DefaultPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe extern "C" fn(*mut DefaultPlatform),
    pub number_of_worker_threads: unsafe extern "C" fn(*mut DefaultPlatform) -> i32,
    pub get_foreground_task_runner: unsafe extern "C" fn(*mut DefaultPlatform, *mut Isolate, u8) -> rt::Words<u64, u64>,
    pub idle_tasks_enabled: unsafe extern "C" fn(*mut DefaultPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope: unsafe extern "C" fn(*mut DefaultPlatform) -> u64,
    pub create_blocking_scope: unsafe extern "C" fn(*mut DefaultPlatform, i32) -> u64,
    pub monotonically_increasing_time: unsafe extern "C" fn(*mut DefaultPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe extern "C" fn(*mut DefaultPlatform) -> isize,
    pub current_clock_time_millis: unsafe extern "C" fn(*mut DefaultPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe extern "C" fn(*mut DefaultPlatform) -> f64,
    pub get_stack_trace_printer: unsafe extern "C" fn(*mut DefaultPlatform) -> Option<unsafe extern "C" fn()>,
    pub get_tracing_controller: unsafe extern "C" fn(*mut DefaultPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe extern "C" fn(*mut DefaultPlatform),
    pub get_high_allocation_throughput_observer:
        unsafe extern "C" fn(*mut DefaultPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe extern "C" fn(*mut DefaultPlatform, u8, u64, *const SourceLocation) -> u64,
    pub post_task_on_worker_thread_impl: unsafe extern "C" fn(*mut DefaultPlatform, u8, u64, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl:
        unsafe extern "C" fn(*mut DefaultPlatform, u8, u64, f64, *const SourceLocation),
}

unsafe extern "C" fn default_platform_vtable_destroy(p0: *mut DefaultPlatform) { (*p0).destroy() }

unsafe extern "C" fn default_platform_vtable_delete(p0: *mut DefaultPlatform) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn default_platform_vtable_get_page_allocator(p0: *mut DefaultPlatform) -> *mut PageAllocator {
    let p_ = (*p0).get_page_allocator();
    p_.raw()
}

unsafe extern "C" fn default_platform_vtable_get_thread_isolated_allocator(
    p0: *mut DefaultPlatform,
) -> *mut ThreadIsolatedAllocator {
    let p_ = (*p0).get_thread_isolated_allocator();
    p_.raw()
}

unsafe extern "C" fn default_platform_vtable_get_zero_segment_size(p0: *mut DefaultPlatform) -> usize {
    (*p0).get_zero_segment_size()
}

unsafe extern "C" fn default_platform_vtable_on_critical_memory_pressure(p0: *mut DefaultPlatform) {
    Ptr::new(p0 as *mut Platform).on_critical_memory_pressure()
}

unsafe extern "C" fn default_platform_vtable_number_of_worker_threads(p0: *mut DefaultPlatform) -> i32 {
    (*p0).number_of_worker_threads()
}

unsafe extern "C" fn default_platform_vtable_get_foreground_task_runner(
    p0: *mut DefaultPlatform,
    p1: *mut Isolate,
    p2: u8,
) -> rt::Words<u64, u64> {
    rt::same_bytes((*p0).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2)))
}

unsafe extern "C" fn default_platform_vtable_idle_tasks_enabled(p0: *mut DefaultPlatform, p1: *mut Isolate) -> bool {
    (*p0).idle_tasks_enabled(Ptr::new(p1))
}

unsafe extern "C" fn default_platform_vtable_create_boostable_priority_scope(p0: *mut DefaultPlatform) -> u64 {
    rt::same_bytes(Ptr::new(p0 as *mut Platform).create_boostable_priority_scope())
}

unsafe extern "C" fn default_platform_vtable_create_blocking_scope(p0: *mut DefaultPlatform, p1: i32) -> u64 {
    rt::same_bytes(Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1)))
}

unsafe extern "C" fn default_platform_vtable_monotonically_increasing_time(p0: *mut DefaultPlatform) -> f64 {
    (*p0).monotonically_increasing_time()
}

unsafe extern "C" fn default_platform_vtable_current_clock_time_milliseconds(p0: *mut DefaultPlatform) -> isize {
    Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
}

unsafe extern "C" fn default_platform_vtable_current_clock_time_millis(p0: *mut DefaultPlatform) -> f64 {
    (*p0).current_clock_time_millis()
}

unsafe extern "C" fn default_platform_vtable_current_clock_time_milliseconds_high_resolution(
    p0: *mut DefaultPlatform,
) -> f64 {
    Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
}

unsafe extern "C" fn default_platform_vtable_get_stack_trace_printer(
    p0: *mut DefaultPlatform,
) -> Option<unsafe extern "C" fn()> {
    (*p0).get_stack_trace_printer()
}

unsafe extern "C" fn default_platform_vtable_get_tracing_controller(
    p0: *mut DefaultPlatform,
) -> *mut TracingController {
    let p_ = (*p0).get_tracing_controller();
    p_.raw()
}

unsafe extern "C" fn default_platform_vtable_dump_without_crashing(p0: *mut DefaultPlatform) {
    Ptr::new(p0 as *mut Platform).dump_without_crashing()
}

unsafe extern "C" fn default_platform_vtable_get_high_allocation_throughput_observer(
    p0: *mut DefaultPlatform,
) -> *mut HighAllocationThroughputObserver {
    let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
    p_.raw()
}

unsafe extern "C" fn default_platform_vtable_create_job_impl(
    p0: *mut DefaultPlatform,
    p1: u8,
    p2: u64,
    p3: *const SourceLocation,
) -> u64 {
    rt::same_bytes((*p0).create_job_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3)))
}

unsafe extern "C" fn default_platform_vtable_post_task_on_worker_thread_impl(
    p0: *mut DefaultPlatform,
    p1: u8,
    p2: u64,
    p3: *const SourceLocation,
) {
    (*p0).post_task_on_worker_thread_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
}

unsafe extern "C" fn default_platform_vtable_post_delayed_task_on_worker_thread_impl(
    p0: *mut DefaultPlatform,
    p1: u8,
    p2: u64,
    p3: f64,
    p4: *const SourceLocation,
) {
    (*p0).post_delayed_task_on_worker_thread_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

pub static DEFAULT_PLATFORM_VTABLE: rt::Const<(rt::VTable<DefaultPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultPlatformVtable {
        destroy: default_platform_vtable_destroy,
        delete: default_platform_vtable_delete,
        get_page_allocator: default_platform_vtable_get_page_allocator,
        get_thread_isolated_allocator: default_platform_vtable_get_thread_isolated_allocator,
        get_zero_segment_size: default_platform_vtable_get_zero_segment_size,
        on_critical_memory_pressure: default_platform_vtable_on_critical_memory_pressure,
        number_of_worker_threads: default_platform_vtable_number_of_worker_threads,
        get_foreground_task_runner: default_platform_vtable_get_foreground_task_runner,
        idle_tasks_enabled: default_platform_vtable_idle_tasks_enabled,
        create_boostable_priority_scope: default_platform_vtable_create_boostable_priority_scope,
        create_blocking_scope: default_platform_vtable_create_blocking_scope,
        monotonically_increasing_time: default_platform_vtable_monotonically_increasing_time,
        current_clock_time_milliseconds: default_platform_vtable_current_clock_time_milliseconds,
        current_clock_time_millis: default_platform_vtable_current_clock_time_millis,
        current_clock_time_milliseconds_high_resolution:
            default_platform_vtable_current_clock_time_milliseconds_high_resolution,
        get_stack_trace_printer: default_platform_vtable_get_stack_trace_printer,
        get_tracing_controller: default_platform_vtable_get_tracing_controller,
        dump_without_crashing: default_platform_vtable_dump_without_crashing,
        get_high_allocation_throughput_observer: default_platform_vtable_get_high_allocation_throughput_observer,
        create_job_impl: default_platform_vtable_create_job_impl,
        post_task_on_worker_thread_impl: default_platform_vtable_post_task_on_worker_thread_impl,
        post_delayed_task_on_worker_thread_impl: default_platform_vtable_post_delayed_task_on_worker_thread_impl,
    },
},));

pub unsafe extern "C" fn print_stack_trace_c() { print_stack_trace() }

pub unsafe fn new_default_platform_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = new_default_platform(
        i0 as i32,
        IdleTaskSupport::from_raw(i1 as i32),
        InProcessStackDumping::from_raw(i2 as i32),
        rt::from_c_words::<unique_ptr<TracingController, default_delete<TracingController>>, 1>([i3]),
        PriorityMode::from_raw(i4 as u8),
    );
    let w_r = rt::c_words::<unique_ptr<Platform, default_delete<Platform>>, 1>(r);
    w_r[0]
}

/// Returns a new instance of the default v8::Platform implementation.
///
/// The caller will take ownership of the returned pointer. |thread_pool_size|
/// is the number of worker threads to allocate for background jobs. If a value
/// of zero is passed, a suitable default based on the current number of
/// processors online will be chosen.
/// If |idle_task_support| is enabled then the platform will accept idle
/// tasks (idle_tasks_enabled will return true) and will rely on the embedder
/// calling v8::platform::run_idle_tasks to process the idle tasks.
/// If |tracing_controller| is nullptr, the default platform will create a
/// v8::platform::TracingController instance and use it.
/// If |priority_mode| is PriorityMode::Apply, the default platform will use
/// multiple task queues executed by threads different system-level priorities
/// (where available) to schedule tasks.
pub unsafe fn new_default_platform(
    mut thread_pool_size: i32,
    idle_task_support: IdleTaskSupport,
    in_process_stack_dumping: InProcessStackDumping,
    mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
    mut priority_mode: PriorityMode,
) -> unique_ptr<Platform, default_delete<Platform>> {
    let _tracing_controller = rt::guard(tracing_controller.p());
    if matches!(in_process_stack_dumping, InProcessStackDumping::Enabled) {
        enable_in_process_stack_dumping();
    }
    thread_pool_size = get_actual_thread_pool_size(thread_pool_size);
    rt::scoped!(unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>>, platform = make_unique_with_args_default_platform_ref(thread_pool_size, idle_task_support, tracing_controller.p(), priority_mode.p()));
    unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr(platform.p())
}

pub unsafe fn new_single_threaded_default_platform_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = new_single_threaded_default_platform(
        IdleTaskSupport::from_raw(i0 as i32),
        InProcessStackDumping::from_raw(i1 as i32),
        rt::from_c_words::<unique_ptr<TracingController, default_delete<TracingController>>, 1>([i2]),
    );
    let w_r = rt::c_words::<unique_ptr<Platform, default_delete<Platform>>, 1>(r);
    w_r[0]
}

/// The same as new_default_platform but disables the worker thread pool.
/// It must be used with the --single-threaded V8 flag.
pub unsafe fn new_single_threaded_default_platform(
    idle_task_support: IdleTaskSupport,
    in_process_stack_dumping: InProcessStackDumping,
    mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
) -> unique_ptr<Platform, default_delete<Platform>> {
    let _tracing_controller = rt::guard(tracing_controller.p());
    if matches!(in_process_stack_dumping, InProcessStackDumping::Enabled) {
        enable_in_process_stack_dumping();
    }
    rt::scoped!(unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>>, platform = make_unique_with_args_default_platform(0, idle_task_support, tracing_controller.p()));
    unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr(platform.p())
}

pub unsafe fn new_default_job_handle_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = new_default_job_handle(
        Ptr::new(i0 as *mut Platform),
        TaskPriority::from_raw(i1 as u8),
        rt::from_c_words::<unique_ptr<JobTask, default_delete<JobTask>>, 1>([i2]),
        i3 as usize,
    );
    let w_r = rt::c_words::<unique_ptr<JobHandle, default_delete<JobHandle>>, 1>(r);
    w_r[0]
}

/// Returns a new instance of the default v8::JobHandle implementation.
///
/// The job will be executed by spawning up to |num_worker_threads| many worker
/// threads on the provided |platform| with the given |priority|.
pub unsafe fn new_default_job_handle(
    platform: Ptr<Platform>,
    mut priority: TaskPriority,
    mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    mut num_worker_threads: usize,
) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
    let _job_task = rt::guard(job_task.p());
    unique_ptr::<JobHandle, default_delete<JobHandle>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_default_job_handle(Ptr::to(
            &mut rt::scoped(make_shared_2::<
                DefaultJobState,
                unique_ptr<JobTask, default_delete<JobTask>>,
                Ptr<TaskPriority>,
                Ptr<usize>,
                Platform,
                Ptr<unique_ptr<JobTask, default_delete<JobTask>>>,
                TaskPriority,
                Ptr<usize>,
                Ptr<Platform>,
            >(platform, job_task.p(), priority.p(), num_worker_threads.p()))
            .0,
        )))
        .0,
    ))
}

pub unsafe fn pump_message_loop_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = pump_message_loop(
        Ptr::new(i0 as *mut Platform),
        Ptr::new(i1 as *mut Isolate),
        MessageLoopBehavior::from_raw(i2 as u8),
    );
    r as usize
}

/// Pumps the message loop for the given isolate.
///
/// The caller has to make sure that this is called from the right thread.
/// Returns true if a task was executed, and false otherwise. If the call to
/// pump_message_loop is nested within another call to pump_message_loop, only
/// nestable tasks may run. Otherwise, any task may run. Unless requested through
/// the |behavior| parameter, this call does not block if no task is pending. The
/// |platform| has to be created using |new_default_platform|.
pub unsafe fn pump_message_loop(platform: Ptr<Platform>, isolate: Ptr<Isolate>, behavior: MessageLoopBehavior) -> bool {
    platform.cast::<DefaultPlatform>().pump_message_loop(isolate, behavior)
}

pub unsafe fn run_idle_tasks_for_cxx(i0: usize, i1: usize, f0: usize) -> usize {
    run_idle_tasks(Ptr::new(i0 as *mut Platform), Ptr::new(i1 as *mut Isolate), f64::from_bits(f0 as u64));
    0
}

/// Runs pending idle tasks for at most |idle_time_in_seconds| seconds.
///
/// The caller has to make sure that this is called from the right thread.
/// This call does not block if no task is pending. The |platform| has to be
/// created using |new_default_platform|.
pub unsafe fn run_idle_tasks(platform: Ptr<Platform>, isolate: Ptr<Isolate>, idle_time_in_seconds: f64) {
    platform.cast::<DefaultPlatform>().run_idle_tasks(isolate, idle_time_in_seconds);
}

pub unsafe fn notify_isolate_shutdown_for_cxx(i0: usize, i1: usize) -> usize {
    notify_isolate_shutdown(Ptr::new(i0 as *mut Platform), Ptr::new(i1 as *mut Isolate));
    0
}

/// Notifies the given platform about the Isolate getting deleted soon. Has to be
/// called for all Isolates which are deleted - unless we're shutting down the
/// platform.
///
/// The |platform| has to be created using |new_default_platform|.
pub unsafe fn notify_isolate_shutdown(platform: Ptr<Platform>, isolate: Ptr<Isolate>) {
    platform.cast::<DefaultPlatform>().notify_isolate_shutdown(isolate);
}

impl DefaultPlatform {
    pub unsafe fn pump_message_loop(&self, isolate: Ptr<Isolate>, wait_for_work: MessageLoopBehavior) -> bool {
        let failed_result = matches!(wait_for_work, MessageLoopBehavior::WaitForWork);
        rt::scoped!(
            shared_ptr<DefaultForegroundTaskRunner>,
            task_runner = <shared_ptr<DefaultForegroundTaskRunner>>::new()
        );
        {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            let it = self.foreground_task_runner_map.find_mut(isolate.p());
            if eq(it, self.foreground_task_runner_map.end_mut()) {
                return failed_result;
            }
            task_runner.assign(it.second);
        }
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = task_runner.pop_task_from_queue(wait_for_work));
        if !task.to_bool() {
            return failed_result;
        }
        rt::object!(scope = RunTaskScope::construct(shared_ptr::new_copy(task_runner)));
        let object = task.arrow();
        ((*object.cast::<Ptr<TaskVtable>>()).run)(object.raw());
        true
    }

    pub unsafe fn run_idle_tasks(&self, isolate: Ptr<Isolate>, idle_time_in_seconds: f64) {
        rt::scoped!(
            shared_ptr<DefaultForegroundTaskRunner>,
            task_runner = <shared_ptr<DefaultForegroundTaskRunner>>::new()
        );
        {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            if eq(self.foreground_task_runner_map.find_mut(isolate.p()), self.foreground_task_runner_map.end_mut()) {
                return;
            }
            task_runner.assign(*self.foreground_task_runner_map.index_copy(isolate.p()));
        }
        let deadline_in_seconds: f64 =
            ((*self.p().cast::<Ptr<DefaultPlatformVtable>>()).monotonically_increasing_time)(self.p().raw())
                + idle_time_in_seconds;
        while deadline_in_seconds
            > ((*self.p().cast::<Ptr<DefaultPlatformVtable>>()).monotonically_increasing_time)(self.p().raw())
        {
            rt::scoped!(unique_ptr<IdleTask, default_delete<IdleTask>>, task = task_runner.pop_task_from_idle_queue());
            if !task.to_bool() {
                return;
            }
            rt::object!(scope = RunTaskScope::construct(shared_ptr::new_copy(task_runner)));
            let object = task.arrow();
            ((*object.cast::<Ptr<IdleTaskVtable>>()).run)(object.raw(), deadline_in_seconds);
        }
    }

    pub unsafe fn create_job_impl(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: Ptr<SourceLocation>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        let mut num_worker_threads =
            ((*self.p().cast::<Ptr<DefaultPlatformVtable>>()).number_of_worker_threads)(self.p().raw()) as usize;
        if matches!(priority, TaskPriority::BestEffort) && num_worker_threads > 2 {
            num_worker_threads = 2;
        }
        new_default_job_handle(self.p().cast(), priority, unique_ptr::new_move(job_task.p()), num_worker_threads)
    }

    pub unsafe fn get_stack_trace_printer(&self) -> Option<unsafe extern "C" fn()> { Some(print_stack_trace_c) }
}
