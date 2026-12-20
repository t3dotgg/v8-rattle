// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/select-lowering-reducer.h

use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::turboshaft::assembler::ConditionWithHint;
use crate::src::compiler::turboshaft::index::{V_Any, V_Word32};
use crate::src::compiler::turboshaft::operations::{SelectOp_Implementation, SupportedOperations, select_op_implementation};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, register_representation_enum};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_450d, AssemblerOpInterface_450d_ControlFlowHelper_IfState, Assembler_GraphVisitor_4f84,
    EmitProjectionReducer_31bb,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_1d3d;
use crate::test_::unittests::copies::src::compiler::turboshaft::variable_reducer::VariableReducer_1a2e;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLoweringReducer_2c4d {
    pub base: EmitProjectionReducer_31bb,
}

impl SelectLoweringReducer_2c4d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_31bb::ctor(this as *mut EmitProjectionReducer_31bb); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_31bb::dtor(this as *mut EmitProjectionReducer_31bb); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_4f84 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_4f84
    }

    #[inline]
    pub unsafe fn ReduceSelect(
        this: *mut Self,
        cond: V_Word32,
        vtrue: V_Any,
        vfalse: V_Any,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V_Any {
        let mut use_cmove: bool = false;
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
            return V_Any::new_OpIndex(UniformReducerAdapter_1d3d::ReduceSelect_V_Word32_V_Any_8f6f(
                this as *mut UniformReducerAdapter_1d3d,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                select_op_implementation::kForceCMove,
            ));
        }
        let result = VariableReducer_1a2e::NewLoopInvariantVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base,
            rep.base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_450d_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_450d::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_450d::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base,
                        ConditionWithHint::new(cond, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_1a2e::SetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base,
                        result,
                        vtrue.base,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_450d::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_1a2e::SetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base,
                        result,
                        vfalse.base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_450d::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V_Any::new_OpIndex(VariableReducer_1a2e::GetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base,
            result,
        ))
    }
}
