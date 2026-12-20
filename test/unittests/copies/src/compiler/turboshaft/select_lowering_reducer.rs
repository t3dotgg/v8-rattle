// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/select-lowering-reducer.h

use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, ConditionWithHint,
    EmitProjectionReducer_31bb, GraphEmitter_d201, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{Any, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{SelectOp_Implementation, SupportedOperations, select_op_implementation};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, register_representation_enum};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_1d3d;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_4f84;

impl SelectLoweringReducer<EmitProjectionReducer_31bb> {
    #[inline]
    pub unsafe fn turboshaft_ctor_6fa00(this: *mut Self) {
        EmitProjectionReducer_31bb::turboshaft_ctor_2bd9a(this as *mut EmitProjectionReducer_31bb);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_1b3b8(this: *mut Self) {
        EmitProjectionReducer_31bb::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer_31bb);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_ad4ae(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V<Any> {
        let mut use_cmove = false;
        match implem {
            select_op_implementation::kForceBranch => {
                use_cmove = false;
            }
            select_op_implementation::kForceCMove => {
                use_cmove = true;
            }
            select_op_implementation::kAny => {
                match rep.value() {
                    register_representation_enum::kWord32 => {
                        use_cmove = SupportedOperations::word32_select();
                    }
                    register_representation_enum::kWord64 => {
                        use_cmove = SupportedOperations::word64_select();
                    }
                    register_representation_enum::kFloat32 => {
                        use_cmove = SupportedOperations::float32_select();
                    }
                    register_representation_enum::kFloat64 => {
                        use_cmove = SupportedOperations::float64_select();
                    }
                    register_representation_enum::kTagged | register_representation_enum::kCompressed => {
                        // TODO(dmercadier): consider enabling use of CMove for
                        // Tagged/Compressed values.
                        use_cmove = false;
                    }
                    register_representation_enum::kSimd128 | register_representation_enum::kSimd256 => {
                        use_cmove = false;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        if use_cmove {
            // We do not lower Select operations that should be implemented with
            // CMove.
            return V::<Any>::new_OpIndex(UniformReducerAdapter_1d3d::ReduceSelect_V_Word32_V_Any_8f6f(
                this as *mut UniformReducerAdapter_1d3d,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                select_op_implementation::kForceCMove,
            ));
        }
        let result = VariableReducer::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::NewLoopInvariantVariable(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base,
            rep.base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_d201>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_d201>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_73c56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_d201>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_2b736(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base, ConditionWithHint::new(cond, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::turboshaft_SetVariable_Variable_OpIndex_cd3c2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base, result, vtrue.base);
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_d201>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_39f5b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::turboshaft_SetVariable_Variable_OpIndex_cd3c2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base, result, vfalse.base);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_d201>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_c47e7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V::<Any>::new_OpIndex(VariableReducer::<SelectLoweringReducer<EmitProjectionReducer_31bb>>::GetVariable(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base,
            result,
        ))
    }
}
