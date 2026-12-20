// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-engine.cc, src/wasm/wasm-engine.h
// What libv8.so has in another form than src/wasm/wasm_engine.rs, or alone.

use super::*;
use crate::lib::functional::function_8_2;

unsafe extern "C" fn log_codes_task_vtable_destroy(p0: *mut Task) {
    LogCodesTask::destroy((p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)) as *mut LogCodesTask)
}

unsafe extern "C" fn log_codes_task_vtable_delete(p0: *mut Task) {
    LogCodesTask::destroy((p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)) as *mut LogCodesTask);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn log_codes_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static LOG_CODES_TASK_VTABLE: rt::Const<(rt::VTable<LogCodesTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: LogCodesTaskVtable {
                destroy: LogCodesTask::destroy,
                delete: |p0| unsafe {
                    LogCodesTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: LogCodesTask::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(LogCodesTask, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: log_codes_task_vtable_destroy,
                delete: log_codes_task_vtable_delete,
                run: log_codes_task_vtable_run,
            },
        },
    ));

unsafe extern "C" fn wasm_gc_foreground_task_vtable_destroy(p0: *mut Task) {
    WasmGCForegroundTask::destroy(
        (p0 as *mut u8).sub(offset_of!(WasmGCForegroundTask, base.base_task)) as *mut WasmGCForegroundTask
    )
}

unsafe extern "C" fn wasm_gc_foreground_task_vtable_delete(p0: *mut Task) {
    WasmGCForegroundTask::destroy(
        (p0 as *mut u8).sub(offset_of!(WasmGCForegroundTask, base.base_task)) as *mut WasmGCForegroundTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(WasmGCForegroundTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn wasm_gc_foreground_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static WASM_GC_FOREGROUND_TASK_VTABLE: rt::Const<(rt::VTable<WasmGCForegroundTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: WasmGCForegroundTaskVtable {
                destroy: WasmGCForegroundTask::destroy,
                delete: |p0| unsafe {
                    WasmGCForegroundTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: WasmGCForegroundTask::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(WasmGCForegroundTask, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: wasm_gc_foreground_task_vtable_destroy,
                delete: wasm_gc_foreground_task_vtable_delete,
                run: wasm_gc_foreground_task_vtable_run,
            },
        },
    ));

unsafe extern "C" fn clear_weak_script_handle_task_vtable_destroy(p0: *mut Task) {
    ClearWeakScriptHandleTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ClearWeakScriptHandleTask, base.base_task)) as *mut ClearWeakScriptHandleTask
    )
}

unsafe extern "C" fn clear_weak_script_handle_task_vtable_delete(p0: *mut Task) {
    ClearWeakScriptHandleTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ClearWeakScriptHandleTask, base.base_task)) as *mut ClearWeakScriptHandleTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(ClearWeakScriptHandleTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn clear_weak_script_handle_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static CLEAR_WEAK_SCRIPT_HANDLE_TASK_VTABLE: rt::Const<(
    rt::VTable<ClearWeakScriptHandleTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ClearWeakScriptHandleTaskVtable {
            destroy: ClearWeakScriptHandleTask::destroy,
            delete: |p0| unsafe {
                ClearWeakScriptHandleTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: ClearWeakScriptHandleTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ClearWeakScriptHandleTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: clear_weak_script_handle_task_vtable_destroy,
            delete: clear_weak_script_handle_task_vtable_delete,
            run: clear_weak_script_handle_task_vtable_run,
        },
    },
));

