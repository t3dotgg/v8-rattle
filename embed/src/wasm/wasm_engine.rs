// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-engine.cc, src/wasm/wasm-engine.h
// What libv8.so has in another form than src/wasm/wasm_engine.rs, or alone.

use super::*;
use crate::lib::functional::function_10_2;

unsafe extern "C" fn log_codes_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)).cast::<LogCodesTask>().destroy()
}

unsafe extern "C" fn log_codes_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)).cast::<LogCodesTask>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)).cast::<rt::c_void>());
}

unsafe extern "C" fn log_codes_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static LOG_CODES_TASK_VTABLE: rt::Const<(rt::VTable<LogCodesTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: LogCodesTaskVtable {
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
            offset_to_top: -(offset_of!(LogCodesTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: log_codes_task_vtable_destroy,
                delete: log_codes_task_vtable_delete,
                run: log_codes_task_vtable_run,
            },
        },
    ));

unsafe extern "C" fn wasm_gc_foreground_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(WasmGCForegroundTask, base.base_task))
        .cast::<WasmGCForegroundTask>()
        .destroy()
}

unsafe extern "C" fn wasm_gc_foreground_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(WasmGCForegroundTask, base.base_task))
        .cast::<WasmGCForegroundTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(WasmGCForegroundTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn wasm_gc_foreground_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static WASM_GC_FOREGROUND_TASK_VTABLE: rt::Const<(rt::VTable<WasmGCForegroundTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: WasmGCForegroundTaskVtable {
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
            offset_to_top: -(offset_of!(WasmGCForegroundTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: wasm_gc_foreground_task_vtable_destroy,
                delete: wasm_gc_foreground_task_vtable_delete,
                run: wasm_gc_foreground_task_vtable_run,
            },
        },
    ));

unsafe extern "C" fn clear_weak_script_handle_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(ClearWeakScriptHandleTask, base.base_task))
        .cast::<ClearWeakScriptHandleTask>()
        .destroy()
}

unsafe extern "C" fn clear_weak_script_handle_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(ClearWeakScriptHandleTask, base.base_task))
        .cast::<ClearWeakScriptHandleTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(ClearWeakScriptHandleTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn clear_weak_script_handle_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static CLEAR_WEAK_SCRIPT_HANDLE_TASK_VTABLE: rt::Const<(
    rt::VTable<ClearWeakScriptHandleTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ClearWeakScriptHandleTaskVtable {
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
        offset_to_top: -(offset_of!(ClearWeakScriptHandleTask, base.base_task) as isize),
        type_info: ptr::null(),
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
        &self,
        isolate: Ptr<Isolate>,
        enabled: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        mut resolver: shared_ptr<CompilationResultResolver>,
        bytes: Ptr<UniqueArray<u8>>,
        api_method_name_for_errors: Ptr<i8>,
    ) {
        let _resolver = rt::guard(resolver.p());
        let compilation_id = self.next_compilation_id.fetch_add(1, MEMORY_ORDER_SEQ_CST);
        if FlagValues::WASM_JITLESS.to_value() {
            // Asynchronous compilation disabled; fall back on synchronous compilation.
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, api_method_name_for_errors));
            let module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::object!(t = CompileTimeImports::construct_move(compile_imports));
                rt::object!(t_2 = UniqueArray::<u8>::construct(bytes));
                self.sync_compile(isolate, enabled, t, thrower.p(), t_2, string_view::new(), MaybeDirectHandle::new())
            };
            if thrower.error() {
                resolver.on_compilation_failed(DirectHandle::from_direct_handle_js_object(thrower.reify()));
                return;
            }
            let module = module_object.to_handle_checked();
            resolver.on_compilation_succeeded(module);
            return;
        }
        // If the --wasm-test-streaming flag is set, we use the streaming compilation
        // path even for non-streaming compilation (e.g. {WebAssembly.compile}).
        // This allows testing the streaming pipeline (which normally depends on the
        // browser's {Response} object for the {WebAssembly.compileStreaming} API)
        // in environments like the d8 shell by manually chunking the provided bytes.
        if V8_FLAGS.wasm_test_streaming.to_value() {
            rt::scoped!(
                shared_ptr<StreamingDecoder>,
                streaming_decoder = {
                    rt::object!(t = CompileTimeImports::construct_move(compile_imports));
                    self.start_streaming_compilation(
                        enabled,
                        t,
                        api_method_name_for_errors,
                        shared_ptr::new_move(resolver.p()),
                    )
                }
            );
            streaming_decoder.initialize_isolate_specific_info(isolate);
            let rng = isolate.random_number_generator();
            rt::object!(SmallVector<Vector<u8>, 16>, ranges = <SmallVector<Vector<u8>, 16>>::construct());
            if !bytes.empty() {
                ranges.push_back(Vector::from_span(bytes.as_span()));
            }
            // Split into up to 16 ranges (2^4).
            for _ in 0..4i32 {
                let mut it = ranges.begin_mut();
                while it != ranges.end_mut() {
                    'next: {
                        let range = *it;
                        if range.size() < 2 || !rng.next_bool() {
                            // Do not split.
                            break 'next;
                        }
                        // Choose split point within [1, range.size() - 1].
                        const { assert!(V8_MAX_WASM_MODULE_SIZE <= MAX_INT as usize) };
                        let split_point =
                            1i32.wrapping_add(rng.next_int_with_max(range.size().wrapping_sub(1) as i32)) as usize;
                        // Insert first sub-range *before* {it} and make {it} point after it.
                        it = ranges.insert(it, Ptr::to(&mut range.sub_vector(0, split_point))).add(1);
                        *it.m() = range.sub_vector_from(split_point);
                    }
                    it = it.add(1);
                }
            }
            for range in rt::values(ranges.begin_mut(), ranges.end_mut()) {
                streaming_decoder.on_bytes_received(range);
            }
            streaming_decoder.finish(Ptr::to(&mut rt::scoped(function_10_2::<ModuleCachingInterface>::new()).0), false);
            return;
        }
        let job: Ptr<AsyncCompileJob> = {
            rt::object!(t = CompileTimeImports::construct_move(compile_imports));
            rt::object!(t_2 = UniqueArray::<u8>::construct(bytes));
            self.create_async_compile_job(
                enabled,
                t,
                t_2,
                api_method_name_for_errors,
                shared_ptr::new_move(resolver.p()),
                compilation_id,
            )
        };
        job.initialize_isolate_specific_info(isolate);
        job.start_async_decoding();
    }
}

impl AddIsolateClosure {
    pub unsafe extern "C" fn __invoke_c(
        p0: *mut v8_isolate::Isolate,
        p1: GCType,
        p2: GCCallbackFlags,
        p3: *mut rt::c_void,
    ) {
        Self::__invoke(Ptr::new(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn to_fn(
        &self,
    ) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }
}
