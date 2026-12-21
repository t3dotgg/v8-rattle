// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/builtin-compiler.cc

use crate::lib::functional::function_2;
use crate::lib::optional::optional_3;
use crate::lib::string_view::string_view;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::NO_SOURCE_POSITION;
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
use rt::{Place as _, Ptr, Text as _};

pub static BUILTIN_COMPILATION_ZONE_NAME: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"builtin-compilation-zone"));

pub unsafe fn build_with_turboshaft_assembler_impl(
    isolate: Ptr<Isolate>,
    builtin: Builtin,
    generator: Option<unsafe fn(*mut PipelineData, *mut Isolate, *mut Graph, *mut Zone)>,
    call_descriptor_builder: Ptr<function_2<*mut Zone, *mut CallDescriptor>>,
    name: Ptr<i8>,
    options: Ptr<AssemblerOptions>,
    code_kind: CodeKind,
    bytecode_handler_data: optional_3<BytecodeHandlerData>,
) -> DirectHandle<Code> {
    // DCHECK_EQ(code_kind == CodeKind::BYTECODE_HANDLER, bytecode_handler_data.has_value());
    rt::object!(zone_stats = ZoneStats::construct(isolate.allocator()));
    rt::scoped!(ZoneWithName, zone = ZoneWithName::new(zone_stats, BUILTIN_COMPILATION_ZONE_NAME.p().cast(), false));
    rt::object!(
        info =
            OptimizedCompilationInfo::construct(string_view::from_value(name), zone.to_zone_ptr(), code_kind, builtin)
    );
    let call_descriptor = call_descriptor_builder.call_fn(zone.to_zone_ptr());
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
    data.initialize_builtin_component(call_descriptor, bytecode_handler_data);
    data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
    rt::scoped!(ZoneWithName, temp_zone = ZoneWithName::new(zone_stats, TEMP_ZONE_NAME.p().cast(), false));
    rt::known(generator)(data.raw(), isolate.raw(), data.graph().raw(), temp_zone.to_zone_ptr().raw());
    let code = <DirectHandle<Code>>::from_handle(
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
