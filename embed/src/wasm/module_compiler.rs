// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-compiler.cc, src/wasm/module-compiler.h
// What libv8.so has in another form than src/wasm/module_compiler.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable};

impl CompilationStateImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let object = (*this).blocking_liftoff_compile_job.arrow();
        if ((**(object as *const *const JobHandleVtable)).is_valid)(object) {
            let object_2 = (*this).blocking_liftoff_compile_job.arrow();
            ((**(object_2 as *const *const JobHandleVtable)).cancel_and_detach)(object_2);
        }
        let object_2 = (*this).nonblocking_compile_job.arrow();
        if ((**(object_2 as *const *const JobHandleVtable)).is_valid)(object_2) {
            let object_3 = (*this).nonblocking_compile_job.arrow();
            ((**(object_3 as *const *const JobHandleVtable)).cancel_and_detach)(object_3);
        }
        rt::destroy_array(
            &raw mut (*this).publish_state as *mut PublishState,
            rt::len(&raw const (*this).publish_state),
        );
        <UniqueArray<u8>>::destroy(&raw mut (*this).compilation_progress);
        VectorCompilationEventCallback::destroy_2(&raw mut (*this).callbacks);
        Mutex::destroy(&raw mut (*this).callbacks_mutex);
        <shared_ptr<WireBytesStorage>>::destroy(&raw mut (*this).wire_bytes_storage);
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(
            &raw mut (*this).nonblocking_compile_job,
        );
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(
            &raw mut (*this).blocking_liftoff_compile_job,
        );
        Mutex::destroy(&raw mut (*this).mutex);
        CompilationUnitQueues::destroy(&raw mut (*this).compilation_unit_queues);
        weak_ptr::<NativeModule>::destroy(&raw mut (*this).native_module_weak);
    }
}

