// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/tracing.h

use crate::lib::functional::function_8;
use crate::lib::ios::ios_base;
use crate::lib::ostream::ostream;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::turbofan_graph_visualizer::TurboJsonFile;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::graph_visualizer::print_turboshaft_custom_data_per_operation;
use crate::src::compiler::turboshaft::index::OpIndex;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tracing {
    pub info: Ptr<OptimizedCompilationInfo>,
}

impl Tracing {
    #[inline]
    // DCHECK_NOT_NULL(info);
    pub unsafe fn new(info: Ptr<OptimizedCompilationInfo>) -> Self { Self { info } }

    #[inline]
    pub unsafe fn is_enabled(self) -> bool { self.info.trace_turbo_json() }

    #[inline]
    pub unsafe fn print_per_operation_data(
        &self,
        data_name: Ptr<i8>,
        graph: Ptr<Graph>,
        printer: Ptr<function_8<*mut ostream, *const Graph, *mut OpIndex>>,
    ) {
        // DCHECK(printer);
        if !self.is_enabled() {
            return;
        }
        rt::object!(json_of = TurboJsonFile::construct(self.info, ios_base::APP));
        print_turboshaft_custom_data_per_operation(
            json_of.cast(),
            data_name,
            graph,
            Ptr::to(&mut rt::scoped(<function_8<*mut ostream, *const Graph, *mut OpIndex>>::new_copy(printer)).0),
        );
    }
}
