// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/select-lowering-reducer.h

use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, Assembler_3cdf, Assembler_9a5c,
    Assembler_GraphVisitor_bef9, ConditionWithHint, EmitProjectionReducer, EmitProjectionReducer_06b8,
    EmitProjectionReducer_a479, GraphEmitter_3461, GraphEmitter_79b1, GraphEmitter_f57e, ReducerBase,
};
use crate::src::compiler::turboshaft::dataview_lowering_reducer::{DataViewLoweringReducer, DataViewLoweringReducer_4fec};
use crate::src::compiler::turboshaft::index::{Any, V, WordWithBits};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{SelectOp_Implementation, SupportedOperations, select_op_implementation};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, register_representation_enum};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter_1869, UniformReducerAdapter_eccd};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_0cb1;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;

// Lowers Select operations to diamonds.
//
// A Select is conceptually somewhat similar to a ternary if:
//
//       res = Select(cond, val_true, val_false)
//
// means:
//
//       res = cond ? val_true : val_false
//
// SelectLoweringReducer lowers such operations into:
//
//     if (cond) {
//         res = val_true
//     } else {
//         res = val_false
//     }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectLoweringReducer<Next> {
    pub base: Next,
}

impl SelectLoweringReducer<DataViewLoweringReducer_4fec> {
    #[inline]
    pub unsafe fn turboshaft_ctor_18e8d(this: *mut Self) {
        DataViewLoweringReducer_4fec::turboshaft_ctor_72971(this as *mut DataViewLoweringReducer_4fec);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_c1764(this: *mut Self) {
        DataViewLoweringReducer_4fec::turboshaft_dtor_ad8d1(this as *mut DataViewLoweringReducer_4fec);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_87fcb(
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
            return V::<Any>::new_OpIndex(UniformReducerAdapter_eccd::ReduceSelect_V_Word32_V_Any_7dca(
                this as *mut UniformReducerAdapter_eccd,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                select_op_implementation::kForceCMove,
            ));
        }
        let result = VariableReducer::<EmitProjectionReducer_06b8>::NewLoopInvariantVariable(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base,
            rep.base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(cond, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducer_06b8>::turboshaft_SetVariable_Variable_OpIndex_69c7e(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                        result,
                        vtrue.base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducer_06b8>::turboshaft_SetVariable_Variable_OpIndex_69c7e(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                        result,
                        vfalse.base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V::<Any>::new_OpIndex(VariableReducer::<EmitProjectionReducer_06b8>::GetVariable(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base,
            result,
        ))
    }
}

pub type SelectLoweringReducer_49ed =
    SelectLoweringReducer<DataViewLoweringReducer<VariableReducer<EmitProjectionReducer_a479>>>;

impl SelectLoweringReducer_49ed {
    #[inline]
    pub unsafe fn turboshaft_ctor_f7386(this: *mut Self) {
        DataViewLoweringReducer::<VariableReducer<EmitProjectionReducer_a479>>::turboshaft_ctor_e5675(
            this as *mut DataViewLoweringReducer<VariableReducer<EmitProjectionReducer_a479>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_c40ae(this: *mut Self) {
        DataViewLoweringReducer::<VariableReducer<EmitProjectionReducer_a479>>::turboshaft_dtor_6e4f4(
            this as *mut DataViewLoweringReducer<VariableReducer<EmitProjectionReducer_a479>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_c1049(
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
            return V::<Any>::new_OpIndex(UniformReducerAdapter_1869::ReduceSelect_V_Word32_V_Any_8d3c(
                this as *mut UniformReducerAdapter_1869,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                select_op_implementation::kForceCMove,
            ));
        }
        let result = VariableReducer::<EmitProjectionReducer_a479>::NewLoopInvariantVariable(
            &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
            rep.base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_3461>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_89e4d(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_3eeee(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, ConditionWithHint::new(cond, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducer_a479>::turboshaft_SetVariable_Variable_OpIndex_b5c85(
                        &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
                        result,
                        vtrue.base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_13f28(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducer_a479>::turboshaft_SetVariable_Variable_OpIndex_b5c85(
                        &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
                        result,
                        vfalse.base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_3461>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_5eb68(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V::<Any>::new_OpIndex(VariableReducer::<EmitProjectionReducer_a479>::GetVariable(
            &raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base,
            result,
        ))
    }
}

pub type SelectLoweringReducer_4c77 =
    SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_0cb1>>>;

impl SelectLoweringReducer_4c77 {
    #[inline]
    pub unsafe fn turboshaft_ctor_0a2e6(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_0cb1>>::turboshaft_ctor_69725(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_0cb1>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_3688c(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_0cb1>>::turboshaft_dtor_117d3(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_0cb1>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_36851(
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
            return MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_0cb1>>::turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_52586(this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_0cb1>>, cond, vtrue, vfalse, rep, hint, select_op_implementation::kForceCMove);
        }
        let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::NewLoopInvariantVariable(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base,
            rep.base,
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_f57e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_8ab5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_32d56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(cond, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_SetVariable_Variable_OpIndex_47c37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base, result, vtrue.base);
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_87cb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_SetVariable_Variable_OpIndex_47c37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base, result, vfalse.base);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_9cf1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V::<Any>::new_OpIndex(VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::GetVariable(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base,
            result,
        ))
    }
}

impl<Next: Copy> SelectLoweringReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }
}
