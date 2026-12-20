// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline.cc, src/compiler/pipeline.h
// What libv8.so has in another form than src/compiler/pipeline.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;
use crate::lib::functional::{__policy_func, function_30};

pub unsafe fn create_pipeline_statistics(
    script: DirectHandle<Script>,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    zone_stats: *mut ZoneStats,
) -> *mut TurbofanPipelineStatistics {
    let mut pipeline_statistics: *mut TurbofanPipelineStatistics = ptr::null_mut();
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
    if tracing_enabled || V8_FLAGS.turbo_stats.to_value() || V8_FLAGS.turbo_stats_nvp.to_value() {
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
            DirectHandle::from_handle(OptimizedCompilationInfo::shared_info(info)),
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
    let mut pipeline_statistics: *mut TurbofanPipelineStatistics = ptr::null_mut();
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
    if tracing_enabled || V8_FLAGS.turbo_stats_wasm.to_value() {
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
        let function_bytes = ConstVector::with_data(
            (*(*compilation_data).func_body).start,
            WasmCompilationData::body_size(compilation_data),
        );
        let mut module_bytes = ConstVector::<u8>::with_data(ptr::null(), 0);
        let mut maybe_wire_bytes = WireBytesStorage::get_module_bytes((*compilation_data).wire_bytes_storage);
        if optional::to_bool_2(&raw const maybe_wire_bytes) {
            module_bytes = (*optional::arrow_mut(&raw mut maybe_wire_bytes)).module_bytes();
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
        for val in
            rt::values(vector::begin_mut(&raw mut source_positions).__i, vector::end_mut(&raw mut source_positions).__i)
        {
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

impl CodeAssemblerCompilationJob {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
        installer: *mut function_30,
        assembler_options: *const AssemblerOptions,
        get_call_descriptor: *mut function_3<*mut Zone, *mut CallDescriptor>,
        code_kind: CodeKind,
        name: *const i8,
        profile_data: *const ProfileDataFromFile,
        finalize_order: i32,
    ) {
        *(this as *mut *const rt::Table) = rt::table!(CODE_ASSEMBLER_COMPILATION_JOB_VTABLE);
        TurbofanCompilationJob::construct(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).compilation_info,
            CompilationJobState::ReadyToPrepare,
        );
        *(this as *mut *const rt::Table) = rt::table!(CODE_ASSEMBLER_COMPILATION_JOB_VTABLE);
        (*this).generator = function::new_copy(generator);
        (*this).installer = function_30::new_copy(installer);
        (*this).profile_data = profile_data;
        (*this).initial_graph_hash = 0;
        Zone::construct(&raw mut (*this).zone, Isolate::allocator(isolate), c"CodeAssemblerCompilationJob".as_ptr());
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        CodeAssemblerState::construct_with_call_descriptor(
            &raw mut (*this).code_assembler_state,
            isolate,
            &raw mut (*this).zone,
            function_3::<*mut Zone, *mut CallDescriptor>::call(get_call_descriptor, &raw mut (*this).zone),
            code_kind,
            name,
            builtin,
        );
        (*this).assembler_options = *assembler_options;
        OptimizedCompilationInfo::construct(
            &raw mut (*this).compilation_info,
            string_view::from_value(name),
            &raw mut (*this).zone,
            code_kind,
            builtin::NoBuiltinId,
        );
        (*this).node_origins = OptionalNodeOriginTable::new();
        (*this).jump_opt = unique_ptr::with_ptr(if Self::should_optimize_jumps(isolate) {
            let p = rt::operator_new(size_of::<JumpOptimizationInfo>()) as *mut JumpOptimizationInfo;
            *p = rt::zeroed!(JumpOptimizationInfo);
            JumpOptimizationInfo::construct(p);
            p
        } else {
            ptr::null_mut()
        });
        (*this).pipeline_statistics = unique_ptr::new();
        (*this).finalize_order = finalize_order;
        if FlagValues::TORQUE_DWARF.to_value() {
            OptimizedCompilationInfo::set_source_positions(&raw mut (*this).compilation_info);
        }
        OptimizedCompilationInfo::set_builtin(&raw mut (*this).compilation_info, builtin);
    }

    /// execute_job_impl is implemented in subclasses, as pipelines differ between
    /// using Turbofan and Turboshaft.
    pub unsafe fn finalize_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let code = CodeAssemblerTurboshaftCompilationJob::finalize_code(
            this as *mut CodeAssemblerTurboshaftCompilationJob,
            isolate,
        );
        (*this).code_assembler_state.code_generated = true;
        function_30::call_4(
            &raw const (*this).installer,
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info),
            HandleScope::close_and_escape::<_, Tagged<Code>>(&raw mut scope, code),
        );
        CompilationJobStatus::SUCCEEDED
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftAssemblerBuiltinCompilationJob {
    pub base: TurbofanCompilationJob,
    pub generator: function_9<*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone>,
    pub installer: function_30,
    pub call_descriptor_builder: function_3<*mut Zone, *mut CallDescriptor>,
    pub bytecode_handler_data: BytecodeHandlerData,
    pub name: *const i8,
    pub zone_stats: ZoneStats,
    pub zone: ZoneWithName,
    pub compilation_info: OptimizedCompilationInfo,
    pub data: PipelineData,
    pub assembler_options: AssemblerOptions,
    pub profile_data: *const ProfileDataFromFile,
    pub initial_graph_hash: i32,
    /// Conditionally allocated, depending on flags.
    pub jump_opt: unique_ptr<JumpOptimizationInfo, default_delete<JumpOptimizationInfo>>,
    pub pipeline_statistics: unique_ptr<TurbofanPipelineStatistics, default_delete<TurbofanPipelineStatistics>>,
    /// Used to deterministically order finalization.
    pub finalize_order: i32,
}

impl TurboshaftAssemblerBuiltinCompilationJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::destroy_6::<Malloced>(&raw mut (*this).pipeline_statistics);
        unique_ptr::<JumpOptimizationInfo, default_delete<JumpOptimizationInfo>>::destroy_2::<()>(
            &raw mut (*this).jump_opt,
        );
        PipelineData::destroy(&raw mut (*this).data);
        OptimizedCompilationInfo::destroy(&raw mut (*this).compilation_info);
        ZoneWithName::destroy(&raw mut (*this).zone);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        function_3::destroy(&raw mut (*this).call_descriptor_builder);
        function_30::destroy(&raw mut (*this).installer);
        function_9::destroy(&raw mut (*this).generator);
        TurbofanCompilationJob::destroy(this as *mut TurbofanCompilationJob);
    }
}

impl TurboshaftAssemblerBuiltinCompilationJob {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function_9<*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone>,
        installer: *mut function_30,
        assembler_options: *const AssemblerOptions,
        call_descriptor_builder: *mut function_3<*mut Zone, *mut CallDescriptor>,
        code_kind: CodeKind,
        name: *const i8,
        bytecode_handler_data: BytecodeHandlerData,
        profile_data: *const ProfileDataFromFile,
        finalize_order: i32,
    ) {
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_ASSEMBLER_BUILTIN_COMPILATION_JOB_VTABLE);
        TurbofanCompilationJob::construct(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).compilation_info,
            CompilationJobState::ReadyToPrepare,
        );
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_ASSEMBLER_BUILTIN_COMPILATION_JOB_VTABLE);
        (*this).generator = function_9::new_copy(generator);
        (*this).installer = function_30::new_copy(installer);
        (*this).call_descriptor_builder = function_3::new_copy(call_descriptor_builder);
        (*this).bytecode_handler_data = bytecode_handler_data;
        (*this).name = name;
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        (*this).zone =
            ZoneWithName::new(&raw mut (*this).zone_stats, BUILTIN_COMPILATION_ZONE_NAME.p() as *const i8, false);
        OptimizedCompilationInfo::construct(
            &raw mut (*this).compilation_info,
            string_view::from_value(name),
            ZoneWithName::to_zone_ptr(&raw mut (*this).zone),
            code_kind,
            builtin::NoBuiltinId,
        );
        PipelineData::construct(
            &raw mut (*this).data,
            &raw mut (*this).zone_stats,
            TurboshaftPipelineKind::TSABuiltin,
            isolate,
            &raw mut (*this).compilation_info,
            assembler_options,
            NO_SOURCE_POSITION,
        );
        (*this).assembler_options = AssemblerOptions::new();
        (*this).profile_data = ptr::null();
        (*this).initial_graph_hash = 0;
        (*this).jump_opt = unique_ptr::with_ptr(if Self::should_optimize_jumps(this, isolate) {
            let p = rt::operator_new(size_of::<JumpOptimizationInfo>()) as *mut JumpOptimizationInfo;
            *p = rt::zeroed!(JumpOptimizationInfo);
            JumpOptimizationInfo::construct(p);
            p
        } else {
            ptr::null_mut()
        });
        (*this).pipeline_statistics = unique_ptr::new();
        (*this).finalize_order = finalize_order;
        OptimizedCompilationInfo::set_builtin(&raw mut (*this).compilation_info, builtin);
    }

    pub unsafe fn finalize_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let code = Self::finalize_code(this, isolate);
        function_30::call_4(
            &raw const (*this).installer,
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info),
            HandleScope::close_and_escape::<_, Tagged<Code>>(&raw mut scope, code),
        );
        CompilationJobStatus::SUCCEEDED
    }
}

