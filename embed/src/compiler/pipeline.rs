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
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    zone_stats: *mut ZoneStats,
) -> *mut TurbofanPipelineStatistics {
    let mut pipeline_statistics: *mut TurbofanPipelineStatistics = std::ptr::null_mut::<TurbofanPipelineStatistics>();
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC413.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
            .get_category_group_enabled)(
            object, c"disabled-by-default-v8.turbofan".as_ptr()
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC413.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.turbo_stats.to_bool() || V8_FLAGS.turbo_stats_nvp.to_bool() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::construct(p, info, Isolate::get_turbo_statistics(isolate), zone_stats);
        pipeline_statistics = p;
        TurbofanPipelineStatistics::begin_phase_kind(pipeline_statistics, c"V8.TFInitializing".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        print_str(json_of as *mut ostream, c"{\"function\" : ".as_ptr());
        json_print_function_source(
            json_of as *mut ostream,
            -1,
            OptimizedCompilationInfo::get_debug_name(info),
            script,
            isolate,
            DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(info)),
            false,
        );
        print_str(json_of as *mut ostream, c",\n\"phases\":[".as_ptr());
    }
    pipeline_statistics
}

pub unsafe fn create_pipeline_statistics_wasm_compilation_data(
    compilation_data: *mut WasmCompilationData,
    wasm_module: *const WasmModule,
    info: *mut OptimizedCompilationInfo,
    zone_stats: *mut ZoneStats,
) -> *mut TurbofanPipelineStatistics {
    let mut pipeline_statistics: *mut TurbofanPipelineStatistics = std::ptr::null_mut::<TurbofanPipelineStatistics>();
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC438.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
            .get_category_group_enabled)(
            object, c"disabled-by-default-v8.wasm.turbofan".as_ptr()
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC438.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.turbo_stats_wasm.to_bool() {
        let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::construct(
            p,
            info,
            WasmEngine::get_or_create_turbo_statistics(get_wasm_engine()),
            zone_stats,
        );
        pipeline_statistics = p;
        TurbofanPipelineStatistics::begin_phase_kind(pipeline_statistics, c"V8.WasmInitializing".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, function_name = OptimizedCompilationInfo::get_debug_name(info));
        print_str(
            print_str(print_str(json_of as *mut ostream, c"{\"function\":\"".as_ptr()), function_name.get()),
            c"\", \"source\":\"".as_ptr(),
        );
        rt::object!(disassembly = ostringstream::construct());
        rt::scoped!(vector<u32, allocator<u32>>, source_positions = vector::<u32, allocator<u32>>::new());
        let function_bytes = ConstVector::<u8>::with_data(
            (*(*compilation_data).func_body).start,
            WasmCompilationData::body_size(compilation_data),
        );
        let mut module_bytes = ConstVector::<u8>::with_data(std::ptr::null::<u8>(), 0);
        let mut maybe_wire_bytes = WireBytesStorage::get_module_bytes((*compilation_data).wire_bytes_storage);
        if optional::<ModuleWireBytes>::to_bool_2(&raw const maybe_wire_bytes) {
            module_bytes = (*optional::<ModuleWireBytes>::arrow_mut(&raw mut maybe_wire_bytes)).module_bytes();
        }
        disassemble_function_u8(
            wasm_module,
            (*compilation_data).func_index,
            function_bytes,
            module_bytes,
            (*(*compilation_data).func_body).offset,
            disassembly as *mut ostream,
            &raw mut source_positions,
        );
        {
            let mut range = rt::room!(string);
            ostringstream::str(&raw mut range, disassembly);
            let _range = rt::guard(&raw mut range);
            for c in rt::each(string::begin_mut(&raw mut range).__i, string::end_mut(&raw mut range).__i) {
                print_as_escaped_uc16_for_json(json_of as *mut ostream, &AsEscapedUC16ForJSON::new(*c as u16));
            }
        }
        print_str(json_of as *mut ostream, c"\",\n\"sourceLineToBytecodePosition\" : [".as_ptr());
        let mut insert_comma = false;
        for val in rt::values(
            vector::<u32, allocator<u32>>::begin_mut(&raw mut source_positions).__i,
            vector::<u32, allocator<u32>>::end_mut(&raw mut source_positions).__i,
        ) {
            if insert_comma {
                print_str(json_of as *mut ostream, c", ".as_ptr());
            }
            ostream::shl_u32(json_of as *mut ostream, val);
            insert_comma = true;
        }
        print_str(json_of as *mut ostream, c"],\n\"phases\":[".as_ptr());
    }
    pipeline_statistics
}
