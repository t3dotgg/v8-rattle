// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::Vector;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, AssemblerOpInterfaceDuplicationOptimizationReducer,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
    AssemblerOpInterfaceMachineLoweringReducer, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
    AssemblerOpInterfaceSelectLoweringReducer, AssemblerOpInterfaceStoreStoreEliminationReducer,
    AssemblerOpInterfaceValueNumberingReducer, AssemblerOpInterfaceVariableReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{ConstantOp, OPERATION_T_OPCODE, OperationT, RttCanonOp};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerDeadCodeEliminationReducer, AssemblerDuplicationOptimizationReducer,
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor, AssemblerLateLoadEliminationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoopPeelingReducer, AssemblerMachineLoweringReducer,
    AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer, AssemblerStoreStoreEliminationReducer,
    AssemblerValueNumberingReducer, AssemblerVariableReducer, AssemblerWasmLoadEliminationReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
use rt::{Place as _, Ptr, Text as _};

impl
    RequiredOptimizationReducer<
        DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        DuplicationOptimizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerDuplicationOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerDuplicationOptimizationReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerDuplicationOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceDuplicationOptimizationReducer>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerDuplicationOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerDuplicationOptimizationReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerDuplicationOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceDuplicationOptimizationReducer>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceDuplicationOptimizationReducer>::reduce_phi_2(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        InstructionSelectionNormalizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        InstructionSelectionNormalizationReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>::reduce_phi_2(
            self, inputs, rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        LateLoadEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerLateLoadEliminationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLateLoadEliminationReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerLateLoadEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLateLoadEliminationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLateLoadEliminationReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerLateLoadEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>::reduce_phi_2(
            self, inputs, rep,
        )
    }
}

impl RequiredOptimizationReducer<LoopPeelingReducerAssembler> {
    #[inline]
    pub unsafe fn construct(&self) { LoopPeelingReducerAssembler::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingReducerAssembler::destroy(self); }

    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerLoopPeelingReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLoopPeelingReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerLoopPeelingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceLoopPeelingReducerGraphVisitor>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLoopPeelingReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLoopPeelingReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerLoopPeelingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceLoopPeelingReducerGraphVisitor>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceLoopPeelingReducerGraphVisitor>::reduce_phi_2(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<
        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        MachineLoweringReducer::<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        MachineLoweringReducer::<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerMachineLoweringReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerMachineLoweringReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerMachineLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceMachineLoweringReducer>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerMachineLoweringReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerMachineLoweringReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerMachineLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceMachineLoweringReducer>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceMachineLoweringReducer>::reduce_phi_2(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<
        StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        StoreStoreEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        StoreStoreEliminationReducer::<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerStoreStoreEliminationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerStoreStoreEliminationReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerStoreStoreEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceStoreStoreEliminationReducer>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerStoreStoreEliminationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerStoreStoreEliminationReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerStoreStoreEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceStoreStoreEliminationReducer>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceStoreStoreEliminationReducer>::reduce_phi_2(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<
        BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerBranchEliminationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerBranchEliminationReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerBranchEliminationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerBranchEliminationReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>::reduce_phi_2(
            self, inputs, rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_phi_2(
            self, inputs, rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerDeadCodeEliminationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerDeadCodeEliminationReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                    >
                )
                .reduce_constant_constant_op_storage(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerDeadCodeEliminationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerDeadCodeEliminationReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
                    >
                )
                .reduce_rtt_canon_4(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>::reduce_phi_dead_code_elimination_reducer(self, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>> {
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerVariableReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerVariableReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerVariableReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceVariableReducer>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerVariableReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerVariableReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerVariableReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceVariableReducer>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceVariableReducer>::reduce_phi_2(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>
{
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerValueNumberingReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerValueNumberingReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerValueNumberingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerValueNumberingReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerValueNumberingReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerValueNumberingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>::reduce_phi_2(
            self, inputs, rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerLoadStoreSimplificationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLoadStoreSimplificationReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerLoadStoreSimplificationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLoadStoreSimplificationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLoadStoreSimplificationReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerLoadStoreSimplificationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::reduce_phi_2(
            self, inputs, rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerMachineOptimizationReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerMachineOptimizationReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_phi_2(
            self, inputs, rep,
        )
    }
}

impl
    RequiredOptimizationReducer<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>
{
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerSelectLoweringReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerSelectLoweringReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerSelectLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceSelectLoweringReducer>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerSelectLoweringReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerSelectLoweringReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerSelectLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceSelectLoweringReducer>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceSelectLoweringReducer>::reduce_phi_2(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<
        WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>,
    >
{
    #[inline]
    pub unsafe fn reduce_phi(&self, inputs: Vector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        // DCHECK_GT(inputs.size(), 0);
        let first = *inputs.front();
        let mut same_inputs = true;
        let range = inputs.sub_vector_from(1);
        for input in rt::each(range.begin(), range.end()) {
            if (*input).ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = self
                .asm::<AssemblerWasmLoadEliminationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerWasmLoadEliminationReducer>()
                        .get(*input)
                        .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
                    if !(!maybe_constant.is_null() && (*maybe_constant).eq(first_constant)) {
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
                return rt::base_after!(
                    self.asm::<AssemblerWasmLoadEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>
                )
                .reduce_constant_4(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerWasmLoadEliminationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerWasmLoadEliminationReducer>()
                        .get(*input)
                        .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
                    if !(!maybe_rtt.is_null()
                        && maybe_rtt.rtts().eq(first_rtt.rtts().base)
                        && maybe_rtt.type_index.eq(first_rtt.type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same rtt_canon, then we re-emit this
                // rtt_canon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an rtt_canon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return rt::base_after!(
                    self.asm::<AssemblerWasmLoadEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>
                )
                .reduce_rtt_canon_5(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>::reduce_phi_2(
            self, inputs, rep,
        )
    }
}
