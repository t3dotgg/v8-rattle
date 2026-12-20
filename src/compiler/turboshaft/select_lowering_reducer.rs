// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/select-lowering-reducer.h

use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerDataViewLoweringReducerVariableReducer, AssemblerOpInterface,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint, Construct, ControlFlowHelperIfState,
    Destroy, EmitProjectionReducer, EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
    EmitProjectionReducerDataViewLoweringReducerVariableReducer,
    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer, GraphEmitterDataViewLoweringReducerVariableReducer,
    GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::dataview_lowering_reducer::{
    DataViewLoweringReducer, DataViewLoweringReducerStackBottom,
};
use crate::src::compiler::turboshaft::index::{Any, V, WordWithBits};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{OperationT, SelectOp, SelectOpImplementation, SupportedOperations};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, RegisterRepresentationEnum};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer,
    UniformReducerAdapterDataViewLoweringReducerVariableReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerWasmLoweringReducer;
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

impl<Next: Copy> SelectLoweringReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct<T, (), (), (), (), ()>,
    {
        <Next as Construct<T, (), (), (), (), ()>>::construct(this as *mut Next);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }
}

pub type SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerVariableReducerDataViewLoweringReducer =
    SelectLoweringReducer<
        DataViewLoweringReducer<VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>>,
    >;

pub type SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer =
    SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerWasmLoweringReducer>>>;

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), ()> for SelectLoweringReducer<Next>
where
    Next: Construct<T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SelectLoweringReducer::<Next>::construct::<T>(this) }
}

impl<Next: Copy> Destroy for SelectLoweringReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SelectLoweringReducer::<Next>::destroy(this) }
}

impl SelectLoweringReducer<DataViewLoweringReducerStackBottom> {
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
            return V::from_op_index(
                UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer::reduce_select::<
                    V<WordWithBits<32>>,
                    V<Any>,
                    V<Any>,
                    EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                    0,
                    (),
                >(
                    this as *mut UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer,
                    cond,
                    vtrue,
                    vfalse,
                    rep,
                    hint,
                    SelectOpImplementation::ForceCMove,
                ),
            );
        }
        let result = VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::new_loop_invariant_variable(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>, rep.base);
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::control_flow_helper_bind_if(
                        &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        ConditionWithHint::new(cond, BranchHint::None),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::set_variable::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>, result, vtrue.base);
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::control_flow_helper_bind_else(
                        &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::set_variable::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>, result, vfalse.base);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::from_op_index(
            VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::get_variable(
                &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this))
                    .base_reducer_stack
                    as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                result,
            ),
        )
    }
}

impl SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerVariableReducerDataViewLoweringReducer {
    #[inline]
    pub unsafe fn reduce_select(this: *mut Self, cond: V<WordWithBits<32>>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> {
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
            }
        };
        if use_cmove {
            // We do not lower Select operations that should be implemented with
            // CMove.
            return V::from_op_index(UniformReducerAdapterDataViewLoweringReducerVariableReducer::reduce_select::<V<WordWithBits<32>>, V<Any>, V<Any>, EmitProjectionReducerDataViewLoweringReducerVariableReducer, (), (), (), (), (), { OperationT::<SelectOp>::OPCODE as u8 }, ()>(this as *mut UniformReducerAdapterDataViewLoweringReducerVariableReducer, cond, vtrue, vfalse, rep, hint, SelectOpImplementation::ForceCMove));
        }
        let result = VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::new_loop_invariant_variable(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>, rep.base);
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, ConditionWithHint::new(cond, BranchHint::None), &raw mut state) as i32;
                    bound
                } != 0 {
                    VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>, result, vtrue.base);
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, &raw mut state) as i32;
                    bound
                } != 0 {
                    VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>, result, vfalse.base);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::from_op_index(VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::get_variable(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>, result))
    }
}

impl SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer {
    #[inline]
    pub unsafe fn reduce_select(this: *mut Self, cond: V<WordWithBits<32>>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> {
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
            }
        };
        if use_cmove {
            // We do not lower Select operations that should be implemented with
            // CMove.
            return MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducerWasmLoweringReducer>>::reduce_select::<ValueNumberingReducerWasmLoweringReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer, 0, ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>(this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerWasmLoweringReducer>>, cond, vtrue, vfalse, rep, hint, SelectOpImplementation::ForceCMove);
        }
        let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::new_loop_invariant_variable(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>, rep.base);
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_end_if_wasm_lowering_reducer(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(cond, BranchHint::None), &raw mut state) as i32;
                    bound
                } != 0 {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>, result, vtrue.base);
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state) as i32;
                    bound
                } != 0 {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>, result, vfalse.base);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_finish_if_block_wasm_lowering_reducer(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::from_op_index(VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>, result))
    }
}
