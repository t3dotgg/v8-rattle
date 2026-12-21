// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::Vector;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{ConstantOp, OPERATION_T_OPCODE, OperationT, RttCanonOp};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use rt::{Place as _, Ptr, Text as _};

impl RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>> {
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerBytecodeHandlerReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerBytecodeHandlerReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same Constant, then we re-emit
                // this Constant rather than emitting a Phi. This is a good idea in
                // general, but is in particular needed for Constant that are used as
                // call target: if they were merged into a Phi, this would result in an
                // indirect call rather than a direct one, which:
                //   - is probably slower than a direct call in general
                //   - is probably not supported for builtins on 32-bit architectures.
                return rt::base_after!(
                    self.asm::<AssemblerBytecodeHandlerReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceBytecodeHandlerReducer>
                )
                .reduce_constant_3(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerBytecodeHandlerReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerBytecodeHandlerReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerBytecodeHandlerReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceBytecodeHandlerReducer>
                )
                .reduce_rtt_canon_fixed_array(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceBytecodeHandlerReducer>::reduce_phi_3(self, inputs, rep)
    }
}