/// Run by the {BackgroundCompileJob} (on any thread).
pub unsafe fn execute_compilation_units(
    mut native_module: weak_ptr<NativeModule>,
    delegate: *mut JobDelegate,
    phase: CompilationPhase,
) -> CompilationExecutionResult {
    let _native_module = rt::guard(&raw mut native_module);
    // Compilation must be disabled in jitless mode.
    check!(!FlagValues::WASM_JITLESS.to_bool(), c"!v8_flags.wasm_jitless");
    // These fields are initialized in a {BackgroundCompileScope} before
    // starting compilation.
    rt::scoped!(OptionalCompilationEnv, env = OptionalCompilationEnv::new());
    rt::scoped!(shared_ptr<WireBytesStorage>, wire_bytes = <shared_ptr<WireBytesStorage>>::new());
    rt::scoped!(shared_ptr<WasmModule, *const WasmModule>, module = shared_ptr::<WasmModule, *const WasmModule>::new());
    // Task 0 is any main thread (there might be multiple from multiple isolates),
    // worker threads start at 1 (thus the "+ 1").
    const { assert!(MAIN_TASK_ID as i32 == 0) };
    let task_id: i32 = if !delegate.is_null() {
        (((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as i32).wrapping_add(1)
    } else {
        MAIN_TASK_ID as i32
    };
    // Collect histogram samples per compilation thread and merge into the
    // NativeModule on publication of the generated code. We can't directly use
    // the field of the NativeModule as that could die while we compile.
    rt::object!(counter_updates = DelayedCounterUpdates::construct());
    let mut global_detected_features = WasmDetectedFeatures::new();
    // Preparation (synchronized): Initialize the fields above and get the first
    // compilation unit.
    let queue: *mut CompilationUnitQueuesQueue;
    let mut unit: optional<WasmCompilationUnit>;
    {
        rt::scoped!(
            BackgroundCompileScope,
            compile_scope = BackgroundCompileScope::new(weak_ptr::<NativeModule>::new_copy(native_module))
        );
        if BackgroundCompileScope::cancelled(&raw const compile_scope) {
            return CompilationExecutionResult::Yield;
        }
        OptionalCompilationEnv::emplace_move(
            &raw mut env,
            &mut rt::scoped(CompilationEnv::for_module(compile_scope.native_module())).0,
        );
        <shared_ptr<WireBytesStorage>>::assign_move(
            &raw mut wire_bytes,
            &mut rt::scoped(CompilationStateImpl::get_wire_bytes_storage(compile_scope.compilation_state())).0,
        );
        shared_ptr::<WasmModule, *const WasmModule>::assign_move(
            &raw mut module,
            &mut rt::scoped(NativeModule::shared_module(compile_scope.native_module())).0,
        );
        queue = CompilationStateImpl::get_queue_for_compile_task(compile_scope.compilation_state(), task_id);
        unit = CompilationStateImpl::get_next_compilation_unit(compile_scope.compilation_state(), queue, phase);
        if !unit.to_bool() {
            return CompilationExecutionResult::NoMoreUnits;
        }
    }
    if FlagValues::TRACE_WASM_COMPILER.to_bool() {
        print_f(c"ExecuteCompilationUnits (task id %d)\n".as_ptr(), rt::va!(task_id));
    }
    rt::scoped!(vector<WasmCompilationResult, allocator<WasmCompilationResult>>, results_to_publish = vector::<WasmCompilationResult, allocator<WasmCompilationResult>>::new());
    loop {
        let current_tier = (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).tier();
        get_compilation_event_name(
            *optional::<WasmCompilationUnit>::value_mut(&raw mut unit),
            OptionalCompilationEnv::value_mut(&raw mut env),
        );
        while (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).tier() == current_tier {
            // Track detected features on a per-function basis before collecting them
            // into {global_detected_features}.
            let mut per_function_detected_features = WasmDetectedFeatures::new();
            // (asynchronous): Execute the compilation.
            rt::object!(
                WasmCompilationResult,
                result = WasmCompilationUnit::execute_compilation(
                    optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit),
                    OptionalCompilationEnv::value_mut(&raw mut env),
                    wire_bytes.get(),
                    counter_updates,
                    &raw mut per_function_detected_features
                )
            );
            EnumSet::<WasmDetectedFeature, usize>::add_2(
                &raw mut global_detected_features.base,
                per_function_detected_features.base,
            );
            let compilation_succeeded = WasmCompilationResult::succeeded(result);
            let result_tier = (*result).result_tier;
            // We don't eagerly compile import wrappers any more.
            vector::<WasmCompilationResult, allocator<WasmCompilationResult>>::emplace_back_11::<
                *mut WasmCompilationResult,
            >(&raw mut results_to_publish, result);
            let yield_ =
                !delegate.is_null() && ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate);
            // (synchronized): Publish the compilation result and get the next unit.
            rt::scoped!(
                BackgroundCompileScope,
                compile_scope = BackgroundCompileScope::new(weak_ptr::<NativeModule>::new_copy(native_module))
            );
            if BackgroundCompileScope::cancelled(&raw const compile_scope) {
                return CompilationExecutionResult::Yield;
            }
            if !compilation_succeeded {
                CompilationStateImpl::set_error(compile_scope.compilation_state());
                return CompilationExecutionResult::NoMoreUnits;
            }
            if matches!(
                (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).for_debugging(),
                ForDebugging::NotForDebugging
            ) && result_tier != current_tier
            {
                NativeModule::add_liftoff_bailout(compile_scope.native_module());
            }
            // Yield or get next unit.
            if yield_
                || !(*{
                    unit = CompilationStateImpl::get_next_compilation_unit(
                        compile_scope.compilation_state(),
                        queue,
                        phase,
                    );
                    &raw mut unit
                })
                .to_bool()
            {
                rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, unpublished_code = NativeModule::add_compiled_code_vector(compile_scope.native_module(), vector_of::<vector<WasmCompilationResult, allocator<WasmCompilationResult>>, WasmCompilationResult>(&raw mut results_to_publish)));
                DelayedCounterUpdates::add_all(
                    NativeModule::counter_updates(compile_scope.native_module()),
                    counter_updates,
                );
                vector::<WasmCompilationResult, allocator<WasmCompilationResult>>::clear_2(&raw mut results_to_publish);
                // Flush detected features before publishing code, which may trigger
                // {FinishedBlockingCompilation} and publish detected features.
                CompilationStateImpl::on_detected_features(compile_scope.compilation_state(), global_detected_features);
                CompilationStateImpl::schedule_publish_compilation_results(
                    compile_scope.compilation_state(),
                    &mut rt::scoped(vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::new_move(
                        unpublished_code,
                    ))
                    .0,
                    phase,
                );
                return if yield_ {
                    CompilationExecutionResult::Yield
                } else {
                    CompilationExecutionResult::NoMoreUnits
                };
            }
            // Publish after finishing a certain amount of units, to avoid
            // contention when all threads publish at the end.
            let batch_full = CompilationUnitQueuesQueue::should_publish(
                queue,
                vector::<WasmCompilationResult, allocator<WasmCompilationResult>>::size(&raw const results_to_publish)
                    as i32,
            );
            // Also publish each time the compilation tier changes from Liftoff to
            // TurboFan, such that we immediately publish the baseline compilation
            // results to start execution, and do not wait for a batch to fill up.
            let liftoff_finished = (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).tier()
                != current_tier
                && matches!(
                    (*optional::<WasmCompilationUnit>::arrow_mut_2(&raw mut unit)).tier(),
                    ExecutionTier::Turbofan
                );
            if batch_full || liftoff_finished {
                rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, unpublished_code = NativeModule::add_compiled_code_vector(compile_scope.native_module(), vector_of::<vector<WasmCompilationResult, allocator<WasmCompilationResult>>, WasmCompilationResult>(&raw mut results_to_publish)));
                vector::<WasmCompilationResult, allocator<WasmCompilationResult>>::clear_2(&raw mut results_to_publish);
                // Flush detected features before publishing code, which may trigger
                // {FinishedBlockingCompilation} and publish detected features.
                CompilationStateImpl::on_detected_features(compile_scope.compilation_state(), global_detected_features);
                global_detected_features = WasmDetectedFeatures::new();
                CompilationStateImpl::schedule_publish_compilation_results(
                    compile_scope.compilation_state(),
                    &mut rt::scoped(vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::new_move(
                        unpublished_code,
                    ))
                    .0,
                    phase,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileJobVtable {
    pub destroy: unsafe extern "C" fn(*mut BackgroundCompileJob),
    pub delete: unsafe extern "C" fn(*mut BackgroundCompileJob),
    pub run: unsafe extern "C" fn(*mut BackgroundCompileJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const BackgroundCompileJob, usize) -> usize,
}

unsafe extern "C" fn background_compile_job_vtable_destroy(p0: *mut BackgroundCompileJob) {
    BackgroundCompileJob::destroy(p0)
}

unsafe extern "C" fn background_compile_job_vtable_delete(p0: *mut BackgroundCompileJob) {
    BackgroundCompileJob::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn background_compile_job_vtable_run(p0: *mut BackgroundCompileJob, p1: *mut JobDelegate) {
    BackgroundCompileJob::run(p0, p1)
}

unsafe extern "C" fn background_compile_job_vtable_get_max_concurrency(
    p0: *const BackgroundCompileJob,
    p1: usize,
) -> usize {
    BackgroundCompileJob::get_max_concurrency(p0, p1)
}

pub static BACKGROUND_COMPILE_JOB_VTABLE: rt::Const<(rt::VTable<BackgroundCompileJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCompileJobVtable {
            destroy: background_compile_job_vtable_destroy,
            delete: background_compile_job_vtable_delete,
            run: background_compile_job_vtable_run,
            get_max_concurrency: background_compile_job_vtable_get_max_concurrency,
        },
    },));

unsafe extern "C" fn async_compile_job_compile_task_vtable_destroy(p0: *mut Task) {
    AsyncCompileJobCompileTask::destroy(
        (p0 as *mut u8).sub(offset_of!(AsyncCompileJobCompileTask, base.base_task)) as *mut AsyncCompileJobCompileTask
    )
}

unsafe extern "C" fn async_compile_job_compile_task_vtable_delete(p0: *mut Task) {
    AsyncCompileJobCompileTask::destroy(
        (p0 as *mut u8).sub(offset_of!(AsyncCompileJobCompileTask, base.base_task)) as *mut AsyncCompileJobCompileTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(AsyncCompileJobCompileTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn async_compile_job_compile_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE: rt::Const<(
    rt::VTable<AsyncCompileJobCompileTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncCompileJobCompileTaskVtable {
            destroy: AsyncCompileJobCompileTask::destroy,
            delete: |p0| unsafe {
                AsyncCompileJobCompileTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: AsyncCompileJobCompileTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AsyncCompileJobCompileTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: async_compile_job_compile_task_vtable_destroy,
            delete: async_compile_job_compile_task_vtable_delete,
            run: async_compile_job_compile_task_vtable_run,
        },
    },
));

/// {ValidateFunctionsStreamingJobData} holds information that is shared between
/// the {AsyncStreamingProcessor} and the {ValidateFunctionsStreamingJob}. It
/// lives in the {AsyncStreamingProcessor} and is updated from both classes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobData {
    pub units: UniqueArray<ValidateFunctionsStreamingJobDataUnit>,
    pub next_available_unit: AtomicPtr<
        *mut ValidateFunctionsStreamingJobDataUnit,
        __cxx_atomic_base_impl<*mut ValidateFunctionsStreamingJobDataUnit>,
    >,
    pub end_of_available_units: AtomicPtr<
        *mut ValidateFunctionsStreamingJobDataUnit,
        __cxx_atomic_base_impl<*mut ValidateFunctionsStreamingJobDataUnit>,
    >,
    pub found_error: AtomicBool,
    pub detected_features: AtomicWasmDetectedFeatures,
}

impl ValidateFunctionsStreamingJobData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            units: <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::new(),
            next_available_unit: AtomicPtr::<
                *mut ValidateFunctionsStreamingJobDataUnit,
                __cxx_atomic_base_impl<*mut ValidateFunctionsStreamingJobDataUnit>,
            >::new(),
            end_of_available_units: AtomicPtr::<
                *mut ValidateFunctionsStreamingJobDataUnit,
                __cxx_atomic_base_impl<*mut ValidateFunctionsStreamingJobDataUnit>,
            >::new(),
            found_error: AtomicBool::from_d(false),
            detected_features: AtomicWasmDetectedFeatures::new(),
        }
    }
}

