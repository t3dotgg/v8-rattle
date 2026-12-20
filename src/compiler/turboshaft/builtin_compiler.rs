// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-compiler.cc

use crate::lib::functional::function_3;
use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::pipelines::TEMP_ZONE_NAME;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;

pub static BUILTIN_COMPILATION_ZONE_NAME: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"builtin-compilation-zone"));

pub unsafe fn build_with_turboshaft_assembler_impl(
    isolate: *mut Isolate,
    builtin: Builtin,
    generator: Option<unsafe fn(*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone)>,
    call_descriptor_builder: *mut function_3<*mut Zone, *mut CallDescriptor>,
    name: *const i8,
    options: *const AssemblerOptions,
    code_kind: CodeKind,
    bytecode_handler_data: optional<BytecodeHandlerData>,
) -> DirectHandle<Code> {
    rt::object!(zone_stats = ZoneStats::construct(Isolate::allocator(isolate)));
    rt::scoped!(
        ZoneWithName,
        zone = ZoneWithName::new(zone_stats, BUILTIN_COMPILATION_ZONE_NAME.p() as *const i8, false)
    );
    rt::object!(
        info = OptimizedCompilationInfo::construct(
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
            ZoneWithName::to_zone_ptr(&raw mut zone),
            code_kind,
            builtin
        )
    );
    let call_descriptor = function_3::<*mut Zone, *mut CallDescriptor>::call(
        call_descriptor_builder,
        ZoneWithName::to_zone_ptr(&raw mut zone),
    );
    rt::object!(
        data = PipelineData::construct(
            zone_stats,
            TurboshaftPipelineKind::TSABuiltin,
            isolate,
            info,
            options,
            NO_SOURCE_POSITION
        )
    );
    PipelineData::initialize_builtin_component(data, call_descriptor, bytecode_handler_data);
    PipelineData::initialize_graph_component(
        data,
        std::ptr::null_mut::<SourcePositionTable>(),
        GraphOrigin::PureTurboshaft,
    );
    rt::scoped!(ZoneWithName, temp_zone = ZoneWithName::new(zone_stats, TEMP_ZONE_NAME.p() as *const i8, false));
    rt::known(generator)(data, isolate, PipelineData::graph(data), ZoneWithName::to_zone_ptr(&raw mut temp_zone));
    let code = DirectHandle::<Code>::from_handle(
        Pipeline::generate_code_for_turboshaft_builtin(
            data,
            call_descriptor,
            builtin,
            name,
            ProfileDataFromFile::try_read(name),
        )
        .to_handle_checked(),
    );
    code
}
