// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::Assembler_e670;
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_5904;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{ConstantOp, Operation, OperationT, RttCanonOp, opcode_};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7556;

impl RequiredOptimizationReducer<EmitProjectionReducer_5904> {
    #[inline]
    pub unsafe fn turboshaft_ctor_bd660(this: *mut Self) {
        EmitProjectionReducer_5904::turboshaft_ctor_77079(this as *mut EmitProjectionReducer_5904);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_431d8(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_e670::Get(Self::Asm::<Assembler_e670>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_e670::Get(Self::Asm::<Assembler_e670>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_7556::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_3fde1(
                    &raw mut (*Self::Asm::<Assembler_e670>(this))
                        .base_NumberBuiltinsReducer_5626
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_e670::Get(Self::Asm::<Assembler_e670>(this), first));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::turboshaft_TryCast_const_1024_c504d::<
                            RttCanonOp,
                            { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                        >(Assembler_e670::Get(Self::Asm::<Assembler_e670>(this), *input));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_7556::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_1fa73(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_7556::ReducePhi_786e(this as *mut UniformReducerAdapter_7556, inputs, rep)
    }
}
