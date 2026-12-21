// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-compiler.cc, src/wasm/module-compiler.h
// What libv8.so has in another form than src/wasm/module_compiler.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PlatformVtable};

impl CompilationStateImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        let object = self.blocking_liftoff_compile_job.arrow();
        if ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw()) {
            let object_2 = self.blocking_liftoff_compile_job.arrow();
            ((*object_2.cast::<Ptr<JobHandleVtable>>()).cancel_and_detach)(object_2.raw());
        }
        let object_2 = self.nonblocking_compile_job.arrow();
        if ((*object_2.cast::<Ptr<JobHandleVtable>>()).is_valid)(object_2.raw()) {
            let object_3 = self.nonblocking_compile_job.arrow();
            ((*object_3.cast::<Ptr<JobHandleVtable>>()).cancel_and_detach)(object_3.raw());
        }
        rt::destroy_array(self.publish_state.p().cast::<PublishState>(), rt::len(self.publish_state.p()));
        self.compilation_progress.destroy();
        self.callbacks.destroy_2();
        self.callbacks_mutex.destroy();
        self.wire_bytes_storage.destroy();
        self.nonblocking_compile_job.destroy::<(), (), (), ()>();
        self.blocking_liftoff_compile_job.destroy::<(), (), (), ()>();
        self.mutex.destroy();
        self.compilation_unit_queues.destroy();
        self.native_module_weak.destroy();
    }
}

