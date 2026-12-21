// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/select-lowering-reducer.h

use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint,
    ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer,
    ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer,
    ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::ReduceSelect_3;
use crate::src::compiler::turboshaft::dataview_lowering_reducer::DataViewLoweringReducer;
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::index::{Any, V, Word32};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{SelectOpImplementation, SupportedOperations};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, RegisterRepresentationEnum};
use crate::src::compiler::turboshaft::required_optimization_reducer::{Construct_2, Destroy_4};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceSelectLoweringReducer;
use rt::{Place as _, Ptr, Text as _};

pub trait Construct: Sized {
    unsafe fn construct(&self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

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

rt::derives!([Next: Copy] SelectLoweringReducer<Next>, base: Next);

pub type SelectLoweringReducerGraphEmitter = SelectLoweringReducer<
    DataViewLoweringReducer<
        FastApiCallLoweringReducer<
            VariableReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >,
        >,
    >,
>;

impl<T: Copy> SelectLoweringReducer<DataViewLoweringReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        DataViewLoweringReducer<T>: Construct,
    {
        <DataViewLoweringReducer<T> as Construct>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        DataViewLoweringReducer<T>: Destroy,
    {
        <DataViewLoweringReducer<T> as Destroy>::destroy(self);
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
    pub unsafe fn construct(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_select(
        &self,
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
            >(self, cond, vtrue, vfalse, rep, hint, SelectOpImplementation::ForceCMove);
        }
        let result = rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
        )
        .new_loop_invariant_variable(rep.base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new(cond, BranchHint::None), state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
                )
                .set_variable(result, vtrue.base);
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
                )
                .set_variable(result, vfalse.base);
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        V::from_op_index(
            rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
            )
            .get_variable(result),
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>> as Construct_2: construct(&self) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>> as Destroy_4: destroy(&self) = Self::destroy);
rt::forward!(SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>> as Construct_2: construct(&self) = Self::construct);
rt::forward!(SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>> as Destroy_4: destroy(&self) = Self::destroy);

impl<Next: Copy> SelectLoweringReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }
}

impl SelectLoweringReducerGraphEmitter {
    #[inline]
    pub unsafe fn reduce_select(
        &self,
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
            >::reduce_select::<V<Word32>, V<Any>, V<Any>, 0>(
                self,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                SelectOpImplementation::ForceCMove,
            ));
        }
        let result = rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
            AssemblerData,
            VariableReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >
        )
        .new_loop_invariant_variable(rep.base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new(cond, BranchHint::None), state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                    AssemblerData,
                    VariableReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >
                )
                .set_variable_assembler(result, vtrue.base);
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                    AssemblerData,
                    VariableReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >
                )
                .set_variable_assembler(result, vfalse.base);
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        V::from_op_index(
            rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                AssemblerData,
                VariableReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                >
            )
            .get_variable(result),
        )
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
        &self,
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
                    0,
                >(self, cond, vtrue, vfalse, rep, hint, SelectOpImplementation::ForceCMove),
            );
        }
        let result = rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
            AssemblerData,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
        )
        .new_loop_invariant_variable(rep.base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            if rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new(cond, BranchHint::None), state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
                )
                .set_variable_assembler(result, vtrue.base);
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
                )
                .set_variable_assembler(result, vfalse.base);
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        V::from_op_index(
            rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
            )
            .get_variable(result),
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>> as ReduceSelect_3: reduce_select(&self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = Self::reduce_select);
rt::forward!(SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>> as ReduceSelect_3: reduce_select(&self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = Self::reduce_select);