impl CodeAssemblerTurboshaftCompilationJob {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: *mut Isolate,
        p2: Builtin,
        p3: *mut function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
        p4: *mut function_30,
        p5: *const AssemblerOptions,
        p6: *mut function_3<*mut Zone, *mut CallDescriptor>,
        p7: CodeKind,
        p8: *const i8,
        p9: *const ProfileDataFromFile,
        p10: i32,
    ) {
        CodeAssemblerCompilationJob::construct(
            this as *mut CodeAssemblerCompilationJob,
            p1,
            p2,
            p3,
            p4,
            p5,
            p6,
            p7,
            p8,
            p9,
            p10,
        );
        *(this as *mut *const rt::Table) = rt::table!(CODE_ASSEMBLER_TURBOSHAFT_COMPILATION_JOB_VTABLE);
        OptionalTFDataAndPipeline::construct(&raw mut (*this).pipeline);
        OptionalPipelineData::construct(&raw mut (*this).turboshaft_data);
    }
}

impl Pipeline {
    pub unsafe fn new_cs_linkage_code_stub_builtin_compilation_job(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
        installer: *mut function_30,
        assembler_options: *const AssemblerOptions,
        interface_descriptor: CallDescriptors_Key,
        mut name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let mut get_call_descriptor = NewCSLinkageCodeStubBuiltinCompilationJobClosure { interface_descriptor };
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::from_unique_ptr(
            &mut rt::scoped(make_unique_with_args_assembler_options(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut CodeKind::BUILTIN,
                &raw mut name,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

impl Pipeline {
    pub unsafe fn new_js_linkage_code_stub_builtin_compilation_job(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
        installer: *mut function_30,
        assembler_options: *const AssemblerOptions,
        argc: i32,
        mut name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let mut get_call_descriptor = NewJSLinkageCodeStubBuiltinCompilationJobClosure { argc };
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::from_unique_ptr(
            &mut rt::scoped(make_unique_with_args_assembler_options(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut CodeKind::BUILTIN,
                &raw mut name,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

impl Pipeline {
    pub unsafe fn new_bytecode_handler_compilation_job(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
        installer: *mut function_30,
        assembler_options: *const AssemblerOptions,
        mut name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let mut get_call_descriptor = NewBytecodeHandlerCompilationJobClosure { _empty: 0 };
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::from_unique_ptr(
            &mut rt::scoped(make_unique_with_args_assembler_options(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut CodeKind::BYTECODE_HANDLER,
                &raw mut name,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

impl Pipeline {
    pub unsafe fn new_bytecode_handler_compilation_job_tsa(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function_9<*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone>,
        installer: *mut function_30,
        assembler_options: *const AssemblerOptions,
        mut name: *const i8,
        mut bytecode_handler_data: BytecodeHandlerData,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let mut get_call_descriptor = NewBytecodeHandlerCompilationJobTSAClosure { _empty: 0 };
        unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::from_unique_ptr(
            &mut rt::scoped(make_unique_turboshaft_assembler_builtin_compilation_job(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut CodeKind::BYTECODE_HANDLER,
                &raw mut name,
                &raw mut bytecode_handler_data,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

impl CodeAssemblerCompilationJob {
    pub unsafe fn new_job_for_testing(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
        installer: *mut function_30,
        get_call_descriptor: *mut function_3<*mut Zone, *mut CallDescriptor>,
        mut code_kind: CodeKind,
        mut name: *const i8,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let mut assembler_options = AssemblerOptions::default(isolate);
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(
            &mut rt::scoped(make_unique_code_assembler_turboshaft_compilation_job(
                isolate,
                builtin,
                generator,
                installer,
                &raw mut assembler_options,
                get_call_descriptor,
                &raw mut code_kind,
                &raw mut name,
                &mut ptr::null_mut::<rt::c_void>(),
                &mut -1,
            ))
            .0,
        )
    }
}