impl WasmEngine {
    /// Begin an asynchronous compilation of the given bytes that represent an
    /// encoded Wasm module.
    pub unsafe fn async_compile(
        this: *mut Self,
        isolate: *mut Isolate,
        enabled: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        mut resolver: shared_ptr<CompilationResultResolver>,
        bytes: *mut UniqueArray<u8, *const u8>,
        api_method_name_for_errors: *const i8,
    ) {
        let _resolver = rt::guard(&raw mut resolver);
        let compilation_id =
            AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).next_compilation_id.base, 1, MEMORY_ORDER_SEQ_CST);
        if FlagValues::WASM_JITLESS.to_bool() {
            // Asynchronous compilation disabled; fall back on synchronous compilation.
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, api_method_name_for_errors));
            let module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                CompileTimeImports::construct_move(t.p(), compile_imports);
                Self::sync_compile(
                    this,
                    isolate,
                    enabled,
                    t.live(),
                    &raw mut thrower,
                    {
                        UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                        t_2.live()
                    },
                    string_view::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
            };
            if ErrorThrower::error(&raw const thrower) {
                CompilationResultResolver::on_compilation_failed(
                    resolver.arrow(),
                    DirectHandle::<JSAny>::from_direct_handle_js_object(ErrorThrower::reify(&raw mut thrower)),
                );
                return;
            }
            let module = module_object.to_handle_checked();
            CompilationResultResolver::on_compilation_succeeded(resolver.arrow(), module);
            return;
        }
        // If the --wasm-test-streaming flag is set, we use the streaming compilation
        // path even for non-streaming compilation (e.g. {WebAssembly.compile}).
        // This allows testing the streaming pipeline (which normally depends on the
        // browser's {Response} object for the {WebAssembly.compileStreaming} API)
        // in environments like the d8 shell by manually chunking the provided bytes.
        if V8_FLAGS.wasm_test_streaming.to_bool() {
            rt::scoped!(
                shared_ptr<StreamingDecoder>,
                streaming_decoder = {
                    rt::temp!(t, CompileTimeImports);
                    CompileTimeImports::construct_move(t.p(), compile_imports);
                    Self::start_streaming_compilation(
                        this,
                        enabled,
                        t.live(),
                        api_method_name_for_errors,
                        <shared_ptr<CompilationResultResolver>>::new_move(&raw mut resolver),
                    )
                }
            );
            StreamingDecoder::initialize_isolate_specific_info(streaming_decoder.arrow(), isolate);
            let rng = Isolate::random_number_generator(isolate);
            rt::object!(
                SmallVector<ConstVector<u8>, 16>,
                ranges = <SmallVector<ConstVector<u8>, 16>>::construct::<{ INLINE_SIZE_16 }>()
            );
            if !UniqueArray::<u8, *const u8>::empty(bytes) {
                <SmallVector<ConstVector<u8>, 16>>::push_back(
                    ranges,
                    ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)),
                );
            }
            // Split into up to 16 ranges (2^4).
            for _ in 0..4i32 {
                let mut it = <SmallVector<ConstVector<u8>, 16>>::begin_mut(ranges);
                while it != <SmallVector<ConstVector<u8>, 16>>::end_mut(ranges) {
                    'next: {
                        let range = *it;
                        if range.size() < 2 || !RandomNumberGenerator::next_bool(rng) {
                            // Do not split.
                            break 'next;
                        }
                        // Choose split point within [1, range.size() - 1].
                        const { assert!(V8_MAX_WASM_MODULE_SIZE <= MAX_INT as usize) };
                        let split_point = 1i32.wrapping_add(RandomNumberGenerator::next_int_with_max(
                            rng,
                            range.size().wrapping_sub(1) as i32,
                        )) as usize;
                        // Insert first sub-range *before* {it} and make {it} point after it.
                        it = <SmallVector<ConstVector<u8>, 16>>::insert(ranges, it, &range.sub_vector(0, split_point))
                            .add(1);
                        *it = range.sub_vector_from(split_point);
                    }
                    it = it.add(1);
                }
            }
            for range in rt::values(
                <SmallVector<ConstVector<u8>, 16>>::begin_mut(ranges),
                <SmallVector<ConstVector<u8>, 16>>::end_mut(ranges),
            ) {
                StreamingDecoder::on_bytes_received(streaming_decoder.arrow(), range);
            }
            StreamingDecoder::finish(
                streaming_decoder.arrow(),
                &mut rt::scoped(function_8_2::<
                    unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface),
                >::new())
                .0,
                false,
            );
            return;
        }
        let job: *mut AsyncCompileJob = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            CompileTimeImports::construct_move(t.p(), compile_imports);
            Self::create_async_compile_job(
                this,
                enabled,
                t.live(),
                {
                    UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                    t_2.live()
                },
                api_method_name_for_errors,
                <shared_ptr<CompilationResultResolver>>::new_move(&raw mut resolver),
                compilation_id,
            )
        };
        AsyncCompileJob::initialize_isolate_specific_info(job, isolate);
        AsyncCompileJob::start_async_decoding(job);
    }
}

impl AddIsolateClosure {
    pub unsafe extern "C" fn __invoke_c(
        p0: *mut v8_isolate::Isolate,
        p1: GCType,
        p2: GCCallbackFlags,
        p3: *mut rt::c_void,
    ) {
        Self::__invoke(p0, p1, p2, p3)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }
}