pub unsafe fn initial_tiering_budget(function: Ptr<WasmFunction>) -> u32 {
    // With a single worker thread there are at most two processors. Then the
    // program itself has to wait for some of the compilation, which only pays off
    // for functions that are very hot.
    let object = V8::get_current_platform();
    if ((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw()) <= 1 {
        return V8_FLAGS.wasm_tiering_budget.to_value() as u32;
    }
    // Compiling a function takes about as long as its size demands. So a small
    // function pays off its compilation after less time than a large one.
    let code_size = WasmCodeManager::estimate_liftoff_code_size(function.code.length() as i32);
    code_size
        .wrapping_mul(V8_FLAGS.wasm_tiering_runs.value().max(1) as usize)
        .min(V8_FLAGS.wasm_tiering_budget.to_value() as usize) as u32
}

/// Run by the {BackgroundCompileJob} (on any thread).
pub unsafe fn execute_compilation_units(
    mut native_module: weak_ptr<NativeModule>,
    delegate: Ptr<JobDelegate>,
    phase: CompilationPhase,
) -> CompilationExecutionResult {
    let _native_module = rt::guard(native_module.p());
    // Compilation must be disabled in jitless mode.
    check!(!FlagValues::WASM_JITLESS.to_value(), c"!v8_flags.wasm_jitless");
    // These fields are initialized in a {BackgroundCompileScope} before
    // starting compilation.
    rt::scoped!(OptionalCompilationEnv, env = OptionalCompilationEnv::new());
    rt::scoped!(shared_ptr<WireBytesStorage>, wire_bytes = <shared_ptr<WireBytesStorage>>::new());
    rt::scoped!(shared_ptr<WasmModule>, module = <shared_ptr<WasmModule>>::new());
    // Task 0 is any main thread (there might be multiple from multiple isolates),
    // worker threads start at 1 (thus the "+ 1").
    const { assert!(MAIN_TASK_ID as i32 == 0) };
    let task_id: i32 = if !delegate.is_null() {
        (((*delegate.cast::<Ptr<JobDelegateVtable>>()).get_task_id)(delegate.raw()) as i32).wrapping_add(1)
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
    let queue: Ptr<CompilationUnitQueuesQueue>;
    let mut unit: optional_3<WasmCompilationUnit>;
    {
        rt::scoped!(
            BackgroundCompileScope,
            compile_scope = BackgroundCompileScope::new(weak_ptr::new_copy(native_module))
        );
        if compile_scope.cancelled() {
            return CompilationExecutionResult::Yield;
        }
        env.emplace_with_arg::<CompilationEnv, CompilationEnv, ()>(Ptr::to(
            &mut rt::scoped(CompilationEnv::for_module(compile_scope.native_module())).0,
        ));
        wire_bytes.assign_move(Ptr::to(&mut rt::scoped(compile_scope.compilation_state().get_wire_bytes_storage()).0));
        module.assign_move(Ptr::to(&mut rt::scoped(compile_scope.native_module().shared_module()).0));
        queue = compile_scope.compilation_state().get_queue_for_compile_task(task_id);
        unit = compile_scope.compilation_state().get_next_compilation_unit(queue, phase);
        if !unit.to_bool() {
            return CompilationExecutionResult::NoMoreUnits;
        }
    }
    if FlagValues::TRACE_WASM_COMPILER.to_value() {
        printf(c"ExecuteCompilationUnits (task id %d)\n".p(), rt::va!(task_id));
    }
    rt::scoped!(vector<WasmCompilationResult, allocator<WasmCompilationResult>>, results_to_publish = vector::<WasmCompilationResult, allocator<WasmCompilationResult>>::new());
    // The number of units in the current batch which were published before its
    // end, see {hot_function_finished} below.
    let mut num_published_early: usize = 0;
    loop {
        let current_tier = unit.arrow_mut().tier();
        get_compilation_event_name(*unit.value_mut(), env.value_mut());
        while unit.arrow_mut().tier() == current_tier {
            // Track detected features on a per-function basis before collecting them
            // into {global_detected_features}.
            let mut per_function_detected_features = WasmDetectedFeatures::new();
            // (asynchronous): Execute the compilation.
            rt::object!(
                WasmCompilationResult,
                result = unit.arrow_mut().execute_compilation(
                    env.value_mut(),
                    wire_bytes.get(),
                    counter_updates,
                    per_function_detected_features.p()
                )
            );
            global_detected_features.add_2(per_function_detected_features.base);
            let compilation_succeeded = result.succeeded();
            let result_tier = result.result_tier;
            // We don't eagerly compile import wrappers any more.
            results_to_publish.emplace_back_with_arg_2::<WasmCompilationResult, WasmCompilationResult>(result);
            let yield_ =
                !delegate.is_null() && ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw());
            // (synchronized): Publish the compilation result and get the next unit.
            rt::scoped!(
                BackgroundCompileScope,
                compile_scope = BackgroundCompileScope::new(weak_ptr::new_copy(native_module))
            );
            if compile_scope.cancelled() {
                return CompilationExecutionResult::Yield;
            }
            if !compilation_succeeded {
                compile_scope.compilation_state().set_error();
                return CompilationExecutionResult::NoMoreUnits;
            }
            if matches!(unit.arrow_mut().for_debugging(), ForDebugging::NotForDebugging) && result_tier != current_tier
            {
                compile_scope.native_module().add_liftoff_bailout();
            }
            // Yield or get next unit.
            if yield_
                || !({
                    unit = compile_scope.compilation_state().get_next_compilation_unit(queue, phase);
                    unit.p()
                })
                .to_bool()
            {
                rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, unpublished_code = compile_scope.native_module().add_compiled_code_vector(vector_of(results_to_publish.p())));
                compile_scope.native_module().counter_updates().add_all(counter_updates);
                results_to_publish.clear_2();
                // Flush detected features before publishing code, which may trigger
                // {FinishedBlockingCompilation} and publish detected features.
                compile_scope.compilation_state().on_detected_features(global_detected_features);
                compile_scope.compilation_state().schedule_publish_compilation_results(
                    Ptr::to(&mut rt::scoped(vector::new_move(unpublished_code)).0),
                    phase,
                    /* batch_finished= */ true,
                );
                return if yield_ {
                    CompilationExecutionResult::Yield
                } else {
                    CompilationExecutionResult::NoMoreUnits
                };
            }
            // Publish after finishing a certain amount of units, to avoid
            // contention when all threads publish at the end.
            let batch_full = queue.should_publish(num_published_early.wrapping_add(results_to_publish.size()) as i32);
            // Also publish each time the compilation tier changes from Liftoff to
            // TurboFan, such that we immediately publish the baseline compilation
            // results to start execution, and do not wait for a batch to fill up.
            let liftoff_finished =
                unit.arrow_mut().tier() != current_tier && matches!(unit.arrow_mut().tier(), ExecutionTier::Turbofan);
            // With dynamic tiering, TurboFan compiles functions which are hot right
            // now, and their slower Liftoff code runs until the new code is
            // published. Hence do not make them wait for other units. There is no
            // contention, because compiling a function takes much longer than
            // publishing it.
            let hot_function_finished =
                V8_FLAGS.wasm_dynamic_tiering.to_value() && matches!(current_tier, ExecutionTier::Turbofan);
            let batch_finished = batch_full || liftoff_finished;
            if batch_finished || hot_function_finished {
                num_published_early =
                    if batch_finished { 0 } else { num_published_early.wrapping_add(results_to_publish.size()) };
                rt::object!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, unpublished_code = compile_scope.native_module().add_compiled_code_vector(vector_of(results_to_publish.p())));
                results_to_publish.clear_2();
                // Flush detected features before publishing code, which may trigger
                // {FinishedBlockingCompilation} and publish detected features.
                compile_scope.compilation_state().on_detected_features(global_detected_features);
                global_detected_features = WasmDetectedFeatures::new();
                compile_scope.compilation_state().schedule_publish_compilation_results(
                    Ptr::to(&mut rt::scoped(vector::new_move(unpublished_code)).0),
                    phase,
                    batch_finished,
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

unsafe extern "C" fn background_compile_job_vtable_destroy(p0: *mut BackgroundCompileJob) { (*p0).destroy() }

unsafe extern "C" fn background_compile_job_vtable_delete(p0: *mut BackgroundCompileJob) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn background_compile_job_vtable_run(p0: *mut BackgroundCompileJob, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn background_compile_job_vtable_get_max_concurrency(
    p0: *const BackgroundCompileJob,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static BACKGROUND_COMPILE_JOB_VTABLE: rt::Const<(rt::VTable<BackgroundCompileJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BackgroundCompileJobVtable {
            destroy: background_compile_job_vtable_destroy,
            delete: background_compile_job_vtable_delete,
            run: background_compile_job_vtable_run,
            get_max_concurrency: background_compile_job_vtable_get_max_concurrency,
        },
    },));

unsafe extern "C" fn async_compile_job_compile_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(AsyncCompileJobCompileTask, base.base_task))
        .cast::<AsyncCompileJobCompileTask>()
        .destroy()
}

unsafe extern "C" fn async_compile_job_compile_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(AsyncCompileJobCompileTask, base.base_task))
        .cast::<AsyncCompileJobCompileTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(AsyncCompileJobCompileTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn async_compile_job_compile_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static ASYNC_COMPILE_JOB_COMPILE_TASK_VTABLE: rt::Const<(
    rt::VTable<AsyncCompileJobCompileTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncCompileJobCompileTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AsyncCompileJobCompileTask, base.base_task) as isize),
        type_info: ptr::null(),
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
        Ptr<ValidateFunctionsStreamingJobDataUnit>,
        __cxx_atomic_base_impl<Ptr<ValidateFunctionsStreamingJobDataUnit>>,
    >,
    pub end_of_available_units: AtomicPtr<
        Ptr<ValidateFunctionsStreamingJobDataUnit>,
        __cxx_atomic_base_impl<Ptr<ValidateFunctionsStreamingJobDataUnit>>,
    >,
    pub found_error: AtomicBool,
    pub detected_features: AtomicWasmDetectedFeatures,
}

