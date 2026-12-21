// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-decoder.cc, src/wasm/module-decoder.h
// What libv8.so has in another form than src/wasm/module_decoder.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, JobTaskVtable};

pub unsafe fn decode_wasm_module_isolate(
    ret: Ptr<Result<shared_ptr<WasmModule>>>,
    isolate: Ptr<Isolate>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: Vector<u8>,
    validate_functions: bool,
    decoding_method: DecodingMethod,
    detected_features: Ptr<WasmDetectedFeatures>,
) {
    rt::object!(delayed_counters = DelayedCounterUpdates::construct());
    let mut metrics_event = OptionalWasmModuleDecoded::new();
    decode_wasm_module_delayed_counter_updates(
        ret,
        enabled_features,
        wire_bytes,
        validate_functions,
        delayed_counters,
        metrics_event.p(),
        decoding_method,
        detected_features,
    );
    let _result = rt::guard(ret);
    delayed_counters.publish(isolate);
    isolate.metrics_recorder().add_main_thread_event_wasm_module_decoded(
        metrics_event.value_mut(),
        isolate.get_or_register_recorder_context_id(DirectHandle::from_handle(isolate.native_context())),
    );
    core::mem::forget(_result);
}

impl ValidateFunctionsTask {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let mut detected_features = WasmDetectedFeatures::new();
        rt::object!(zone = Zone::construct(get_wasm_engine().allocator(), c"Wasm ValidateFunctionsTask".p()));
        loop {
            // Get the index of the next function to validate.
            // {fetch_add} might overrun {after_last_function} by a bit. Since the
            // number of functions is limited to a value much smaller than the
            // integer range, overflow is near impossible to happen.
            let func_index = self.next_function.fetch_add(1, MEMORY_ORDER_RELAXED);
            if func_index >= self.after_last_function {
                self.update_detected_features(detected_features);
                return;
            }
            zone.reset();
            if !self.validate_function(func_index, zone, detected_features.p()) {
                // No need to validate any more functions.
                self.next_function.store(self.after_last_function, MEMORY_ORDER_RELAXED);
                return;
            }
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                break;
            }
        }
        self.update_detected_features(detected_features);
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

unsafe extern "C" fn validate_functions_task_vtable_destroy(p0: *mut ValidateFunctionsTask) { (*p0).destroy() }

unsafe extern "C" fn validate_functions_task_vtable_delete(p0: *mut ValidateFunctionsTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn validate_functions_task_vtable_run(p0: *mut ValidateFunctionsTask, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn validate_functions_task_vtable_get_max_concurrency(
    p0: *const ValidateFunctionsTask,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static VALIDATE_FUNCTIONS_TASK_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValidateFunctionsTaskVtable {
            destroy: validate_functions_task_vtable_destroy,
            delete: validate_functions_task_vtable_delete,
            run: validate_functions_task_vtable_run,
            get_max_concurrency: validate_functions_task_vtable_get_max_concurrency,
        },
    },));

pub unsafe fn validate_functions(
    ret: Ptr<WasmError>,
    module: Ptr<WasmModule>,
    enabled_features: WasmEnabledFeatures,
    wire_bytes: Vector<u8>,
    detected_features_out: Ptr<WasmDetectedFeatures>,
) {
    // Create a {ValidateFunctionsTask} to validate all functions. The earliest
    // error found will be set on this decoder.
    *ret.m() = WasmError::new();
    let _validation_error = rt::guard(ret);
    let mut detected_features = AtomicWasmDetectedFeatures::new();
    rt::scoped!(unique_ptr<JobTask, default_delete<JobTask>>, validate_job = unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_unique_validate_functions_task(wire_bytes, module, enabled_features, ret, detected_features.p())).0)));
    if V8_FLAGS.single_threaded.to_value() {
        // In single-threaded mode, run the {ValidateFunctionsTask} synchronously.
        let mut delegate = NeverYieldDelegate::new();
        let object = validate_job.arrow();
        ((*object.cast::<Ptr<JobTaskVtable>>()).run)(object.raw(), delegate.p().raw() as *mut JobDelegate);
    } else {
        // Spawn the task and join it.
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = V8::get_current_platform().create_job(TaskPriority::UserVisible, unique_ptr::new_move(validate_job.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_601_VALUE.p() })));
        let object = job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
    }
    detected_features_out.bitor_assign(
        AtomicBaseFalse::<WasmDetectedFeatures, __cxx_atomic_base_impl<WasmDetectedFeatures>>::load(
            &detected_features,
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
    (*p0).should_yield()
}

unsafe extern "C" fn never_yield_delegate_vtable_notify_concurrency_increase(p0: *mut NeverYieldDelegate) {
    (*p0).notify_concurrency_increase()
}

unsafe extern "C" fn never_yield_delegate_vtable_get_task_id(p0: *mut NeverYieldDelegate) -> u8 { (*p0).get_task_id() }

unsafe extern "C" fn never_yield_delegate_vtable_is_joining_thread(p0: *const NeverYieldDelegate) -> bool {
    (*p0).is_joining_thread()
}

pub static NEVER_YIELD_DELEGATE_VTABLE: rt::Const<(rt::VTable<NeverYieldDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NeverYieldDelegateVtable {
            should_yield: never_yield_delegate_vtable_should_yield,
            notify_concurrency_increase: never_yield_delegate_vtable_notify_concurrency_increase,
            get_task_id: never_yield_delegate_vtable_get_task_id,
            is_joining_thread: never_yield_delegate_vtable_is_joining_thread,
        },
    },));
