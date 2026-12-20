// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-compiler.cc

use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turboshaft::graph::{Graph, graph_origin};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::pipelines::kTempZoneName;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;

pub static kBuiltinCompilationZoneName: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"builtin-compilation-zone"));

pub unsafe fn BuildWithTurboshaftAssemblerImpl(
    isolate: *mut Isolate,
    builtin: Builtin,
    generator: Option<unsafe fn(*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone)>,
    call_descriptor_builder: *mut __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>,
    name: *const i8,
    options: *const AssemblerOptions,
    code_kind: CodeKind,
    bytecode_handler_data: __Cr_optional_15d95<BytecodeHandlerData>,
) -> DirectHandle<Code> {
    rt::local!(zone_stats, ZoneStats);
    ZoneStats::ctor(zone_stats, Isolate::allocator(isolate));
    let _zone_stats = rt::guard(zone_stats);
    let mut zone = ZoneWithName::new(zone_stats, kBuiltinCompilationZoneName.p() as *const i8, false);
    let _zone = rt::guard(&raw mut zone);
    rt::local!(info, OptimizedCompilationInfo);
    OptimizedCompilationInfo::ctor(
        info,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
        ZoneWithName::to_Zone_ptr(&raw mut zone),
        code_kind,
        builtin,
    );
    let _info = rt::guard(info);
    let call_descriptor = __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_call_T_const_a7ced(
        call_descriptor_builder,
        ZoneWithName::to_Zone_ptr(&raw mut zone),
    );
    rt::local!(data, PipelineData);
    PipelineData::ctor(
        data,
        zone_stats,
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
    let mut temp_zone = ZoneWithName::new(zone_stats, kTempZoneName.p() as *const i8, false);
    let _temp_zone = rt::guard(&raw mut temp_zone);
    rt::known(generator)(data, isolate, PipelineData::graph(data), ZoneWithName::to_Zone_ptr(&raw mut temp_zone));
    let code = DirectHandle::<Code>::internal_new_T_674_f08ef(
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