impl ValidateFunctionsStreamingJobData {
    #[inline]
    pub unsafe fn add_unit(&self, declared_func_index: i32, code: Vector<u8>, job_handle: Ptr<JobHandle>) {
        // Write new unit to {*end}, then increment {end}. There is only one thread
        // adding new units, so no further synchronization needed.
        let mut ptr = self.end_of_available_units.load(MEMORY_ORDER_RELAXED);
        // Check invariant: {next <= end}.
        *ptr.m() = ValidateFunctionsStreamingJobDataUnit { func_index: declared_func_index, code };
        ptr = ptr.add(1);
        // Use release semantics, so whoever loads this pointer (using acquire
        // semantics) sees all our previous stores.
        self.end_of_available_units.store(ptr, MEMORY_ORDER_RELEASE);
        let total_units_added = rt::ptr_diff(ptr, self.units.begin()) as usize;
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
            || ptr == self.units.end()
        {
            ((*job_handle.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(job_handle.raw());
        }
    }
}

impl ValidateFunctionsStreamingJob {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        rt::object!(
            validation_zone = Zone::construct(get_wasm_engine().allocator(), c"Wasm ValidateFunctionsStreamingJob".p())
        );
        let mut detected_features = WasmDetectedFeatures::new();
        loop {
            let unit = self.data.get_unit();
            if !unit.to_bool() {
                break;
            }
            validation_zone.reset();
            rt::object!(
                VoidResult,
                result = validate_single_function(
                    validation_zone,
                    self.module,
                    unit.func_index,
                    unit.code,
                    self.enabled_features,
                    detected_features.p()
                )
            );
            if result.failed() {
                AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                    &self.data.found_error,
                    true,
                    MEMORY_ORDER_RELAXED,
                );
                break;
            }
            // After validating one function, check if we should yield.
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                break;
            }
        }
        self.data.update_detected_features(detected_features);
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
    (*p0).destroy()
}

