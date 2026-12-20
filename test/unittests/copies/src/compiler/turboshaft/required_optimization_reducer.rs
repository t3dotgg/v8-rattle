// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::ConstVector;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::operations::{ConstantOp, OPERATION_T_OPCODE, Operation, OperationT, RttCanonOp};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::objects::fixed_array::FixedArray;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDeadCodeEliminationReducer;

impl
    RequiredOptimizationReducer<
        DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn reduce_phi_assembler(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerDeadCodeEliminationReducer::get(Self::asm::<AssemblerDeadCodeEliminationReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerDeadCodeEliminationReducer::get(
                            Self::asm::<AssemblerDeadCodeEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<
                    EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                >::reduce_constant_constant_op_storage(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducer>(this)),
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerDeadCodeEliminationReducer::get(Self::asm::<AssemblerDeadCodeEliminationReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerDeadCodeEliminationReducer::get(
                            Self::asm::<AssemblerDeadCodeEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapter::<
                    EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                >::reduce_rtt_canon_4::<V<FixedArray>>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducer>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::reduce_phi_dead_code_elimination_reducer(this as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>, inputs, rep)
    }
}
