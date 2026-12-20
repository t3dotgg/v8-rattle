// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::Vector_const_OpIndex;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::{Assembler_e670, EmitProjectionReducer_5904};
use crate::src::builtins::copies::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7556;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{ConstantOp, Operation, RttCanonOp};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;

// The RequiredOptimizationReducer performs reductions that might be needed for
// correctness, because instruction selection or other reducers rely on it. In
// particular, we have the following dependencies:
//   - VariableReducer can introduce phi nodes for call target constants, which
//     have to be reduced in order for instruction selection to detect the call
//     target. So we have to run RequiredOptimizationReducer at least once after
//     every occurence of VariableReducer.
//   - Loop peeling/unrolling can introduce phi nodes for RttCanons, which have
//     to be reduced to aid `WasmGCTypedOptimizationReducer` resolve type
//     indices corresponding to RttCanons.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_6e09 {
    pub base: EmitProjectionReducer_5904,
}

impl RequiredOptimizationReducer_6e09 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_5904::ctor(this as *mut EmitProjectionReducer_5904); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_5904::dtor(this as *mut EmitProjectionReducer_5904); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_e670::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_e670::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_7556::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_e670::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_e670::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_7556::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_7556::ReducePhi_786e(this as *mut UniformReducerAdapter_7556, inputs, rep)
    }
}