unsafe extern "C" fn validate_functions_streaming_job_vtable_delete(p0: *mut ValidateFunctionsStreamingJob) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn validate_functions_streaming_job_vtable_run(
    p0: *mut ValidateFunctionsStreamingJob,
    p1: *mut JobDelegate,
) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn validate_functions_streaming_job_vtable_get_max_concurrency(
    p0: *const ValidateFunctionsStreamingJob,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static VALIDATE_FUNCTIONS_STREAMING_JOB_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsStreamingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
        &self,
        mut native_module: shared_ptr<NativeModule>,
        deserialized_module_object: DirectHandle<WasmModuleObject>,
        cache_hit: bool,
    ) {
        let _native_module = rt::guard(native_module.p());
        self.prepare_for_removal();
        let _job = rt::scoped(get_wasm_engine().remove_compile_job(self.p()));
        let isolate = self.isolate_specific_info.isolate;
        get_wasm_engine().use_native_module_in_isolate(native_module.get(), isolate);
        if self.stream.to_bool() {
            self.stream.notify_native_module_created(native_module.p());
        }
        let module = native_module.module();
        let compilation_state = impl_mut(native_module.compilation_state());
        // Update the compilation state with feature detected during module decoding
        // and (potentially) validation. We will publish all features below, in the
        // current isolate, so ignore the return value here.
        use_2!(Use::new(Ptr::to(&mut compilation_state.update_detected_features(self.detected_features))));
        // If experimental PGO via files is enabled, load profile information now that
        // we have all wire bytes and know that the module is valid.
        if V8_FLAGS.wasm_pgo_from_file.to_value() {
            rt::scoped!(unique_ptr<ProfileInformation, default_delete<ProfileInformation>>, pgo_info = load_profile_from_file(module, native_module.wire_bytes()));
            if pgo_info.to_bool() {
                compilation_state.apply_pgo_info_late(pgo_info.get());
            }
        }
        let mut module_object = deserialized_module_object;
        let is_after_deserialization = !deserialized_module_object.is_null();
        if !is_after_deserialization {
            // Prepare runtime objects.
            let source_url: string_view =
                if self.stream.to_bool() { self.stream.url().to_basic_string_view() } else { string_view::new() };
            let script = get_wasm_engine().get_or_create_script(isolate, native_module.p(), source_url);
            module_object = WasmModuleObject::make(isolate, script, MaybeDirectHandle::new());
        }
        // We should only get here if compilation succeeded.
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !eq_value_ptrrtcvoid(self.stream, Ptr::null()),
            cached: cache_hit,
            deserialized: is_after_deserialization,
            lazy: V8_FLAGS.wasm_lazy_compilation.to_value(),
            success: true,
            code_size_in_bytes: native_module.generated_code_size(),
            liftoff_bailout_count: native_module.liftoff_bailout_count(),
            wall_clock_duration_in_us: -1,
        };
        if !self.start_time.is_null() {
            let counters = isolate.counters();
            // We will only have a compilation time if we did not get the module from
            // cache and if there was a code section.
            if !self.compilation_finished_time.is_null() {
                let compile_time = self.compilation_finished_time.sub(self.start_time);
                let histogram: Ptr<TimedHistogram> = if self.stream.to_bool() {
                    counters.wasm_streaming_compile_wasm_module_time()
                } else {
                    counters.wasm_async_compile_wasm_module_time()
                };
                histogram.add_timed_sample(compile_time);
            }
            let finish_time = TimeTicks::now().sub(self.start_time);
            // For streaming compilation, we distinguish between "compile time" and
            // "finish time" which in particular includes waiting for the download to
            // finish (but also e.g. lookup in the native module cache).
            if self.stream.to_bool() {
                counters.wasm_streaming_finish_wasm_module_time().add_timed_sample(finish_time);
            }
            // The UKM event reports the full time until the module is ready.
            compile_event.wall_clock_duration_in_us = finish_time.in_microseconds();
        }
        self.delayed_counters.publish(isolate);
        let context_id =
            isolate.get_or_register_recorder_context_id(DirectHandle::from_handle(isolate.native_context()));
        isolate.metrics_recorder().add_main_thread_event_wasm_module_compiled(compile_event.p(), context_id);
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if __optional_storage_base::<WasmModuleDecoded, OptionalDestructBaseTrue<WasmModuleDecoded>>::has_value_2(
            &self.decoding_metrics_event.base,
        ) {
            isolate
                .metrics_recorder()
                .add_main_thread_event_wasm_module_decoded(self.decoding_metrics_event.value_mut(), context_id);
        }
        // Finish the wasm script now and make it public to the debugger.
        let script = <DirectHandle<Script>>::with_object(module_object.script(), isolate);
        let sourcemap_symbol = *module.debug_symbols.index(WasmDebugSymbolsType::SourceMap as usize);
        if !matches!(sourcemap_symbol.type_, WasmDebugSymbolsType::None_) && !sourcemap_symbol.external_url.is_empty() {
            let wire_bytes = ModuleWireBytes::new(native_module.wire_bytes());
            let external_url = wire_bytes.get_name_or_null(sourcemap_symbol.external_url);
            let src_map_str = MaybeDirectHandle::from_maybe_handle(isolate.factory().new_string_from_utf8(
                string_view::with_value(external_url.data(), external_url.size()),
                AllocationType::Old,
            ));
            script.set_source_mapping_url(
                TaggedObject::from_tagged_impl(src_map_str.to_handle_checked().deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        isolate.debug().on_after_compile(script);
        // Publish the detected features in this isolate, once initial compilation
        // is done. Validate should have detected all features.
        publish_detected_features(compilation_state.detected_features(), isolate, true);
        // Also publish any delayed counter updates in the isolate.
        native_module.counter_updates().publish(isolate);
        // We might need debug code for the module, if the debugger was enabled while
        // streaming compilation was running. Since handling this while compiling via
        // streaming is tricky, we just remove all code which may have been generated,
        // and compile debug code lazily.
        if !matches!(native_module.is_in_debug_state(), DebugState::NotDebugging) {
            rt::object!(ref_scope = WasmCodeRefScope::construct());
            native_module.remove_compiled_code(RemoveFilter::RemoveNonDebugCode);
        }
        // Finally, log all generated code (it does not matter if this happens
        // repeatedly in case the script is shared).
        native_module.log_wasm_codes(isolate, script);
        // We have to make sure that an "incumbent context" is available in case the
        // module's start function calls out to Blink.
        let backup_incumbent_context =
            Utils::to_local::<NativeContext, _, Context>(self.isolate_specific_info.incumbent_context);
        rt::object!(incumbent = BackupIncumbentScope::construct(backup_incumbent_context));
        self.resolver.on_compilation_succeeded(module_object);
    }

    pub unsafe fn failed(&self, failure_reason: string_view) {
        self.prepare_for_removal();
        // {job} keeps the {this} pointer alive.
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, job = get_wasm_engine().remove_compile_job(self.p()));
        let isolate = self.isolate_specific_info.isolate;
        if self.new_native_module.to_bool() {
            // Publish any delayed counter updates for the "unfinished" native module in
            // the isolate.
            self.new_native_module.counter_updates().publish(isolate);
        }
        if isolate.has_crash_key_string_callbacks() {
            // Crash keys allocated via the embedder callback are process-wide and never
            // freed, while mutating a single CrashKey across threads requires external
            // synchronization (e.g. Crashpad's StringAnnotation::Set).
            let _guard = rt::scoped(MutexGuard::new(CRASH_KEY_MUTEX.p().pointer::<8>()));
            if CRASH_KEY_GUARD.begin() {
                *CRASH_KEY.p().m() =
                    isolate.allocate_crash_key_string(c"v8-wasm-streaming-error".p(), CrashKeySize::Size1024);
                CRASH_KEY_GUARD.end();
            }
            isolate.set_crash_key_string(*CRASH_KEY.p(), failure_reason);
        }
        // Revalidate the whole module to produce a deterministic error message.
        let validate = true;
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                self.enabled_features,
                self.wire_bytes.module_bytes(),
                validate,
                unused_detected_features.p()
            )
        );
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, self.api_method_name));
        if result.failed() {
            thrower.compile_failed(result.error_move());
        } else {
            // The only possible reason why {result} might be okay is if the failure
            // was due to compile-time imports checking.
            check!(!job.compile_imports.empty(), c"!job->compile_imports_.empty()");
            rt::object!(
                WasmError,
                error = validate_and_set_builtin_imports(
                    result.value().get(),
                    self.wire_bytes.module_bytes(),
                    job.compile_imports.p(),
                    unused_detected_features.p()
                )
            );
            check!(error.has_error(), c"error.has_error()");
            thrower.compile_error(c"%s".p(), rt::va!(error.message().c_str()));
        }
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !eq_value_ptrrtcvoid(self.stream, Ptr::null()),
            cached: false,
            deserialized: false,
            lazy: V8_FLAGS.wasm_lazy_compilation.to_value(),
            success: false,
            code_size_in_bytes: 0,
            liftoff_bailout_count: 0,
            wall_clock_duration_in_us: -1,
        };
        if !self.start_time.is_null() {
            let duration = TimeTicks::now().sub(self.start_time);
            compile_event.wall_clock_duration_in_us = duration.in_microseconds();
        }
        let context_id =
            isolate.get_or_register_recorder_context_id(DirectHandle::from_handle(isolate.native_context()));
        isolate.metrics_recorder().add_main_thread_event_wasm_module_compiled(compile_event.p(), context_id);
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if __optional_storage_base::<WasmModuleDecoded, OptionalDestructBaseTrue<WasmModuleDecoded>>::has_value_2(
            &self.decoding_metrics_event.base,
        ) {
            isolate
                .metrics_recorder()
                .add_main_thread_event_wasm_module_decoded(self.decoding_metrics_event.value_mut(), context_id);
        }
        job.delayed_counters.publish(isolate);
        self.resolver.on_compilation_failed(DirectHandle::from_direct_handle_js_object(thrower.reify()));
    }
}

