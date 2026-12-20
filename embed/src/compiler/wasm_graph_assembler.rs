// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-graph-assembler.cc, src/compiler/wasm-graph-assembler.h
// What libv8.so has in another form than src/compiler/wasm_graph_assembler.rs, or alone.

use super::*;
use crate::lib::optional::OptionalFnFunction_18;

impl WasmGraphAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mcgraph: *mut MachineGraph, zone: *mut Zone) {
        GraphAssembler::construct(
            this as *mut GraphAssembler,
            mcgraph,
            zone,
            BranchSemantics::Machine,
            &mut rt::scoped(OptionalFnFunction_18::from_nullopt_t(NULLOPT)).0,
            false,
        );
        (*this).base.vptr = rt::table!(WASM_GRAPH_ASSEMBLER_VTABLE);
        SimplifiedOperatorBuilder::construct(&raw mut (*this).simplified, zone);
        CommonOperatorBuilder::construct(&raw mut (*this).common, zone);
    }
}
