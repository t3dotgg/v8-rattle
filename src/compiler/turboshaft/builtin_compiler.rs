// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-compiler.cc

use crate::lib::string_view::string_view;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turboshaft::graph::{Graph, graph_origin};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::pipelines::kTempZoneName;
use crate::src::compiler::turboshaft::zone_with_name::{ZoneWithName_builtin_compilation_zone, ZoneWithName_temp_zone};
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_c1780;
use crate::src::copies::lib::__optional::optional::optional_BytecodeHandlerData;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle_Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;

pub static kBuiltinCompilationZoneName: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"builtin-compilation-zone"));

pub unsafe fn BuildWithTurboshaftAssemblerImpl(
    isolate: *mut Isolate,
    builtin: Builtin,
    generator: Option<unsafe fn(*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone)>,
    call_descriptor_builder: *mut __Cr_function_fn_c1780,
    name: *const i8,
    options: *const AssemblerOptions,
    code_kind: CodeKind,
    bytecode_handler_data: optional_BytecodeHandlerData,
) -> DirectHandle_Code {
    let mut zone_stats = rt::room!(ZoneStats);
    ZoneStats::ctor(&raw mut zone_stats, Isolate::allocator(isolate));
    let _zone_stats = rt::guard(&raw mut zone_stats);
    let mut zone = ZoneWithName_builtin_compilation_zone::new(
        &raw mut zone_stats,
        kBuiltinCompilationZoneName.p() as *const i8,
        false,
    );
    let _zone = rt::guard(&raw mut zone);
    rt::large!(info, OptimizedCompilationInfo);
    OptimizedCompilationInfo::ctor(
        info,
        string_view::__Cr_new_i8_ptr_1bb49(name),
        ZoneWithName_builtin_compilation_zone::to_Zone_ptr(&raw mut zone),
        code_kind,
        builtin,
    );
    let _info = rt::guard(info);
    let call_descriptor = __Cr_function_fn_c1780::call(
        call_descriptor_builder,
        ZoneWithName_builtin_compilation_zone::to_Zone_ptr(&raw mut zone),
    );
    rt::large!(data, PipelineData);
    PipelineData::ctor(
        data,
        &raw mut zone_stats,
        turboshaft_pipeline_kind::kTSABuiltin,
        isolate,
        info,
        options,
        kNoSourcePosition,
    );
    let _data = rt::guard(data);
    PipelineData::InitializeBuiltinComponent(data, call_descriptor, bytecode_handler_data);
    PipelineData::InitializeGraphComponent(
        data,
        std::ptr::null_mut::<SourcePositionTable>(),
        graph_origin::kPureTurboshaft,
    );
    let mut temp_zone = ZoneWithName_temp_zone::new(&raw mut zone_stats, kTempZoneName.p() as *const i8, false);
    let _temp_zone = rt::guard(&raw mut temp_zone);
    rt::known(generator)(
        data,
        isolate,
        PipelineData::graph(data),
        ZoneWithName_temp_zone::to_Zone_ptr(&raw mut temp_zone),
    );
    let code = DirectHandle_Code::new_Code(
        Pipeline::GenerateCodeForTurboshaftBuiltin(
            data,
            call_descriptor,
            builtin,
            name,
            ProfileDataFromFile::TryRead(name),
        )
        .ToHandleChecked(),
    );
    code
}
