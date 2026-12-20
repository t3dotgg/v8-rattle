// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/select-lowering-reducer.h

use crate::src::base::template_meta_programming::list::List1MachineLoweringReducer;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    Asm_4, AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint,
    ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer,
    ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer,
    ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer, EmitProjectionReducer, GraphEmitter,
    ReduceSelect, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::dataview_lowering_reducer::DataViewLoweringReducer;
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::index::{Any, V, Word32};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{SelectOpImplementation, SupportedOperations};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, RegisterRepresentationEnum};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceSelectLoweringReducer;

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

pub type SelectLoweringReducerGraphEmitter = SelectLoweringReducer<
    DataViewLoweringReducer<
        FastApiCallLoweringReducer<
            VariableReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >,
        >,
    >,
>;

impl<Next: Copy> SelectLoweringReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy>(this: *mut Self)
    where
        Next: Construct<V, U, (), T, (), (), (), (), (), ()>,
    {
        <Next as Construct<V, U, (), T, (), (), (), (), (), ()>>::construct(this as *mut Next);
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy> Construct<T, U, V, (), (), (), (), (), (), ()>
    for SelectLoweringReducer<Next>
where
    Next: Construct<V, U, (), T, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SelectLoweringReducer::<Next>::construct::<T, U, V>(this) }
}

impl<Next: Copy> Destroy for SelectLoweringReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SelectLoweringReducer::<Next>::destroy(this) }
}

impl SelectLoweringReducerGraphEmitter {
    #[inline]
    pub unsafe fn reduce_select(
        this: *mut Self,
        cond: V<Word32>,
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
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            >::reduce_select::<
                V<Word32>,
                V<Any>,
                V<Any>,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                >,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                SelectOpImplementation::ForceCMove,
            ));
        }
        let result = VariableReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::new_loop_invariant_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this)),
            rep.base,
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(this)),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)), ConditionWithHint::new(cond, BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::set_variable::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(this)),
                        result,
                        vtrue.base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::set_variable::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(this)),
                        result,
                        vfalse.base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::from_op_index(VariableReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::get_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this)),
            result,
        ))
    }
}

impl
    SelectLoweringReducer<
        DataViewLoweringReducer<
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_select(
        this: *mut Self,
        cond: V<Word32>,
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
                UniformReducerAdapter::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>::reduce_select::<
                    V<Word32>,
                    V<Any>,
                    V<Any>,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    cond,
                    vtrue,
                    vfalse,
                    rep,
                    hint,
                    SelectOpImplementation::ForceCMove,
                ),
            );
        }
        let result = VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::new_loop_invariant_variable(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), rep.base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        ConditionWithHint::new(cond, BranchHint::None),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), result, vtrue.base);
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), result, vfalse.base);
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::from_op_index(VariableReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
        >::get_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)),
            result,
        ))
    }
}

impl
    SelectLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_select(
        this: *mut Self,
        cond: V<Word32>,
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
            return MachineOptimizationReducer::<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
            >::reduce_select::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                this as *mut MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                >,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                SelectOpImplementation::ForceCMove,
            );
        }
        let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::new_loop_invariant_variable(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
            rep.base,
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(this)),
                            ConditionWithHint::new(cond, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        result,
                        vtrue.base,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        result,
                        vfalse.base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::from_op_index(VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
            result,
        ))
    }
}

impl<T: Copy, Next: Copy> Asm_4<T> for SelectLoweringReducer<Next> {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut T { SelectLoweringReducer::<Next>::asm::<T>(this) }
}

rt::forward!(SelectLoweringReducerGraphEmitter as ReduceSelect<(), (), (), (), ()>: reduce_select(this: *mut Self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = Self::reduce_select);
rt::forward!(SelectLoweringReducer<DataViewLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>>> as ReduceSelect<(), (), (), (), ()>: reduce_select(this: *mut Self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = SelectLoweringReducer::<DataViewLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>>>::reduce_select);
#[cfg(feature = "unittests")]
rt::forward!(SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>> as ReduceSelect<(), (), (), (), ()>: reduce_select(this: *mut Self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = SelectLoweringReducer::<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>::reduce_select);
rt::forward!(SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>> as ReduceSelect<(), (), (), (), ()>: reduce_select(this: *mut Self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = SelectLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>::reduce_select);