impl ValidateFunctionsStreamingJobData {
    #[inline]
    pub unsafe fn add_unit(
        this: *mut Self,
        declared_func_index: i32,
        code: ConstVector<u8>,
        job_handle: *mut JobHandle,
    ) {
        // Write new unit to {*end}, then increment {end}. There is only one thread
        // adding new units, so no further synchronization needed.
        let mut ptr = __atomic_base::<
            *mut ValidateFunctionsStreamingJobDataUnit,
            __cxx_atomic_base_impl<*mut ValidateFunctionsStreamingJobDataUnit>,
        >::load(&raw const (*this).end_of_available_units.base, MEMORY_ORDER_RELAXED);
        // Check invariant: {next <= end}.
        *ptr = ValidateFunctionsStreamingJobDataUnit { func_index: declared_func_index, code };
        ptr = ptr.add(1);
        // Use release semantics, so whoever loads this pointer (using acquire
        // semantics) sees all our previous stores.
        __atomic_base::<
            *mut ValidateFunctionsStreamingJobDataUnit,
            __cxx_atomic_base_impl<*mut ValidateFunctionsStreamingJobDataUnit>,
        >::store(&raw mut (*this).end_of_available_units.base, ptr, MEMORY_ORDER_RELEASE);
        let total_units_added =
            rt::ptr_diff(ptr, <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::begin(&raw const (*this).units))
                as usize;
        // Periodically notify concurrency increase. This has overhead, so avoid
        // calling it too often. As long as threads are still running they will
        // continue processing new units anyway, and if background threads validate
        // faster than we can add units, then only notifying after increasingly long
        // delays is the right thing to do to avoid too many small validation tasks.
        // We notify on each power of two after 16 units, and every 16k units (just
        // to have *some* upper limit and avoiding to pile up too many units).
        // Additionally, notify after receiving the last unit of the module.
        if (total_units_added >= 16 && is_power_of_two_usize(total_units_added))
            || total_units_added % (16i32 * 1024) as usize == 0
            || ptr == <UniqueArray<ValidateFunctionsStreamingJobDataUnit>>::end(&raw const (*this).units)
        {
            ((**(job_handle as *const *const JobHandleVtable)).notify_concurrency_increase)(job_handle);
        }
    }
}

impl ValidateFunctionsStreamingJob {
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::object!(
            validation_zone = Zone::construct(
                WasmEngine::allocator(get_wasm_engine()),
                c"Wasm ValidateFunctionsStreamingJob".as_ptr()
            )
        );
        let mut detected_features = WasmDetectedFeatures::new();
        loop {
            let unit = ValidateFunctionsStreamingJobData::get_unit((*this).data);
            if !ValidateFunctionsStreamingJobDataUnit::to_bool(&raw const unit) {
                break;
            }
            Zone::reset(validation_zone);
            rt::object!(
                VoidResult,
                result = validate_single_function(
                    validation_zone,
                    (*this).module,
                    unit.func_index,
                    unit.code,
                    (*this).enabled_features,
                    &raw mut detected_features
                )
            );
            if VoidResult::failed(result) {
                __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
                    &raw mut (*(*this).data).found_error.base,
                    true,
                    MEMORY_ORDER_RELAXED,
                );
                break;
            }
            // After validating one function, check if we should yield.
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                break;
            }
        }
        ValidateFunctionsStreamingJobData::update_detected_features((*this).data, detected_features);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobVtable {
    pub destroy: unsafe extern "C" fn(*mut ValidateFunctionsStreamingJob),
    pub delete: unsafe extern "C" fn(*mut ValidateFunctionsStreamingJob),
    pub run: unsafe extern "C" fn(*mut ValidateFunctionsStreamingJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const ValidateFunctionsStreamingJob, usize) -> usize,
}

unsafe extern "C" fn validate_functions_streaming_job_vtable_destroy(p0: *mut ValidateFunctionsStreamingJob) {
    ValidateFunctionsStreamingJob::destroy(p0)
}

unsafe extern "C" fn validate_functions_streaming_job_vtable_delete(p0: *mut ValidateFunctionsStreamingJob) {
    ValidateFunctionsStreamingJob::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn validate_functions_streaming_job_vtable_run(
    p0: *mut ValidateFunctionsStreamingJob,
    p1: *mut JobDelegate,
) {
    ValidateFunctionsStreamingJob::run(p0, p1)
}

unsafe extern "C" fn validate_functions_streaming_job_vtable_get_max_concurrency(
    p0: *const ValidateFunctionsStreamingJob,
    p1: usize,
) -> usize {
    ValidateFunctionsStreamingJob::get_max_concurrency(p0, p1)
}

pub static VALIDATE_FUNCTIONS_STREAMING_JOB_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsStreamingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValidateFunctionsStreamingJobVtable {
            destroy: validate_functions_streaming_job_vtable_destroy,
            delete: validate_functions_streaming_job_vtable_delete,
            run: validate_functions_streaming_job_vtable_run,
            get_max_concurrency: validate_functions_streaming_job_vtable_get_max_concurrency,
        },
    },));

