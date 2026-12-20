// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::ConstVector;
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer, EmitProjectionReducerBranchEliminationReducerGraphVisitor,
    EmitProjectionReducerDeadCodeEliminationReducer, EmitProjectionReducerDuplicationOptimizationReducer,
    EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
    EmitProjectionReducerLateLoadEliminationReducer, EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor,
    EmitProjectionReducerMachineLoweringReducer, EmitProjectionReducerMachineOptimizationReducer,
    EmitProjectionReducerSelectLoweringReducer, EmitProjectionReducerStoreStoreEliminationReducer,
    EmitProjectionReducerVariableReducer, EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_2;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ConstantOp, ConstantOpStorage, OPERATION_T_OPCODE, Operation, OperationT, RttCanonOp,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::{
    RequiredOptimizationReducer,
    RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer,
};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapterBranchEliminationReducerGraphVisitor,
    UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
    UniformReducerAdapterDuplicationOptimizationReducer,
    UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor,
    UniformReducerAdapterLateLoadEliminationReducer, UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor,
    UniformReducerAdapterLoopPeelingReducer, UniformReducerAdapterMachineLoweringReducer,
    UniformReducerAdapterMachineOptimizationReducer, UniformReducerAdapterSelectLoweringReducer,
    UniformReducerAdapterStoreStoreEliminationReducer, UniformReducerAdapterVariableReducer,
    UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::objects::fixed_array::FixedArray;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerDeadCodeEliminationReducer, AssemblerDuplicationOptimizationReducer,
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor, AssemblerLateLoadEliminationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoopPeelingReducer, AssemblerMachineLoweringReducer,
    AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer, AssemblerStoreStoreEliminationReducer,
    AssemblerValueNumberingReducer, AssemblerVariableReducer, AssemblerWasmLoadEliminationReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;

