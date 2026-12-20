// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/tracing.h

use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::turbofan_graph_visualizer::TurboJsonFile;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::graph_visualizer::PrintTurboshaftCustomDataPerOperation;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_6139c;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tracing {
    pub info_: *mut OptimizedCompilationInfo,
}

impl Tracing {
    #[inline]
    pub unsafe fn new(info: *mut OptimizedCompilationInfo) -> Self { Self { info_: info } }

    #[inline]
    pub unsafe fn is_enabled(self) -> bool { OptimizedCompilationInfo::trace_turbo_json(self.info_) }

    #[inline]
    pub unsafe fn PrintPerOperationData(
        this: *mut Self,
        data_name: *const i8,
        graph: *const Graph,
        printer: *mut __Cr_function_fn_6139c,
    ) {
        if !(*this).is_enabled() {
            return;
        }
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, (*this).info_, ios_base::app);
        let _json_of = rt::guard(json_of);
        PrintTurboshaftCustomDataPerOperation(
            json_of as *mut ofstream,
            data_name,
            graph,
            &mut rt::scoped(__Cr_function_fn_6139c::new(printer)).0,
        );
    }
}