impl AsyncCompileJob {
    /// {finish_compile} and {Failed} invalidate the {AsyncCompileJob}, so we only
    /// allow to call them on r-value references to make this clear at call sites.
    /// This function assumes that it is executed in a HandleScope, and that a
    /// context is set on the isolate.
    pub unsafe fn finish_compile(
        this: *mut Self,
        mut native_module: shared_ptr<NativeModule>,
        deserialized_module_object: DirectHandle<WasmModuleObject>,
        cache_hit: bool,
    ) {
        let _native_module = rt::guard(&raw mut native_module);
        Self::prepare_for_removal(this);
        let _job = rt::scoped(WasmEngine::remove_compile_job(get_wasm_engine(), this));
        let isolate = (*this).isolate_specific_info.isolate;
        WasmEngine::use_native_module_in_isolate(get_wasm_engine(), native_module.get(), isolate);
        if (*this).stream.to_bool() {
            StreamingDecoder::notify_native_module_created((*this).stream.arrow(), &raw const native_module);
        }
        let module = NativeModule::module(native_module.arrow());
        let compilation_state = impl_mut(NativeModule::compilation_state(native_module.arrow()));
        // Update the compilation state with feature detected during module decoding
        // and (potentially) validation. We will publish all features below, in the
        // current isolate, so ignore the return value here.
        use_!(Use::new::<WasmDetectedFeatures>(&mut CompilationStateImpl::update_detected_features(
            compilation_state,
            (*this).detected_features
        )));
        // If experimental PGO via files is enabled, load profile information now that
        // we have all wire bytes and know that the module is valid.
        if V8_FLAGS.wasm_pgo_from_file.to_bool() {
            rt::scoped!(unique_ptr<ProfileInformation, default_delete<ProfileInformation>>, pgo_info = load_profile_from_file(module, NativeModule::wire_bytes(native_module.arrow())));
            if pgo_info.to_bool() {
                CompilationStateImpl::apply_pgo_info_late(compilation_state, pgo_info.get());
            }
        }
        let mut module_object = deserialized_module_object;
        let is_after_deserialization = !deserialized_module_object.is_null();
        if !is_after_deserialization {
            // Prepare runtime objects.
            let source_url: string_view = if (*this).stream.to_bool() {
                string::to_string_view(StreamingDecoder::url((*this).stream.arrow()))
            } else {
                string_view::new()
            };
            let script =
                WasmEngine::get_or_create_script(get_wasm_engine(), isolate, &raw const native_module, source_url);
            module_object = WasmModuleObject::make(isolate, script, MaybeDirectHandle::<Map>::new());
        }
        // We should only get here if compilation succeeded.
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !eq_x::<StreamingDecoder>((*this).stream, std::ptr::null_mut::<rt::c_void>()),
            cached: cache_hit,
            deserialized: is_after_deserialization,
            lazy: V8_FLAGS.wasm_lazy_compilation.to_bool(),
            success: true,
            code_size_in_bytes: NativeModule::generated_code_size(native_module.arrow()),
            liftoff_bailout_count: NativeModule::liftoff_bailout_count(native_module.arrow()),
            wall_clock_duration_in_us: -1,
        };
        if !(*this).start_time.base.is_null() {
            let counters = Isolate::counters(isolate);
            // We will only have a compilation time if we did not get the module from
            // cache and if there was a code section.
            if !(*this).compilation_finished_time.base.is_null() {
                let compile_time = (*this).compilation_finished_time.base.sub((*this).start_time);
                let histogram: *mut TimedHistogram = if (*this).stream.to_bool() {
                    Counters::wasm_streaming_compile_wasm_module_time(counters)
                } else {
                    Counters::wasm_async_compile_wasm_module_time(counters)
                };
                TimedHistogram::add_timed_sample(histogram, compile_time);
            }
            let finish_time = TimeTicks::now().base.sub((*this).start_time);
            // For streaming compilation, we distinguish between "compile time" and
            // "finish time" which in particular includes waiting for the download to
            // finish (but also e.g. lookup in the native module cache).
            if (*this).stream.to_bool() {
                TimedHistogram::add_timed_sample(
                    Counters::wasm_streaming_finish_wasm_module_time(counters),
                    finish_time,
                );
            }
            // The UKM event reports the full time until the module is ready.
            compile_event.wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const finish_time);
        }
        DelayedCounterUpdates::publish(&raw mut (*this).delayed_counters, isolate);
        let context_id = Isolate::get_or_register_recorder_context_id(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        );
        Recorder::add_main_thread_event_wasm_module_compiled(
            (*Isolate::metrics_recorder(isolate)).arrow(),
            &raw const compile_event,
            context_id,
        );
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if __optional_storage_base::<WasmModuleDecoded, OptionalDestructBaseTrue<WasmModuleDecoded>>::has_value_2(
            &raw const (*this).decoding_metrics_event.base.base.base.base.base,
        ) {
            Recorder::add_main_thread_event_wasm_module_decoded(
                (*Isolate::metrics_recorder(isolate)).arrow(),
                OptionalWasmModuleDecoded::value_mut(&raw mut (*this).decoding_metrics_event),
                context_id,
            );
        }
        // Finish the wasm script now and make it public to the debugger.
        let script = DirectHandle::<Script>::with_object(
            WasmModuleObject::script(module_object.arrow().arrow().arrow()),
            isolate,
        );
        let sourcemap_symbol = *array::<WasmDebugSymbols, 3>::index(
            &raw const (*module).debug_symbols,
            WasmDebugSymbolsType::SourceMap as usize,
        );
        if !matches!(sourcemap_symbol.type_, WasmDebugSymbolsType::None_) && !sourcemap_symbol.external_url.is_empty() {
            let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(native_module.arrow()));
            let external_url = ModuleWireBytes::get_name_or_null(&raw const wire_bytes, sourcemap_symbol.external_url);
            let src_map_str = MaybeDirectHandle::<String>::from_maybe_handle(Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                string_view::with_s(external_url.data(), external_url.size()),
                AllocationType::Old,
            ));
            Script::set_source_mapping_url(
                script.arrow().arrow().arrow(),
                TaggedObject::from_tagged_impl(src_map_str.to_handle_checked().deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Debug::on_after_compile(Isolate::debug(isolate), script);
        // Publish the detected features in this isolate, once initial compilation
        // is done. Validate should have detected all features.
        publish_detected_features(CompilationStateImpl::detected_features(compilation_state), isolate, true);
        // Also publish any delayed counter updates in the isolate.
        DelayedCounterUpdates::publish(NativeModule::counter_updates(native_module.arrow()), isolate);
        // We might need debug code for the module, if the debugger was enabled while
        // streaming compilation was running. Since handling this while compiling via
        // streaming is tricky, we just remove all code which may have been generated,
        // and compile debug code lazily.
        if !matches!(NativeModule::is_in_debug_state(native_module.arrow()), DebugState::NotDebugging) {
            rt::object!(ref_scope = WasmCodeRefScope::construct());
            NativeModule::remove_compiled_code(native_module.arrow(), RemoveFilter::RemoveNonDebugCode);
        }
        // Finally, log all generated code (it does not matter if this happens
        // repeatedly in case the script is shared).
        NativeModule::log_wasm_codes(native_module.arrow(), isolate, script);
        {
            // We have to make sure that an "incumbent context" is available in case the
            // module's start function calls out to Blink.
            let backup_incumbent_context =
                Utils::to_local::<NativeContext, v8_context::Context>((*this).isolate_specific_info.incumbent_context);
            rt::object!(incumbent = BackupIncumbentScope::construct(backup_incumbent_context));
            CompilationResultResolver::on_compilation_succeeded((*this).resolver.arrow(), module_object);
        }
    }

    pub unsafe fn failed(this: *mut Self, failure_reason: string_view) {
        Self::prepare_for_removal(this);
        // {job} keeps the {this} pointer alive.
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, job = WasmEngine::remove_compile_job(get_wasm_engine(), this));
        let isolate = (*this).isolate_specific_info.isolate;
        if (*this).new_native_module.to_bool() {
            // Publish any delayed counter updates for the "unfinished" native module in
            // the isolate.
            DelayedCounterUpdates::publish(NativeModule::counter_updates((*this).new_native_module.arrow()), isolate);
        }
        if Isolate::has_crash_key_string_callbacks(isolate) {
            // Crash keys allocated via the embedder callback are process-wide and never
            // freed, while mutating a single CrashKey across threads requires external
            // synchronization (e.g. Crashpad's StringAnnotation::Set).
            let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(CRASH_KEY_MUTEX.p())));
            if CRASH_KEY_GUARD.begin() {
                *CRASH_KEY.p() = Isolate::allocate_crash_key_string(
                    isolate,
                    c"v8-wasm-streaming-error".as_ptr(),
                    CrashKeySize::Size1024,
                );
                CRASH_KEY_GUARD.end();
            }
            Isolate::set_crash_key_string(isolate, *CRASH_KEY.p(), failure_reason);
        }
        // Revalidate the whole module to produce a deterministic error message.
        let validate = true;
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                (*this).enabled_features,
                (*this).wire_bytes.module_bytes(),
                validate,
                &raw mut unused_detected_features
            )
        );
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, (*this).api_method_name));
        if Result::<shared_ptr<WasmModule>>::failed(result) {
            ErrorThrower::compile_failed(&raw mut thrower, Result::<shared_ptr<WasmModule>>::error_move(result));
        } else {
            // The only possible reason why {result} might be okay is if the failure
            // was due to compile-time imports checking.
            check!(
                !CompileTimeImports::empty(&raw const (*job.arrow()).compile_imports),
                c"!job->compile_imports_.empty()"
            );
            rt::object!(
                WasmError,
                error = validate_and_set_builtin_imports(
                    (*Result::<shared_ptr<WasmModule>>::value(result)).get(),
                    (*this).wire_bytes.module_bytes(),
                    &raw const (*job.arrow()).compile_imports,
                    &raw mut unused_detected_features
                )
            );
            check!(WasmError::has_error(error), c"error.has_error()");
            ErrorThrower::compile_error(
                &raw mut thrower,
                c"%s".as_ptr(),
                rt::va!(string::c_str(WasmError::message(error))),
            );
        }
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !eq_x::<StreamingDecoder>((*this).stream, std::ptr::null_mut::<rt::c_void>()),
            cached: false,
            deserialized: false,
            lazy: V8_FLAGS.wasm_lazy_compilation.to_bool(),
            success: false,
            code_size_in_bytes: 0,
            liftoff_bailout_count: 0,
            wall_clock_duration_in_us: -1,
        };
        if !(*this).start_time.base.is_null() {
            let duration = TimeTicks::now().base.sub((*this).start_time);
            compile_event.wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const duration);
        }
        let context_id = Isolate::get_or_register_recorder_context_id(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        );
        Recorder::add_main_thread_event_wasm_module_compiled(
            (*Isolate::metrics_recorder(isolate)).arrow(),
            &raw const compile_event,
            context_id,
        );
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if __optional_storage_base::<WasmModuleDecoded, OptionalDestructBaseTrue<WasmModuleDecoded>>::has_value_2(
            &raw const (*this).decoding_metrics_event.base.base.base.base.base,
        ) {
            Recorder::add_main_thread_event_wasm_module_decoded(
                (*Isolate::metrics_recorder(isolate)).arrow(),
                OptionalWasmModuleDecoded::value_mut(&raw mut (*this).decoding_metrics_event),
                context_id,
            );
        }
        DelayedCounterUpdates::publish(&raw mut (*job.arrow()).delayed_counters, isolate);
        CompilationResultResolver::on_compilation_failed(
            (*this).resolver.arrow(),
            DirectHandle::<JSAny>::from_direct_handle_js_object(ErrorThrower::reify(&raw mut thrower)),
        );
    }
}

