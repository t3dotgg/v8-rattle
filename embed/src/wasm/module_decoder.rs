// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-decoder.cc, src/wasm/module-decoder.h
// What libv8.so has in another form than src/wasm/module_decoder.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, JobTaskVtable};

pub unsafe fn decode_wasm_module_isolate(
    ret: *mut Result<shared_ptr<WasmModule>>,
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: ConstVector<u8>,
    validate_functions: bool,
    decoding_method: DecodingMethod,
    detected_features: *mut WasmDetectedFeatures,
) {
    rt::object!(delayed_counters = DelayedCounterUpdates::construct());
    let mut metrics_event = OptionalWasmModuleDecoded::new();
    decode_wasm_module_delayed_counter_updates(
        ret,
        enabled_features,
        wire_bytes,
        validate_functions,
        delayed_counters,
        &raw mut metrics_event,
        decoding_method,
        detected_features,
    );
    let _result = rt::guard(ret);
    DelayedCounterUpdates::publish(delayed_counters, isolate);
    Recorder::add_main_thread_event_wasm_module_decoded(
        (*Isolate::metrics_recorder(isolate)).arrow(),
        OptionalWasmModuleDecoded::value_mut(&raw mut metrics_event),
        Isolate::get_or_register_recorder_context_id(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        ),
    );
    core::mem::forget(_result);
}

impl ValidateFunctionsTask {
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let mut detected_features = WasmDetectedFeatures::new();
        rt::object!(
            zone = Zone::construct(WasmEngine::allocator(get_wasm_engine()), c"Wasm ValidateFunctionsTask".as_ptr())
        );
        loop {
            // Get the index of the next function to validate.
            // {fetch_add} might overrun {after_last_function} by a bit. Since the
            // number of functions is limited to a value much smaller than the
            // integer range, overflow is near impossible to happen.
            let func_index =
                AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).next_function.base, 1, MEMORY_ORDER_RELAXED);
            if func_index >= (*this).after_last_function {
                Self::update_detected_features(this, detected_features);
                return;
            }
            Zone::reset(zone);
            if !Self::validate_function(this, func_index, zone, &raw mut detected_features) {
                // No need to validate any more functions.
                __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::store(
                    &raw mut (*this).next_function.base.base,
                    (*this).after_last_function,
                    MEMORY_ORDER_RELAXED,
                );
                return;
            }
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                break;
            }
        }
        Self::update_detected_features(this, detected_features);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut ValidateFunctionsTask),
    pub delete: unsafe extern "C" fn(*mut ValidateFunctionsTask),
    pub run: unsafe extern "C" fn(*mut ValidateFunctionsTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const ValidateFunctionsTask, usize) -> usize,
}

unsafe extern "C" fn validate_functions_task_vtable_destroy(p0: *mut ValidateFunctionsTask) {
    ValidateFunctionsTask::destroy(p0)
}

unsafe extern "C" fn validate_functions_task_vtable_delete(p0: *mut ValidateFunctionsTask) {
    ValidateFunctionsTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn validate_functions_task_vtable_run(p0: *mut ValidateFunctionsTask, p1: *mut JobDelegate) {
    ValidateFunctionsTask::run(p0, p1)
}

unsafe extern "C" fn validate_functions_task_vtable_get_max_concurrency(
    p0: *const ValidateFunctionsTask,
    p1: usize,
) -> usize {
    ValidateFunctionsTask::get_max_concurrency(p0, p1)
}

pub static VALIDATE_FUNCTIONS_TASK_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValidateFunctionsTaskVtable {
            destroy: validate_functions_task_vtable_destroy,
            delete: validate_functions_task_vtable_delete,
            run: validate_functions_task_vtable_run,
            get_max_concurrency: validate_functions_task_vtable_get_max_concurrency,
        },
    },));

pub unsafe fn validate_functions(
    ret: *mut WasmError,
    module: *const WasmModule,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: ConstVector<u8>,
    detected_features_out: *mut WasmDetectedFeatures,
) {
    // Create a {ValidateFunctionsTask} to validate all functions. The earliest
    // error found will be set on this decoder.
    *ret = WasmError::new();
    let _validation_error = rt::guard(ret);
    let mut detected_features = AtomicWasmDetectedFeatures::new();
    rt::scoped!(unique_ptr<JobTask, default_delete<JobTask>>, validate_job = unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>>, ValidateFunctionsTask>(&mut rt::scoped(make_unique_validate_functions_task(wire_bytes, module, enabled_features, ret, &raw mut detected_features)).0));
    if V8_FLAGS.single_threaded.to_bool() {
        // In single-threaded mode, run the {ValidateFunctionsTask} synchronously.
        let mut delegate = NeverYieldDelegate::new();
        let object = validate_job.arrow();
        ((**(object as *const *const JobTaskVtable)).run)(object, &raw mut delegate as *mut JobDelegate);
    } else {
        // Spawn the task and join it.
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = Platform::create_job(V8::get_current_platform(), TaskPriority::UserVisible, unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut validate_job), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_91_VALUE.p() })));
        let object = job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
    }
    EnumSet::<WasmDetectedFeature, usize>::bitor_assign(
        detected_features_out as *mut EnumSet<WasmDetectedFeature, usize>,
        __atomic_base::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
            &raw const detected_features.base,
            MEMORY_ORDER_RELAXED,
        )
        .base,
    );
    core::mem::forget(_validation_error);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeverYieldDelegateVtable {
    pub should_yield: unsafe extern "C" fn(*mut NeverYieldDelegate) -> bool,
    pub notify_concurrency_increase: unsafe extern "C" fn(*mut NeverYieldDelegate),
    pub get_task_id: unsafe extern "C" fn(*mut NeverYieldDelegate) -> u8,
    pub is_joining_thread: unsafe extern "C" fn(*const NeverYieldDelegate) -> bool,
}

unsafe extern "C" fn never_yield_delegate_vtable_should_yield(p0: *mut NeverYieldDelegate) -> bool {
    NeverYieldDelegate::should_yield(p0)
}

unsafe extern "C" fn never_yield_delegate_vtable_notify_concurrency_increase(p0: *mut NeverYieldDelegate) {
    NeverYieldDelegate::notify_concurrency_increase(p0)
}

unsafe extern "C" fn never_yield_delegate_vtable_get_task_id(p0: *mut NeverYieldDelegate) -> u8 {
    NeverYieldDelegate::get_task_id(p0)
}

unsafe extern "C" fn never_yield_delegate_vtable_is_joining_thread(p0: *const NeverYieldDelegate) -> bool {
    NeverYieldDelegate::is_joining_thread(p0)
}

pub static NEVER_YIELD_DELEGATE_VTABLE: rt::Const<(rt::VTable<NeverYieldDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NeverYieldDelegateVtable {
            should_yield: never_yield_delegate_vtable_should_yield,
            notify_concurrency_increase: never_yield_delegate_vtable_notify_concurrency_increase,
            get_task_id: never_yield_delegate_vtable_get_task_id,
            is_joining_thread: never_yield_delegate_vtable_is_joining_thread,
        },
    },));