impl RequiredOptimizationReducer<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerBranchEliminationReducer::get(Self::asm::<AssemblerBranchEliminationReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerBranchEliminationReducer::get(
                            Self::asm::<AssemblerBranchEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterBranchEliminationReducerGraphVisitor::reduce_constant_2::<ConstantOpStorage>(
                    &raw mut (*Self::asm::<AssemblerBranchEliminationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterBranchEliminationReducerGraphVisitor,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerBranchEliminationReducer::get(Self::asm::<AssemblerBranchEliminationReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerBranchEliminationReducer::get(
                            Self::asm::<AssemblerBranchEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterBranchEliminationReducerGraphVisitor::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerBranchEliminationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterBranchEliminationReducerGraphVisitor,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterBranchEliminationReducerGraphVisitor::reduce_phi_2(
            this as *mut UniformReducerAdapterBranchEliminationReducerGraphVisitor,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerBranchEliminationReducerMachineOptimizationReducer::get(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this), first));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerBranchEliminationReducerMachineOptimizationReducer::get(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this), *input));
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_constant_2::<ConstantOpStorage>(&raw mut (*Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerBranchEliminationReducerMachineOptimizationReducer::get(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this), first));
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerBranchEliminationReducerMachineOptimizationReducer::get(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this), *input));
                    if !(!maybe_rtt.is_null() && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base) && (*maybe_rtt).type_index.eq((*first_rtt).type_index)) {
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
                return UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_rtt_canon_3(&raw mut (*Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_phi_2(this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, inputs, rep)
    }
}

impl RequiredOptimizationReducer<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerDeadCodeEliminationReducer::get(Self::asm::<AssemblerDeadCodeEliminationReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerDeadCodeEliminationReducer::get(
                            Self::asm::<AssemblerDeadCodeEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_constant_constant_op_storage(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<EmitProjectionReducerDeadCodeEliminationReducer>, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerDeadCodeEliminationReducer::get(Self::asm::<AssemblerDeadCodeEliminationReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerDeadCodeEliminationReducer::get(
                            Self::asm::<AssemblerDeadCodeEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapter::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_rtt_canon_4::<
                    V<FixedArray>,
                >(
                    &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<EmitProjectionReducerDeadCodeEliminationReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<EmitProjectionReducerDeadCodeEliminationReducer>::reduce_phi_dead_code_elimination_reducer(this as *mut UniformReducerAdapter<EmitProjectionReducerDeadCodeEliminationReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerDuplicationOptimizationReducer::get(
                    Self::asm::<AssemblerDuplicationOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerDuplicationOptimizationReducer::get(
                            Self::asm::<AssemblerDuplicationOptimizationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterDuplicationOptimizationReducer::reduce_constant_2::<ConstantOpStorage>(
                    &raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterDuplicationOptimizationReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerDuplicationOptimizationReducer::get(
                    Self::asm::<AssemblerDuplicationOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerDuplicationOptimizationReducer::get(
                            Self::asm::<AssemblerDuplicationOptimizationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterDuplicationOptimizationReducer::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerDuplicationOptimizationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterDuplicationOptimizationReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterDuplicationOptimizationReducer::reduce_phi_2(
            this as *mut UniformReducerAdapterDuplicationOptimizationReducer,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducerVariableReducer> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerVariableReducer::get(Self::asm::<AssemblerVariableReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerVariableReducer::get(Self::asm::<AssemblerVariableReducer>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterVariableReducer::reduce_constant_2::<ConstantOpStorage>(
                    &raw mut (*Self::asm::<AssemblerVariableReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterVariableReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerVariableReducer::get(Self::asm::<AssemblerVariableReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerVariableReducer::get(Self::asm::<AssemblerVariableReducer>(this), *input),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterVariableReducer::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerVariableReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterVariableReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterVariableReducer::reduce_phi_2(
            this as *mut UniformReducerAdapterVariableReducer,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerValueNumberingReducer::get(Self::asm::<AssemblerValueNumberingReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerValueNumberingReducer::get(Self::asm::<AssemblerValueNumberingReducer>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducerValueNumberingReducer>::reduce_constant_2::<
                    ConstantOpStorage,
                >(
                    &raw mut (*Self::asm::<AssemblerValueNumberingReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerValueNumberingReducer>,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerValueNumberingReducer::get(Self::asm::<AssemblerValueNumberingReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerValueNumberingReducer::get(Self::asm::<AssemblerValueNumberingReducer>(this), *input),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapter::<ValueNumberingReducerValueNumberingReducer>::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerValueNumberingReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerValueNumberingReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerValueNumberingReducer>::reduce_phi_2(
            this as *mut UniformReducerAdapter<ValueNumberingReducerValueNumberingReducer>,
            inputs,
            rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerInstructionSelectionNormalizationReducerGraphVisitor::get(
                    Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerInstructionSelectionNormalizationReducerGraphVisitor::get(
                            Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor::reduce_constant_2::<
                    ConstantOpStorage,
                >(
                    &raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerInstructionSelectionNormalizationReducerGraphVisitor::get(
                    Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerInstructionSelectionNormalizationReducerGraphVisitor::get(
                            Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor::reduce_phi_2(
            this as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerGraphVisitor,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerLateLoadEliminationReducer::get(Self::asm::<AssemblerLateLoadEliminationReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerLateLoadEliminationReducer::get(
                            Self::asm::<AssemblerLateLoadEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterLateLoadEliminationReducer::reduce_constant_2::<ConstantOpStorage>(
                    &raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterLateLoadEliminationReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerLateLoadEliminationReducer::get(Self::asm::<AssemblerLateLoadEliminationReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerLateLoadEliminationReducer::get(
                            Self::asm::<AssemblerLateLoadEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterLateLoadEliminationReducer::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerLateLoadEliminationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterLateLoadEliminationReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterLateLoadEliminationReducer::reduce_phi_2(
            this as *mut UniformReducerAdapterLateLoadEliminationReducer,
            inputs,
            rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerLoadStoreSimplificationReducer::get(
                    Self::asm::<AssemblerLoadStoreSimplificationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerLoadStoreSimplificationReducer::get(
                            Self::asm::<AssemblerLoadStoreSimplificationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor::reduce_constant_2::<
                    ConstantOpStorage,
                >(
                    &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerLoadStoreSimplificationReducer::get(
                    Self::asm::<AssemblerLoadStoreSimplificationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerLoadStoreSimplificationReducer::get(
                            Self::asm::<AssemblerLoadStoreSimplificationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor::reduce_phi_2(
            this as *mut UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<LoopPeelingReducerAssembler> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerLoopPeelingReducer::get(Self::asm::<AssemblerLoopPeelingReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerLoopPeelingReducer::get(Self::asm::<AssemblerLoopPeelingReducer>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterLoopPeelingReducer::reduce_constant_2::<ConstantOpStorage>(
                    &raw mut (*Self::asm::<AssemblerLoopPeelingReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterLoopPeelingReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerLoopPeelingReducer::get(Self::asm::<AssemblerLoopPeelingReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerLoopPeelingReducer::get(Self::asm::<AssemblerLoopPeelingReducer>(this), *input),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterLoopPeelingReducer::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerLoopPeelingReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterLoopPeelingReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterLoopPeelingReducer::reduce_phi_2(
            this as *mut UniformReducerAdapterLoopPeelingReducer,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerMachineLoweringReducer::get(Self::asm::<AssemblerMachineLoweringReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerMachineLoweringReducer::get(
                            Self::asm::<AssemblerMachineLoweringReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterMachineLoweringReducer::reduce_constant_2::<ConstantOpStorage>(
                    &raw mut (*Self::asm::<AssemblerMachineLoweringReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterMachineLoweringReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerMachineLoweringReducer::get(Self::asm::<AssemblerMachineLoweringReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerMachineLoweringReducer::get(
                            Self::asm::<AssemblerMachineLoweringReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterMachineLoweringReducer::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerMachineLoweringReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterMachineLoweringReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterMachineLoweringReducer::reduce_phi_2(
            this as *mut UniformReducerAdapterMachineLoweringReducer,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerMachineOptimizationReducer::get(Self::asm::<AssemblerMachineOptimizationReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerMachineOptimizationReducer::get(
                            Self::asm::<AssemblerMachineOptimizationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterMachineOptimizationReducer::reduce_constant_2::<ConstantOpStorage>(
                    &raw mut (*Self::asm::<AssemblerMachineOptimizationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterMachineOptimizationReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerMachineOptimizationReducer::get(Self::asm::<AssemblerMachineOptimizationReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerMachineOptimizationReducer::get(
                            Self::asm::<AssemblerMachineOptimizationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterMachineOptimizationReducer::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerMachineOptimizationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterMachineOptimizationReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterMachineOptimizationReducer::reduce_phi_2(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerSelectLoweringReducer::get(Self::asm::<AssemblerSelectLoweringReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerSelectLoweringReducer::get(Self::asm::<AssemblerSelectLoweringReducer>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterSelectLoweringReducer::reduce_constant_2::<ConstantOpStorage>(
                    &raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterSelectLoweringReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerSelectLoweringReducer::get(Self::asm::<AssemblerSelectLoweringReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerSelectLoweringReducer::get(Self::asm::<AssemblerSelectLoweringReducer>(this), *input),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterSelectLoweringReducer::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerSelectLoweringReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterSelectLoweringReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterSelectLoweringReducer::reduce_phi_2(
            this as *mut UniformReducerAdapterSelectLoweringReducer,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerStoreStoreEliminationReducer::get(
                    Self::asm::<AssemblerStoreStoreEliminationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerStoreStoreEliminationReducer::get(
                            Self::asm::<AssemblerStoreStoreEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterStoreStoreEliminationReducer::reduce_constant_2::<ConstantOpStorage>(
                    &raw mut (*Self::asm::<AssemblerStoreStoreEliminationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterStoreStoreEliminationReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerStoreStoreEliminationReducer::get(
                    Self::asm::<AssemblerStoreStoreEliminationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerStoreStoreEliminationReducer::get(
                            Self::asm::<AssemblerStoreStoreEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterStoreStoreEliminationReducer::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerStoreStoreEliminationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterStoreStoreEliminationReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterStoreStoreEliminationReducer::reduce_phi_2(
            this as *mut UniformReducerAdapterStoreStoreEliminationReducer,
            inputs,
            rep,
        )
    }
}

impl
    RequiredOptimizationReducer<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>
{
    #[inline]
    pub unsafe fn reduce_phi_2(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerWasmLoadEliminationReducer::get(Self::asm::<AssemblerWasmLoadEliminationReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerWasmLoadEliminationReducer::get(
                            Self::asm::<AssemblerWasmLoadEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor::reduce_constant_2::<
                    ConstantOpStorage,
                >(
                    &raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerWasmLoadEliminationReducer::get(Self::asm::<AssemblerWasmLoadEliminationReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerWasmLoadEliminationReducer::get(
                            Self::asm::<AssemblerWasmLoadEliminationReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.eq((*first_rtt).type_index))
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
                return UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor::reduce_rtt_canon_3(
                    &raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor::reduce_phi_2(
            this as *mut UniformReducerAdapterWasmLoadEliminationReducerGraphVisitor,
            inputs,
            rep,
        )
    }
}
