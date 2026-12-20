// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/select-lowering-reducer.h

use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, ConditionWithHint, ControlFlowHelperIfState, EmitProjectionReducerSelectLoweringReducer,
    GraphEmitterSelectLoweringReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{Any, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{OperationT, SelectOp, SelectOpImplementation, SupportedOperations};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, RegisterRepresentationEnum};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterSelectLoweringReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerSelectLoweringReducer;

impl SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_select(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        let use_cmove: bool = match implem {
            SelectOpImplementation::ForceBranch => false,
            SelectOpImplementation::ForceCMove => true,
            SelectOpImplementation::Any => match rep.value() {
                RegisterRepresentationEnum::Word32 => SupportedOperations::word32_select(),
                RegisterRepresentationEnum::Word64 => SupportedOperations::word64_select(),
                RegisterRepresentationEnum::Float32 => SupportedOperations::float32_select(),
                RegisterRepresentationEnum::Float64 => SupportedOperations::float64_select(),
                RegisterRepresentationEnum::Tagged | RegisterRepresentationEnum::Compressed => {
                    // TODO(dmercadier): consider enabling use of CMove for
                    // Tagged/Compressed values.
                    false
                }
                RegisterRepresentationEnum::Simd128 | RegisterRepresentationEnum::Simd256 => false,
            },
        };
        if use_cmove {
            // We do not lower Select operations that should be implemented with
            // CMove.
            return V::from_op_index(UniformReducerAdapterSelectLoweringReducer::reduce_select_3::<
                V<WordWithBits<32>>,
                V<Any>,
                { OperationT::<SelectOp>::OPCODE as u8 },
            >(
                this as *mut UniformReducerAdapterSelectLoweringReducer,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                SelectOpImplementation::ForceCMove,
            ));
        }
        let result = VariableReducer::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>::new_loop_invariant_variable(&raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack as *mut VariableReducer<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>, rep.base);
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSelectLoweringReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSelectLoweringReducer>>::control_flow_helper_end_if_select_lowering_reducer(&raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSelectLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSelectLoweringReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSelectLoweringReducer>>, ConditionWithHint::new(cond, BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>::set_variable::<
                        AssemblerSelectLoweringReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack
                            as *mut VariableReducer<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
                        result,
                        vtrue.base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSelectLoweringReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSelectLoweringReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>::set_variable::<
                        AssemblerSelectLoweringReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack
                            as *mut VariableReducer<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
                        result,
                        vfalse.base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSelectLoweringReducer>>::control_flow_helper_finish_if_block_select_lowering_reducer(&raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSelectLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::from_op_index(
            VariableReducer::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>::get_variable(
                &raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack
                    as *mut VariableReducer<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
                result,
            ),
        )
    }
}