impl AsyncStreamingProcessor {
    pub unsafe fn destroy(&self) {
        // When we receive a context_disposed_notification before the stream ends,
        // we might still have a running validation job. Terminate that before
        // freeing {validate_functions_job_data}.
        if self.validate_functions_job_handle.to_bool() {
            let object = self.validate_functions_job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        }
        if self.owns_cache_entry {
            get_wasm_engine().streaming_compilation_failed(
                self.prefix_hasher.hash(),
                self.job.enabled_features,
                self.job.compile_imports.p(),
            );
        }
        self.validate_functions_job_handle.destroy::<(), (), (), ()>();
        self.validate_functions_job_data.destroy();
        self.compilation_unit_builder.destroy::<(), (), (), ()>();
        self.decoder.destroy();
        StreamingProcessor::destroy(self);
    }

    /// Finish the processing of the stream.
    pub unsafe fn on_finished_stream(&self, bytes: Ptr<UniqueArray<u8>>, after_error: bool) {
        trace_streaming!(c"Finish stream...\n".p());
        rt::scoped!(string, failure_reason = string::new());
        rt::object!(Result<shared_ptr<WasmModule>>, module_result = self.decoder.finish_decoding());
        if module_result.failed() {
            rt::object!(string, t = add_str_copy(c"ModuleDecoder: ".p(), module_result.error().message()));
            failure_reason.assign_move(t);
        } else if after_error {
            // `after_error` was passed in as true from StreamingDecoder, but
            // ModuleDecoder did not fail (e.g. unexpected EOF or varint error).
            failure_reason.assign_str_2(c"StreamingDecoder failed".p());
        }
        if self.validate_functions_job_handle.to_bool() {
            // Wait for background validation to finish, then check if a validation
            // error was found.
            // TODO(13447): Do not block here; register validation as another finisher
            // instead.
            let object = self.validate_functions_job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
            self.validate_functions_job_handle.reset::<(), (), (), ()>(Ptr::null());
            if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(
                &self.validate_functions_job_data.found_error,
            ) && failure_reason.empty()
            {
                failure_reason.assign_str_2(c"FunctionValidation failed".p());
            }
            let a = AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
                &self.validate_functions_job_data.detected_features,
                MEMORY_ORDER_RELAXED,
            )
            .base;
            self.job.detected_features.bitor_assign(a);
        }
        self.job.m().wire_bytes = ModuleWireBytes::new(Vector::from_span(bytes.as_span()));
        self.job.bytes_copy.assign(bytes);
        if failure_reason.empty() {
            let mut detected_imports_features = WasmDetectedFeatures::new();
            // TODO(jkummerow): We should probably do this before creating compilation
            // tasks while processing the code section.
            rt::object!(
                WasmError,
                error = validate_and_set_builtin_imports(
                    module_result.value().get(),
                    self.job.wire_bytes.module_bytes(),
                    self.job.compile_imports.p(),
                    detected_imports_features.p()
                )
            );
            if error.to_bool() {
                rt::object!(string, t = add_str_copy(c"ValidateBuiltinImports: ".p(), error.message()));
                failure_reason.assign_move(t);
            } else {
                self.job.detected_features.bitor_assign(detected_imports_features.base);
            }
        }
        // Record event metrics.
        let mut decode_event = WasmModuleDecoded {
            async_: true,
            streamed: true,
            success: failure_reason.empty(),
            module_size_in_bytes: self.job.wire_bytes.length(),
            function_count: self.num_functions as usize,
            wall_clock_duration_in_us: -1,
        };
        if !self.job.start_time.is_null() {
            let duration = TimeTicks::now().sub(self.job.start_time);
            decode_event.wall_clock_duration_in_us = duration.in_microseconds();
        }
        let isolate = self.job.isolate_specific_info.isolate;
        isolate
            .metrics_recorder()
            .add_main_thread_event_wasm_module_decoded(decode_event.p(), self.job.isolate_specific_info.context_id);
        if !failure_reason.empty() {
            if self.owns_cache_entry {
                // Clean up the temporary cache entry.
                get_wasm_engine().streaming_compilation_failed(
                    self.prefix_hasher.hash(),
                    self.job.enabled_features,
                    self.job.compile_imports.p(),
                );
                self.m().owns_cache_entry = false;
            }
            self.job.do_sync::<AsyncCompileJobFail, string, _>(failure_reason.p());
            return;
        }
        rt::scoped!(shared_ptr<WasmModule>, module = shared_ptr::new_move(module_result.value_move()));
        if self.prefix_cache_hit {
            // Restart as an asynchronous, non-streaming compilation. Most likely
            // {PrepareNativeModule} will get the native module from the cache.
            let mut code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
            // start_compilation
            // functions_are_validated
            self.job.do_async_prepare_native_module(
                module.p(),
                Ptr::to(&mut true),
                Ptr::to(&mut false),
                code_size_estimate.p(),
            );
            return;
        }
        // Record the size of the wire bytes and the number of functions. In
        // synchronous and asynchronous (non-streaming) compilation, this happens in
        // {decode_wasm_module}.
        let module_size_histogram = isolate.counters().wasm_wasm_module_size_bytes();
        module_size_histogram.add_sample(self.job.wire_bytes.module_bytes().length());
        let num_functions_histogram = isolate.counters().wasm_functions_per_wasm_module();
        num_functions_histogram.add_sample(self.num_functions);
        rt::scoped!(shared_ptr<NativeModule>, final_native_module = shared_ptr::new_copy(self.job.new_native_module));
        let mut cache_hit = false;
        if !final_native_module.to_bool() {
            // We are processing a WebAssembly module without code section. Create the
            // native module now (would otherwise happen in {PrepareNativeModule} or
            // {process_code_section_header}).
            let code_size_estimate_2: usize = 0;
            {
                rt::scoped!(
                    TupleNativeModule,
                    t = self
                        .job
                        .get_or_create_native_module(shared_ptr::from_shared_ptr_2(module.p()), code_size_estimate_2)
                );
                Ptr::to(&mut tie_with_2_args(final_native_module.p(), cache_hit.p())).assign_move::<bool, _>(t.p());
            }
            if !cache_hit {
                // Modules without code sections are not initialized via the normal path
                // (as {process_code_section_header} is never called). Thus initialize
                // compilation progress here.
                impl_mut(final_native_module.compilation_state()).initialize_compilation_progress(Ptr::null());
            }
        } else {
            rt::temp!(t, UniqueArray<u8>);
            final_native_module.set_wire_bytes({
                t.p().construct(self.job.bytes_copy.p());
                t.live()
            });
        }
        if V8_FLAGS.wasm_num_compilation_tasks.to_value() == 0 || FlagValues::WASM_JITLESS.to_value() {
            // In single-threaded mode there are no worker tasks that will do the
            // compilation. We call {wait_for_blocking_compile_job} here so that the current
            // thread participates and finishes the compilation.
            impl_mut(final_native_module.compilation_state()).wait_for_blocking_compile_job();
        }
        // Only decrement the finisher count *after* setting the wire bytes. The
        // native module needs to be ready to use when the last finisher is done.
        let needs_finish = self.job.decrement_and_check_finisher_count();
        if !cache_hit && needs_finish {
            let failed = self.job.new_native_module.compilation_state().failed();
            final_native_module.assign_move(Ptr::to(
                &mut rt::scoped(get_wasm_engine().update_native_module_cache(
                    failed,
                    shared_ptr::new_copy(self.job.new_native_module),
                    isolate,
                ))
                .0,
            ));
            self.m().owns_cache_entry = false;
            if failed {
                self.job.do_sync::<AsyncCompileJobFail, Ptr<[i8; 24]>, [i8; 24]>(Ptr::new(rt::literal(
                    b"CompilationState failed\0",
                )));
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
            self.job.do_sync::<FinishCompilation, shared_ptr<NativeModule>, _>(final_native_module.p());
        }
    }