impl AsyncStreamingProcessor {
    pub unsafe fn destroy(this: *mut Self) {
        // When we receive a context_disposed_notification before the stream ends,
        // we might still have a running validation job. Terminate that before
        // freeing {validate_functions_job_data}.
        if (*this).validate_functions_job_handle.to_bool() {
            let object = (*this).validate_functions_job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
        if (*this).owns_cache_entry {
            WasmEngine::streaming_compilation_failed(
                get_wasm_engine(),
                (*this).prefix_hasher.hash(),
                (*(*this).job).enabled_features,
                &raw const (*(*this).job).compile_imports,
            );
        }
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(
            &raw mut (*this).validate_functions_job_handle,
        );
        ValidateFunctionsStreamingJobData::destroy(&raw mut (*this).validate_functions_job_data);
        unique_ptr::<CompilationUnitBuilder, default_delete<CompilationUnitBuilder>>::destroy_2::<()>(
            &raw mut (*this).compilation_unit_builder,
        );
        ModuleDecoder::destroy(&raw mut (*this).decoder);
        StreamingProcessor::destroy(this as *mut StreamingProcessor);
    }
}

impl AsyncStreamingProcessor {
    /// Process a function body.
    pub unsafe fn process_function_body(this: *mut Self, bytes: ConstVector<u8>, offset: u32) -> bool {
        if FlagValues::TRACE_WASM_STREAMING.to_bool() {
            print_f(c"Process function body %d ...\n".as_ptr(), rt::va!((*this).num_functions));
        }
        let func_index = (*ModuleDecoder::module(&raw const (*this).decoder))
            .num_imported_functions
            .wrapping_add((*this).num_functions as u32);
        (*this).num_functions = (*this).num_functions.wrapping_add(1);
        // In case of {prefix_cache_hit} we still need the function body to be
        // decoded. Otherwise a later cache miss cannot be handled.
        // Note: since {decoder} is a {ModuleDecoder}, it doesn't actually decode
        // or validate the instructions in the function body; it only sets the right
        // {WireBytesRef} on the {WasmFunction}.
        ModuleDecoder::decode_function_body(&raw mut (*this).decoder, func_index, bytes.size() as u32, offset);
        if (*this).prefix_cache_hit {
            // Don't compile yet if we might have a cache hit.
            return true;
        }
        let module = ModuleDecoder::module(&raw const (*this).decoder) as *const WasmModule;
        let enabled_features = (*(*this).job).enabled_features;
        // For async streaming compilation, we instruct the compile task (if any)
        // to take care of validation. For lazily compiled functions, we create a
        // validation task. See {decode_wasm_module} for an overview of the function
        // body validation strategy.
        let compilation_state = impl_mut(NativeModule::compilation_state((*(*this).job).new_native_module.arrow()));
        let compiled = CompilationStateImpl::initialize_compilation_unit_for_single_function(
            compilation_state,
            (*this).compilation_unit_builder.get(),
            func_index as i32,
            MUST_VALIDATE,
        );
        if !compiled {
            if !(*this).validate_functions_job_handle.to_bool() {
                ValidateFunctionsStreamingJobData::initialize(
                    &raw mut (*this).validate_functions_job_data,
                    (*module).num_declared_functions as i32,
                );
                unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
                    &raw mut (*this).validate_functions_job_handle,
                    &mut rt::scoped(Platform::create_job(
                        V8::get_current_platform(),
                        TaskPriority::UserVisible,
                        unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                            unique_ptr<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>>,
                            ValidateFunctionsStreamingJob,
                        >(
                            &mut rt::scoped(make_unique::<
                                ValidateFunctionsStreamingJob,
                                unique_ptr<
                                    ValidateFunctionsStreamingJob,
                                    default_delete<ValidateFunctionsStreamingJob>,
                                >,
                            >(ValidateFunctionsStreamingJob::new(
                                module,
                                enabled_features,
                                &raw mut (*this).validate_functions_job_data,
                            )))
                            .0,
                        ),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_399_VALUE.p() }),
                    ))
                    .0,
                );
            }
            // {bytes} is part of a section buffer owned by the streaming decoder. The
            // streaming decoder is held alive by the {AsyncCompileJob}, so we can just
            // use the {bytes} vector as long as the {AsyncCompileJob} is still running.
            ValidateFunctionsStreamingJobData::add_unit(
                &raw mut (*this).validate_functions_job_data,
                func_index as i32,
                bytes,
                (*this).validate_functions_job_handle.get(),
            );
        }
        true
    }

    /// Finish the processing of the stream.
    pub unsafe fn on_finished_stream(this: *mut Self, bytes: *mut UniqueArray<u8, *const u8>, after_error: bool) {
        trace_streaming!(c"Finish stream...\n".as_ptr());
        rt::scoped!(string, failure_reason = string::new());
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            module_result = ModuleDecoder::finish_decoding(&raw mut (*this).decoder)
        );
        if Result::<shared_ptr<WasmModule>>::failed(module_result) {
            {
                rt::temp!(t, string);
                add_str_copy(
                    t.p(),
                    c"ModuleDecoder: ".as_ptr(),
                    WasmError::message(Result::<shared_ptr<WasmModule>>::error(module_result)),
                );
                string::assign_move(&raw mut failure_reason, t.live());
            }
        } else if after_error {
            // `after_error` was passed in as true from StreamingDecoder, but
            // ModuleDecoder did not fail (e.g. unexpected EOF or varint error).
            string::assign_str_2(&raw mut failure_reason, c"StreamingDecoder failed".as_ptr());
        }
        if (*this).validate_functions_job_handle.to_bool() {
            // Wait for background validation to finish, then check if a validation
            // error was found.
            // TODO(13447): Do not block here; register validation as another finisher
            // instead.
            let object = (*this).validate_functions_job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
            unique_ptr::<JobHandle, default_delete<JobHandle>>::reset_job_handle(
                &raw mut (*this).validate_functions_job_handle,
                std::ptr::null_mut::<JobHandle>(),
            );
            if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::to_bool(
                &raw const (*this).validate_functions_job_data.found_error.base,
            ) && string::empty(&raw const failure_reason)
            {
                string::assign_str_2(&raw mut failure_reason, c"FunctionValidation failed".as_ptr());
            }
            let a = __atomic_base::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
                &raw const (*this).validate_functions_job_data.detected_features.base,
                MEMORY_ORDER_RELAXED,
            )
            .base;
            EnumSet::<WasmDetectedFeature, usize>::bitor_assign(&raw mut (*(*this).job).detected_features.base, a);
        }
        (*(*this).job).wire_bytes =
            ModuleWireBytes::new(ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)));
        UniqueArray::<u8, *const u8>::assign(&raw mut (*(*this).job).bytes_copy, bytes);
        if string::empty(&raw const failure_reason) {
            let mut detected_imports_features = WasmDetectedFeatures::new();
            // TODO(jkummerow): We should probably do this before creating compilation
            // tasks while processing the code section.
            {
                rt::object!(
                    WasmError,
                    error = validate_and_set_builtin_imports(
                        (*Result::<shared_ptr<WasmModule>>::value(module_result)).get(),
                        (*(*this).job).wire_bytes.module_bytes(),
                        &raw const (*(*this).job).compile_imports,
                        &raw mut detected_imports_features
                    )
                );
                if WasmError::to_bool(error) {
                    {
                        rt::temp!(t, string);
                        add_str_copy(t.p(), c"ValidateBuiltinImports: ".as_ptr(), WasmError::message(error));
                        string::assign_move(&raw mut failure_reason, t.live());
                    }
                } else {
                    EnumSet::<WasmDetectedFeature, usize>::bitor_assign(
                        &raw mut (*(*this).job).detected_features.base,
                        detected_imports_features.base,
                    );
                }
            }
        }
        // Record event metrics.
        let mut decode_event = WasmModuleDecoded {
            async_: true,
            streamed: true,
            success: string::empty(&raw const failure_reason),
            module_size_in_bytes: (*(*this).job).wire_bytes.length(),
            function_count: (*this).num_functions as usize,
            wall_clock_duration_in_us: -1,
        };
        if !(*(*this).job).start_time.base.is_null() {
            let duration = TimeTicks::now().base.sub((*(*this).job).start_time);
            decode_event.wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const duration);
        }
        let isolate = (*(*this).job).isolate_specific_info.isolate;
        Recorder::add_main_thread_event_wasm_module_decoded(
            (*Isolate::metrics_recorder(isolate)).arrow(),
            &raw const decode_event,
            (*(*this).job).isolate_specific_info.context_id,
        );
        if !string::empty(&raw const failure_reason) {
            if (*this).owns_cache_entry {
                // Clean up the temporary cache entry.
                WasmEngine::streaming_compilation_failed(
                    get_wasm_engine(),
                    (*this).prefix_hasher.hash(),
                    (*(*this).job).enabled_features,
                    &raw const (*(*this).job).compile_imports,
                );
                (*this).owns_cache_entry = false;
            }
            AsyncCompileJob::do_sync::<*mut string, AsyncCompileJobFail, string>((*this).job, &raw mut failure_reason);
            return;
        }
        rt::scoped!(
            shared_ptr<WasmModule>,
            module = <shared_ptr<WasmModule>>::new_move(Result::<shared_ptr<WasmModule>>::value_move(module_result))
        );
        if (*this).prefix_cache_hit {
            // Restart as an asynchronous, non-streaming compilation. Most likely
            // {PrepareNativeModule} will get the native module from the cache.
            let mut code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
            // start_compilation
            // functions_are_validated
            AsyncCompileJob::do_async_prepare_native_module(
                (*this).job,
                &raw mut module,
                &mut true,
                &mut false,
                &raw mut code_size_estimate,
            );
            return;
        }
        // Record the size of the wire bytes and the number of functions. In
        // synchronous and asynchronous (non-streaming) compilation, this happens in
        // {decode_wasm_module}.
        let module_size_histogram = Counters::wasm_wasm_module_size_bytes(Isolate::counters(isolate));
        Histogram::add_sample(module_size_histogram, (*(*this).job).wire_bytes.module_bytes().length());
        let num_functions_histogram = Counters::wasm_functions_per_wasm_module(Isolate::counters(isolate));
        Histogram::add_sample(num_functions_histogram, (*this).num_functions);
        rt::scoped!(
            shared_ptr<NativeModule>,
            final_native_module = <shared_ptr<NativeModule>>::new_copy((*(*this).job).new_native_module)
        );
        let mut cache_hit = false;
        if !final_native_module.to_bool() {
            // We are processing a WebAssembly module without code section. Create the
            // native module now (would otherwise happen in {PrepareNativeModule} or
            // {process_code_section_header}).
            let code_size_estimate_2: usize = 0;
            {
                rt::temp!(t, TupleNativeModule);
                *t.p() = AsyncCompileJob::get_or_create_native_module(
                    (*this).job,
                    shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr(&raw mut module),
                    code_size_estimate_2,
                );
                let a = t.live();
                tuple_2::<*mut shared_ptr<NativeModule>, *mut bool>::assign::<TupleNativeModule>(
                    &mut tie::<
                        *mut shared_ptr<NativeModule>,
                        *mut bool,
                        tuple_2<*mut shared_ptr<NativeModule>, *mut bool>,
                    >(&raw mut final_native_module, &raw mut cache_hit),
                    a,
                );
            }
            if !cache_hit {
                // Modules without code sections are not initialized via the normal path
                // (as {process_code_section_header} is never called). Thus initialize
                // compilation progress here.
                CompilationStateImpl::initialize_compilation_progress(
                    impl_mut(NativeModule::compilation_state(final_native_module.arrow())),
                    std::ptr::null_mut::<ProfileInformation>(),
                );
            }
        } else {
            {
                rt::temp!(t, UniqueArray<u8, *const u8>);
                NativeModule::set_wire_bytes(final_native_module.arrow(), {
                    UniqueArray::<u8, *const u8>::construct(t.p(), &raw mut (*(*this).job).bytes_copy);
                    t.live()
                });
            }
        }
        if V8_FLAGS.wasm_num_compilation_tasks.to_i32() == 0 || FlagValues::WASM_JITLESS.to_bool() {
            // In single-threaded mode there are no worker tasks that will do the
            // compilation. We call {wait_for_blocking_compile_job} here so that the current
            // thread participates and finishes the compilation.
            CompilationStateImpl::wait_for_blocking_compile_job(impl_mut(NativeModule::compilation_state(
                final_native_module.arrow(),
            )));
        }
        // Only decrement the finisher count *after* setting the wire bytes. The
        // native module needs to be ready to use when the last finisher is done.
        let needs_finish = AsyncCompileJob::decrement_and_check_finisher_count((*this).job);
        if !cache_hit && needs_finish {
            let failed =
                CompilationState::failed(NativeModule::compilation_state((*(*this).job).new_native_module.arrow()));
            <shared_ptr<NativeModule>>::assign_move(
                &raw mut final_native_module,
                &mut rt::scoped(WasmEngine::update_native_module_cache(
                    get_wasm_engine(),
                    failed,
                    <shared_ptr<NativeModule>>::new_copy((*(*this).job).new_native_module),
                    isolate,
                ))
                .0,
            );
            (*this).owns_cache_entry = false;
            if failed {
                AsyncCompileJob::do_sync::<*const [i8; 24], AsyncCompileJobFail, *const [i8; 24]>(
                    (*this).job,
                    rt::literal(b"CompilationState failed\0"),
                );
                return;
            }
        }
        if needs_finish {
            // Always defer completion to a non-nestable foreground task. Embedders
            // such as Blink can call `WasmStreaming::finish` inside an API interrupt
            // (crbug.com/580857997) or while author script is forbidden via
            // `blink::ScriptForbiddenScope` (which does not set V8's
            // `DisallowJavascriptExecutionScope`, see crbug.com/590127500), where
            // resolving compilation promises or running instantiation JS synchronously
            // on the `finish` call stack is unsafe.
            AsyncCompileJob::do_sync::<*mut shared_ptr<NativeModule>, FinishCompilation, shared_ptr<NativeModule>>(
                (*this).job,
                &raw mut final_native_module,
            );
        }
    }

    pub unsafe fn on_abort(this: *mut Self) {
        trace_streaming!(c"Abort stream...\n".as_ptr());
        if (*this).validate_functions_job_handle.to_bool() {
            let object = (*this).validate_functions_job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
            unique_ptr::<JobHandle, default_delete<JobHandle>>::reset_job_handle(
                &raw mut (*this).validate_functions_job_handle,
                std::ptr::null_mut::<JobHandle>(),
            );
        }
        if (*this).owns_cache_entry {
            // Clean up the temporary cache entry.
            WasmEngine::streaming_compilation_failed(
                get_wasm_engine(),
                (*this).prefix_hasher.hash(),
                (*(*this).job).enabled_features,
                &raw const (*(*this).job).compile_imports,
            );
            (*this).owns_cache_entry = false;
        }
        // {Abort} invalidates the {AsyncCompileJob}, which in turn deletes {this}.
        AsyncCompileJob::abort((*this).job);
    }
}

