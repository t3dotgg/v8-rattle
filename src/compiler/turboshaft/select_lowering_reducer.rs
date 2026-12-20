// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/select-lowering-reducer.h

use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_14cc, AssemblerOpInterface_14cc_ControlFlowHelper_IfState, AssemblerOpInterface_3260,
    AssemblerOpInterface_3260_ControlFlowHelper_IfState, AssemblerOpInterface_5af8,
    AssemblerOpInterface_5af8_ControlFlowHelper_IfState, Assembler_3cdf, Assembler_9a5c, Assembler_GraphVisitor_bef9,
    ConditionWithHint,
};
use crate::src::compiler::turboshaft::dataview_lowering_reducer::{
    DataViewLoweringReducer_3bfc, DataViewLoweringReducer_4fec,
};
use crate::src::compiler::turboshaft::index::{V_Any, V_Word32};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_816a;
use crate::src::compiler::turboshaft::operations::{SelectOp_Implementation, SupportedOperations, select_op_implementation};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, register_representation_enum};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter_1869, UniformReducerAdapter_eccd};
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer_2ee4, VariableReducer_3786, VariableReducer_7ccb};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLoweringReducer_a2e4 {
    pub base: DataViewLoweringReducer_4fec,
}

impl SelectLoweringReducer_a2e4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DataViewLoweringReducer_4fec::ctor(this as *mut DataViewLoweringReducer_4fec);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DataViewLoweringReducer_4fec::dtor(this as *mut DataViewLoweringReducer_4fec);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLoweringReducer_49ed {
    pub base: DataViewLoweringReducer_3bfc,
}

impl SelectLoweringReducer_49ed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DataViewLoweringReducer_3bfc::ctor(this as *mut DataViewLoweringReducer_3bfc);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DataViewLoweringReducer_3bfc::dtor(this as *mut DataViewLoweringReducer_3bfc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLoweringReducer_4c77 {
    pub base: MachineOptimizationReducer_816a,
}

impl SelectLoweringReducer_4c77 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_816a::ctor(this as *mut MachineOptimizationReducer_816a);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOptimizationReducer_816a::dtor(this as *mut MachineOptimizationReducer_816a);
    }
}

impl SelectLoweringReducer_a2e4 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_3cdf { (this as *mut u8).sub(32) as *mut Assembler_3cdf }
}

impl SelectLoweringReducer_49ed {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_9a5c { (this as *mut u8).sub(32) as *mut Assembler_9a5c }
}

impl SelectLoweringReducer_4c77 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }
}

impl SelectLoweringReducer_a2e4 {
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
            return V_Any::new_OpIndex(UniformReducerAdapter_eccd::ReduceSelect_V_Word32_V_Any_7dca(
                this as *mut UniformReducerAdapter_eccd,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                select_op_implementation::kForceCMove,
            ));
        }
        let result = VariableReducer_3786::NewLoopInvariantVariable(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base,
            rep.base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        ConditionWithHint::new(cond, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_3786::SetVariable(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                        result,
                        vtrue.base,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_3786::SetVariable(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                        result,
                        vfalse.base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V_Any::new_OpIndex(VariableReducer_3786::GetVariable(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base,
            result,
        ))
    }
}

impl SelectLoweringReducer_49ed {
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
            return V_Any::new_OpIndex(UniformReducerAdapter_1869::ReduceSelect_V_Word32_V_Any_8d3c(
                this as *mut UniformReducerAdapter_1869,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                select_op_implementation::kForceCMove,
            ));
        }
        let result = VariableReducer_2ee4::NewLoopInvariantVariable(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
            rep.base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_14cc_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_14cc::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_14cc::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        ConditionWithHint::new(cond, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_2ee4::SetVariable(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
                        result,
                        vtrue.base,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_14cc::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_2ee4::SetVariable(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
                        result,
                        vfalse.base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_14cc::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V_Any::new_OpIndex(VariableReducer_2ee4::GetVariable(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base,
            result,
        ))
    }
}

impl SelectLoweringReducer_4c77 {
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
            return MachineOptimizationReducer_816a::ReduceSelect(
                this as *mut MachineOptimizationReducer_816a,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                select_op_implementation::kForceCMove,
            );
        }
        let result = VariableReducer_7ccb::NewLoopInvariantVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
            rep.base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_3260_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_3260::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_3260::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(cond, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_7ccb::SetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
                        result,
                        vtrue.base,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_3260::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer_7ccb::SetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
                        result,
                        vfalse.base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_3260::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V_Any::new_OpIndex(VariableReducer_7ccb::GetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
            result,
        ))
    }
}
