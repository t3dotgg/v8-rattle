// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-graph-builder.cc, src/compiler/turboshaft/turbolev-graph-builder.h
// What libv8.so has in another form than src/compiler/turboshaft/turbolev_graph_builder.rs, or alone.

use super::*;

impl GraphBuildingNodeProcessor {
    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(
        &self,
        node: Ptr<Float64SpeculateSafeAdd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Just lower it as Float64Add.
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_add(
                        ConstOrV::from_op_index(self.map_input(node.left_input_2(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input_2(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }
}