impl CompilationStateImpl {
    /// Call right after the constructor, after the {compilation_state} field in
    /// the {NativeModule} has been initialized.
    pub unsafe fn init_compile_job(this: *mut Self) {
        // Create the job, but don't spawn workers yet. This will happen on
        // {notify_concurrency_increase}.
        unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
            &raw mut (*this).blocking_liftoff_compile_job,
            &mut rt::scoped(Platform::create_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                    unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>>,
                    BackgroundCompileJob,
                >(
                    &mut rt::scoped(make_unique_background_compile_job(
                        (*this).native_module_weak,
                        &mut CompilationPhase::BlockingLiftoff,
                        &mut IsolateGroup::current(),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_839_VALUE.p() }),
            ))
            .0,
        );
        unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
            &raw mut (*this).nonblocking_compile_job,
            &mut rt::scoped(Platform::create_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                    unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>>,
                    BackgroundCompileJob,
                >(
                    &mut rt::scoped(make_unique_background_compile_job(
                        (*this).native_module_weak,
                        &mut CompilationPhase::Nonblocking,
                        &mut IsolateGroup::current(),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_155_VALUE.p() }),
            ))
            .0,
        );
    }

    /// Inserts new functions to compile and kicks off compilation.
    pub unsafe fn commit_compilation_units(
        this: *mut Self,
        blocking_liftoff_units: Vector<WasmCompilationUnit>,
        nonblocking_units: Vector<WasmCompilationUnit>,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if !blocking_liftoff_units.empty() || !nonblocking_units.empty() {
            CompilationUnitQueues::add_units(
                &raw mut (*this).compilation_unit_queues,
                blocking_liftoff_units,
                nonblocking_units,
                NativeModule::module((*this).native_module),
            );
        }
        if !blocking_liftoff_units.empty() {
            let object = (*this).blocking_liftoff_compile_job.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        }
        if !nonblocking_units.empty() {
            let object = (*this).nonblocking_compile_job.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        }
    }

    pub unsafe fn add_nonblocking_priority_compilation_unit(
        this: *mut Self,
        unit: WasmCompilationUnit,
        priority: usize,
    ) {
        CompilationUnitQueues::add_nonblocking_priority_unit(&raw mut (*this).compilation_unit_queues, unit, priority);
        // We should not have a {CodeSpaceWriteScope} open at this point, as
        // {notify_concurrency_increase} can spawn new threads which could inherit PKU
        // permissions (which would be a security issue).
        let object = (*this).nonblocking_compile_job.arrow();
        ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerCodeCachingAfterTimeoutTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut TriggerCodeCachingAfterTimeoutTask),
    pub delete: unsafe extern "C" fn(*mut TriggerCodeCachingAfterTimeoutTask),
    pub run: unsafe extern "C" fn(*mut TriggerCodeCachingAfterTimeoutTask),
}

