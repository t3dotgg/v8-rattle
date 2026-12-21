// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/select-lowering-reducer.h

use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceSelectLoweringReducer, ConditionWithHint,
    ControlFlowHelperIfStateSelectLoweringReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{Any, V, Word32};
use crate::src::compiler::turboshaft::operations::{SelectOpImplementation, SupportedOperations};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, RegisterRepresentationEnum};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerSelectLoweringReducer;
use rt::{Place as _, Ptr, Text as _};

impl SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>> {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceSelectLoweringReducer>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) { EmitProjectionReducer::<AssemblerOpInterfaceSelectLoweringReducer>::destroy(self); }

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
                UniformReducerAdapter::<AssemblerOpInterfaceSelectLoweringReducer>::reduce_select_3::<
                    V<Word32>,
                    V<Any>,
                    0,
                >(self, cond, vtrue, vfalse, rep, hint, SelectOpImplementation::ForceCMove),
            );
        }
        let result = rt::base_after!(
            self.asm::<AssemblerSelectLoweringReducer>(),
            AssemblerData,
            VariableReducer<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>
        )
        .new_loop_invariant_variable(rep.base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateSelectLoweringReducer);
            if rt::base_after!(
                self.asm::<AssemblerSelectLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceSelectLoweringReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new(cond, BranchHint::None), state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerSelectLoweringReducer>(),
                    AssemblerData,
                    VariableReducer<
                        SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
                    >
                )
                .set_variable_assembler_select_lowering_reducer(result, vtrue.base);
                rt::base_after!(
                    self.asm::<AssemblerSelectLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceSelectLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm::<AssemblerSelectLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceSelectLoweringReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerSelectLoweringReducer>(),
                    AssemblerData,
                    VariableReducer<
                        SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
                    >
                )
                .set_variable_assembler_select_lowering_reducer(result, vfalse.base);
                rt::base_after!(
                    self.asm::<AssemblerSelectLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceSelectLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerSelectLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceSelectLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        V::from_op_index(
            rt::base_after!(
                self.asm::<AssemblerSelectLoweringReducer>(),
                AssemblerData,
                VariableReducer<
                    SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
                >
            )
            .get_variable(result),
        )
    }
}