    pub unsafe fn on_abort(&self) {
        trace_streaming!(c"Abort stream...\n".p());
        if self.validate_functions_job_handle.to_bool() {
            let object = self.validate_functions_job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
            self.validate_functions_job_handle.reset::<(), (), (), ()>(Ptr::null());
        }
        if self.owns_cache_entry {
            // Clean up the temporary cache entry.
            get_wasm_engine().streaming_compilation_failed(
                self.prefix_hasher.hash(),
                self.job.enabled_features,
                self.job.compile_imports.p(),
            );
            self.m().owns_cache_entry = false;
        }
        // {Abort} invalidates the {AsyncCompileJob}, which in turn deletes {this}.
        self.job.abort();
    }
}

impl CompilationStateImpl {
    /// Inserts new functions to compile and kicks off compilation.
    pub unsafe fn commit_compilation_units(
        &self,
        blocking_liftoff_units: Vector<WasmCompilationUnit>,
        nonblocking_units: Vector<WasmCompilationUnit>,
    ) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if !blocking_liftoff_units.empty() || !nonblocking_units.empty() {
            self.compilation_unit_queues.add_units(
                blocking_liftoff_units,
                nonblocking_units,
                self.native_module.module(),
            );
        }
        if !blocking_liftoff_units.empty() {
            let object = self.blocking_liftoff_compile_job.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
        }
        if !nonblocking_units.empty() {
            let object = self.nonblocking_compile_job.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
        }
    }

    pub unsafe fn add_nonblocking_priority_compilation_unit(&self, unit: WasmCompilationUnit, priority: usize) {
        self.compilation_unit_queues.add_nonblocking_priority_unit(unit, priority);
        // We should not have a {CodeSpaceWriteScope} open at this point, as
        // {notify_concurrency_increase} can spawn new threads which could inherit PKU
        // permissions (which would be a security issue).
        let object = self.nonblocking_compile_job.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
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
    (*p0).destroy()
}

