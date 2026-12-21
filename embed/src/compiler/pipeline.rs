// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline.cc, src/compiler/pipeline.h
// What libv8.so has in another form than src/compiler/pipeline.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;

pub unsafe fn create_pipeline_statistics(
    script: DirectHandle<Script>,
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
    zone_stats: Ptr<ZoneStats>,
) -> Ptr<TurbofanPipelineStatistics> {
    let mut pipeline_statistics: Ptr<TurbofanPipelineStatistics> = Ptr::null();
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC415.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
            .get_category_group_enabled)(
            object.raw(),
            c"disabled-by-default-v8.turbofan".as_ptr(),
        ));
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC415.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()).cast::<TurbofanPipelineStatistics>();
        p.construct(info, isolate.get_turbo_statistics(), zone_stats);
        pipeline_statistics = p;
        pipeline_statistics.begin_phase_kind(c"V8.TFInitializing".p());
    }
    if info.trace_turbo_json() {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(json_of.cast(), c"{\"function\" : ".p());
        json_print_function_source(
            json_of.cast(),
            -1,
            info.get_debug_name(),
            script,
            isolate,
            DirectHandle::from_handle(info.shared_info()),
            false,
        );
        print_str(json_of.cast(), c",\n\"phases\":[".p());
    }
    pipeline_statistics
}

pub unsafe fn create_pipeline_statistics_wasm_compilation_data(
    compilation_data: Ptr<WasmCompilationData>,
    wasm_module: Ptr<WasmModule>,
    info: Ptr<OptimizedCompilationInfo>,
    zone_stats: Ptr<ZoneStats>,
) -> Ptr<TurbofanPipelineStatistics> {
    let mut pipeline_statistics: Ptr<TurbofanPipelineStatistics> = Ptr::null();
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC440.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
            .get_category_group_enabled)(
            object.raw(),
            c"disabled-by-default-v8.wasm.turbofan".as_ptr(),
        ));
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC440.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.turbo_stats_wasm.to_value() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()).cast::<TurbofanPipelineStatistics>();
        p.construct(info, get_wasm_engine().get_or_create_turbo_statistics(), zone_stats);
        pipeline_statistics = p;
        pipeline_statistics.begin_phase_kind(c"V8.WasmInitializing".p());
    }
    if info.trace_turbo_json() {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, function_name = info.get_debug_name());
        print_str(
            print_str(print_str(json_of.cast(), c"{\"function\":\"".p()), function_name.get()),
            c"\", \"source\":\"".p(),
        );
        rt::object!(disassembly = ostringstream::construct());
        rt::scoped!(vector<u32, allocator<u32>>, source_positions = vector::<u32, allocator<u32>>::new());
        let function_bytes = Vector::with_data(compilation_data.func_body.start, compilation_data.body_size());
        let mut module_bytes = Vector::<u8>::with_data(Ptr::null(), 0);
        let maybe_wire_bytes = compilation_data.wire_bytes_storage.get_module_bytes();
        if maybe_wire_bytes.to_bool_2() {
            module_bytes = maybe_wire_bytes.arrow_mut_2().module_bytes();
        }
        disassemble_function_u8(
            wasm_module,
            compilation_data.func_index,
            function_bytes,
            module_bytes,
            compilation_data.func_body.offset,
            disassembly.cast(),
            source_positions.p(),
        );
        {
            rt::object!(string, mut range = disassembly.str());
            for c in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                print_as_escaped_uc16_for_json(json_of.cast(), Ptr::to(&mut AsEscapedUC16ForJSON::new(*c as u16)));
            }
        }
        print_str(json_of.cast(), c"\",\n\"sourceLineToBytecodePosition\" : [".p());
        let mut insert_comma = false;
        for val in rt::values(source_positions.begin_mut().__i, source_positions.end_mut().__i) {
            if insert_comma {
                print_str(json_of.cast(), c", ".p());
            }
            json_of.cast::<ostream>().shl_u32(val);
            insert_comma = true;
        }
        print_str(json_of.cast(), c"],\n\"phases\":[".p());
    }
    pipeline_statistics
}