unsafe extern "C" fn trigger_code_caching_after_timeout_task_vtable_destroy(
    p0: *mut TriggerCodeCachingAfterTimeoutTask,
) {
    TriggerCodeCachingAfterTimeoutTask::destroy(p0)
}

unsafe extern "C" fn trigger_code_caching_after_timeout_task_vtable_delete(
    p0: *mut TriggerCodeCachingAfterTimeoutTask,
) {
    TriggerCodeCachingAfterTimeoutTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn trigger_code_caching_after_timeout_task_vtable_run(p0: *mut TriggerCodeCachingAfterTimeoutTask) {
    TriggerCodeCachingAfterTimeoutTask::run(p0)
}

pub static TRIGGER_CODE_CACHING_AFTER_TIMEOUT_TASK_VTABLE: rt::Const<(
    rt::VTable<TriggerCodeCachingAfterTimeoutTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TriggerCodeCachingAfterTimeoutTaskVtable {
        destroy: trigger_code_caching_after_timeout_task_vtable_destroy,
        delete: trigger_code_caching_after_timeout_task_vtable_delete,
        run: trigger_code_caching_after_timeout_task_vtable_run,
    },
},));

impl CompilationStateImpl {
    pub unsafe fn wait_for_blocking_compile_job(this: *mut Self) {
        let object = (*this).blocking_liftoff_compile_job.arrow();
        if ((**(object as *const *const JobHandleVtable)).is_valid)(object) {
            let object_2 = (*this).blocking_liftoff_compile_job.arrow();
            ((**(object_2 as *const *const JobHandleVtable)).join)(object_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TierUpAllFunctionsDummyDelegateVtable {
    pub should_yield: unsafe extern "C" fn(*mut TierUpAllFunctionsDummyDelegate) -> bool,
    pub notify_concurrency_increase: unsafe extern "C" fn(*mut TierUpAllFunctionsDummyDelegate),
    pub get_task_id: unsafe extern "C" fn(*mut TierUpAllFunctionsDummyDelegate) -> u8,
    pub is_joining_thread: unsafe extern "C" fn(*const TierUpAllFunctionsDummyDelegate) -> bool,
}

unsafe extern "C" fn tier_up_all_functions_dummy_delegate_vtable_should_yield(
    p0: *mut TierUpAllFunctionsDummyDelegate,
) -> bool {
    TierUpAllFunctionsDummyDelegate::should_yield(p0)
}

unsafe extern "C" fn tier_up_all_functions_dummy_delegate_vtable_notify_concurrency_increase(
    p0: *mut TierUpAllFunctionsDummyDelegate,
) {
    TierUpAllFunctionsDummyDelegate::notify_concurrency_increase(p0)
}

unsafe extern "C" fn tier_up_all_functions_dummy_delegate_vtable_get_task_id(
    p0: *mut TierUpAllFunctionsDummyDelegate,
) -> u8 {
    TierUpAllFunctionsDummyDelegate::get_task_id(p0)
}

unsafe extern "C" fn tier_up_all_functions_dummy_delegate_vtable_is_joining_thread(
    p0: *const TierUpAllFunctionsDummyDelegate,
) -> bool {
    TierUpAllFunctionsDummyDelegate::is_joining_thread(p0)
}

pub static TIER_UP_ALL_FUNCTIONS_DUMMY_DELEGATE_VTABLE: rt::Const<
    (rt::VTable<TierUpAllFunctionsDummyDelegateVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TierUpAllFunctionsDummyDelegateVtable {
        should_yield: tier_up_all_functions_dummy_delegate_vtable_should_yield,
        notify_concurrency_increase: tier_up_all_functions_dummy_delegate_vtable_notify_concurrency_increase,
        get_task_id: tier_up_all_functions_dummy_delegate_vtable_get_task_id,
        is_joining_thread: tier_up_all_functions_dummy_delegate_vtable_is_joining_thread,
    },
},));