unsafe extern "C" fn trigger_code_caching_after_timeout_task_vtable_delete(
    p0: *mut TriggerCodeCachingAfterTimeoutTask,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn trigger_code_caching_after_timeout_task_vtable_run(p0: *mut TriggerCodeCachingAfterTimeoutTask) {
    (*p0).run()
}

pub static TRIGGER_CODE_CACHING_AFTER_TIMEOUT_TASK_VTABLE: rt::Const<(
    rt::VTable<TriggerCodeCachingAfterTimeoutTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TriggerCodeCachingAfterTimeoutTaskVtable {
        destroy: trigger_code_caching_after_timeout_task_vtable_destroy,
        delete: trigger_code_caching_after_timeout_task_vtable_delete,
        run: trigger_code_caching_after_timeout_task_vtable_run,
    },
},));

impl CompilationStateImpl {
    pub unsafe fn wait_for_blocking_compile_job(&self) {
        let object = self.blocking_liftoff_compile_job.arrow();
        if ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw()) {
            let object_2 = self.blocking_liftoff_compile_job.arrow();
            ((*object_2.cast::<Ptr<JobHandleVtable>>()).join)(object_2.raw());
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
    (*p0).should_yield()
}

unsafe extern "C" fn tier_up_all_functions_dummy_delegate_vtable_notify_concurrency_increase(
    p0: *mut TierUpAllFunctionsDummyDelegate,
) {
    (*p0).notify_concurrency_increase()
}

unsafe extern "C" fn tier_up_all_functions_dummy_delegate_vtable_get_task_id(
    p0: *mut TierUpAllFunctionsDummyDelegate,
) -> u8 {
    (*p0).get_task_id()
}

unsafe extern "C" fn tier_up_all_functions_dummy_delegate_vtable_is_joining_thread(
    p0: *const TierUpAllFunctionsDummyDelegate,
) -> bool {
    (*p0).is_joining_thread()
}

pub static TIER_UP_ALL_FUNCTIONS_DUMMY_DELEGATE_VTABLE: rt::Const<
    (rt::VTable<TierUpAllFunctionsDummyDelegateVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TierUpAllFunctionsDummyDelegateVtable {
        should_yield: tier_up_all_functions_dummy_delegate_vtable_should_yield,
        notify_concurrency_increase: tier_up_all_functions_dummy_delegate_vtable_notify_concurrency_increase,
        get_task_id: tier_up_all_functions_dummy_delegate_vtable_get_task_id,
        is_joining_thread: tier_up_all_functions_dummy_delegate_vtable_is_joining_thread,
    },
},));
