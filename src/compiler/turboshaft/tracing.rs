// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/tracing.h

use crate::lib::fstream::basic_ofstream;
use crate::lib::functional::function_13;
use crate::lib::ios::ios_base;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::turbofan_graph_visualizer::TurboJsonFile;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::graph_visualizer::print_turboshaft_custom_data_per_operation;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tracing {
    pub info: *mut OptimizedCompilationInfo,
}

impl Tracing {
    #[inline]
    pub unsafe fn new(info: *mut OptimizedCompilationInfo) -> Self { Self { info } }

    #[inline]
    pub unsafe fn is_enabled(self) -> bool { OptimizedCompilationInfo::trace_turbo_json(self.info) }

    #[inline]
    pub unsafe fn print_per_operation_data(
        this: *mut Self,
        data_name: *const i8,
        graph: *const Graph,
        printer: *mut function_13,
    ) {
        if !(*this).is_enabled() {
            return;
        }
        rt::object!(json_of = TurboJsonFile::construct((*this).info, ios_base::APP));
        print_turboshaft_custom_data_per_operation(
            json_of as *mut basic_ofstream,
            data_name,
            graph,
            &mut rt::scoped(function_13::new_copy(printer)).0,
        );
    }
}
