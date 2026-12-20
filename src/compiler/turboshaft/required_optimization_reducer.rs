// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::template_meta_programming::list::{
    List1, List1GraphVisitor, List1MachineLoweringReducer, List1ReducerBase, List1RequiredOptimizationReducer,
    List1WasmJSLoweringReducer, List1_2,
};
use crate::src::base::vector::ConstVector;
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer, AssemblerData,
    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerGraphVisitor, AssemblerGraphVisitor_2,
    AssemblerIfElseCascadeToSwitchReducer, AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer, AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer, AssemblerOpInterface,
    AssemblerOpInterfaceAssertTypesReducer, AssemblerOpInterfaceBlockInstrumentationReducer,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, AssemblerOpInterfaceGraphVisitorGraphVisitor,
    AssemblerOpInterfaceGraphVisitorReschedulingReducer, AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceLoopOptimizationReducer, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
    AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
    AssemblerOpInterfaceTypedOptimizationsReducer, AssemblerOpInterfaceWasmInJSInliningReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer, AssemblerOpInterfaceWasmRevecReducer,
    AssemblerOpInterfaceWasmShuffleReducer, AssemblerSimplifiedOptimizationReducer,
    AssemblerTurbolevEarlyLoweringReducer, AssemblerTypedOptimizationsReducer, AssemblerWasmInJSInliningReducer,
    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmRevecReducer, AssemblerWasmShuffleReducer, CurrentBlock, CurrentOperationOrigin,
    EmitProjectionReducer, FinalizeBlock, GraphEmitter, InputGraph, OutputGraph, ReducePhi, ReduceWith2Args,
    ReducerBase, StackBottom, WrapInTupleIfNeeded,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer, Construct, Destroy, PhaseZone,
};
use crate::src::compiler::turboshaft::copying_phase::ReduceRttCanon;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::Get;
use crate::src::compiler::turboshaft::explicit_truncation_reducer::ExplicitTruncationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopStackCheckElisionReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ConstantOp, ConstantOpKind, ConstantOpStorage, OPERATION_T_OPCODE, Opcode, Operation, OperationT, PhiOp, RttCanonOp,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::turbolev_graph_builder::BlockOriginTrackingReducer;
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer;
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceConstantContinuation, ReduceConstantContinuation_2, ReduceOperationWith2Args, ReducePhiContinuation,
    ReducePhiContinuation_2, ReduceRttCanonContinuation, ReduceRttCanonContinuation_2, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{Asm, ValueNumberingReducer};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::wasm::value_type::ModuleTypeIndex;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, AssemblerOpInterfaceDuplicationOptimizationReducer,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, AssemblerOpInterfaceLoopPeelingReducerGraphVisitor,
    AssemblerOpInterfaceMachineLoweringReducer, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
    AssemblerOpInterfaceSelectLoweringReducer, AssemblerOpInterfaceStoreStoreEliminationReducer,
    AssemblerOpInterfaceValueNumberingReducer, AssemblerOpInterfaceVariableReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerDuplicationOptimizationReducer, AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerLateLoadEliminationReducer, AssemblerLoadStoreSimplificationReducer, AssemblerLoopPeelingReducer,
    AssemblerMachineLoweringReducer, AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer,
    AssemblerStoreStoreEliminationReducer, AssemblerValueNumberingReducer, AssemblerVariableReducer,
    AssemblerWasmLoadEliminationReducer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;

/// The RequiredOptimizationReducer performs reductions that might be needed for
/// correctness, because instruction selection or other reducers rely on it. In
/// particular, we have the following dependencies:
///   - VariableReducer can introduce phi nodes for call target constants, which
///     have to be reduced in order for instruction selection to detect the call
///     target. So we have to run RequiredOptimizationReducer at least once after
///     every occurence of VariableReducer.
///   - Loop peeling/unrolling can introduce phi nodes for RttCanons, which have
///     to be reduced to aid `WasmGCTypedOptimizationReducer` resolve type
///     indices corresponding to RttCanons.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer<Next> {
    pub base: Next,
}

impl<Next: Copy> RequiredOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
    ) where
        Next: Construct<V, W, Y, Z, T2, T2_2, (), (), (), ()>,
    {
        <Next as Construct<V, W, Y, Z, T2, T2_2, (), (), (), ()>>::construct(this as *mut Next);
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

    #[inline]
    pub unsafe fn reduce_phi_op_index<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex
    where
        T: Get,
        ReduceRttCanonContinuation<U>:
            ReduceWith2Args<index::V<FixedArray>, ModuleTypeIndex, OpIndex, V, W, X, Y, (), ()>,
        ReducePhiContinuation<U>:
            ReduceWith2Args<ConstVector<OpIndex>, RegisterRepresentation, OpIndex, V, W, Y, (), (), ()>,
        ReduceConstantContinuation<U>:
            ReduceWith2Args<ConstantOpKind, ConstantOpStorage, OpIndex, V, T2, (), (), (), ()>,
    {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(<T as Get>::get(
                Self::asm::<T>(this),
                first,
            ));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        <T as Get>::get(Self::asm::<T>(this), *input),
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
                return UniformReducerAdapter::<U>::reduce_constant_2::<ConstantOpStorage, Z, T2, V>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                <T as Get>::get(Self::asm::<T>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        <T as Get>::get(Self::asm::<T>(this), *input),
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
                return UniformReducerAdapter::<U>::reduce_rtt_canon_2::<index::V<FixedArray>, V, W, X, Y>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<U>::reduce_phi_op_index::<V, W, Y>(this as *mut UniformReducerAdapter<U>, inputs, rep)
    }

    #[inline]
    pub unsafe fn reduce_phi<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
    >(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex
    where
        T: Get,
        V: ReduceOperationWith2Args<
                index::V<FixedArray>,
                ModuleTypeIndex,
                { Opcode::RttCanon as u8 },
                ReduceRttCanonContinuation<U>,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
                T2_4,
                (),
                (),
            > + ReduceOperationWith2Args<
                ConstantOpKind,
                ConstantOpStorage,
                { Opcode::Constant as u8 },
                ReduceConstantContinuation<U>,
                Y,
                T2_10,
                T2_3,
                (),
                (),
                (),
                (),
                (),
                (),
            >,
        X: ReduceOperationWith2Args<
                ConstVector<OpIndex>,
                RegisterRepresentation,
                { Opcode::Phi as u8 },
                ReducePhiContinuation<W>,
                T2_5,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                (),
                (),
                (),
                (),
            >,
    {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(<T as Get>::get(
                Self::asm::<T>(this),
                first,
            ));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        <T as Get>::get(Self::asm::<T>(this), *input),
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
                return UniformReducerAdapter::<U>::reduce_constant::<ConstantOpStorage, V, Y, T2_10, T2_3>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                <T as Get>::get(Self::asm::<T>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        <T as Get>::get(Self::asm::<T>(this), *input),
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
                return UniformReducerAdapter::<U>::reduce_rtt_canon::<
                    index::V<FixedArray>,
                    V,
                    Y,
                    Z,
                    T2,
                    T2_2,
                    T2_3,
                    T2_4,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<W>::reduce_phi::<X, T2_5, T2_6, T2_7, T2_8, T2_9>(
            this as *mut UniformReducerAdapter<W>,
            inputs,
            rep,
        )
    }

    #[inline]
    pub unsafe fn reduce_phi_2<T: Copy, U: Copy>(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex
    where
        T: Get + OutputGraph,
        ReduceConstantContinuation_2<U>:
            ReduceWith2Args<ConstantOpKind, ConstantOpStorage, OpIndex, (), (), (), (), (), ()>,
        EmitProjectionReducer<U>:
            WrapInTupleIfNeeded<ConstantOp> + WrapInTupleIfNeeded<RttCanonOp> + WrapInTupleIfNeeded<PhiOp>,
        ReduceRttCanonContinuation_2<U>:
            ReduceWith2Args<V<FixedArray>, ModuleTypeIndex, OpIndex, (), (), (), (), (), ()>,
        ReducePhiContinuation_2<U>:
            ReduceWith2Args<ConstVector<OpIndex>, RegisterRepresentation, OpIndex, (), (), (), (), (), ()>,
    {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(<T as Get>::get(
                Self::asm::<T>(this),
                first,
            ));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        <T as Get>::get(Self::asm::<T>(this), *input),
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
                return UniformReducerAdapter::<U>::reduce_constant_3::<ConstantOpStorage, T>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                <T as Get>::get(Self::asm::<T>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        <T as Get>::get(Self::asm::<T>(this), *input),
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
                return UniformReducerAdapter::<U>::reduce_rtt_canon_3::<V<FixedArray>, T>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<U>::reduce_phi_2::<T>(this as *mut UniformReducerAdapter<U>, inputs, rep)
    }

    #[inline]
    pub unsafe fn reduce_phi_op_index_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex
    where
        T: Get + OutputGraph,
        WasmLoweringReducer<V>: ReduceRttCanon,
        ReducePhiContinuation<U>:
            ReduceWith2Args<ConstVector<OpIndex>, RegisterRepresentation, OpIndex, W, X, Y, (), (), ()>,
        EmitProjectionReducer<U>: WrapInTupleIfNeeded<PhiOp> + WrapInTupleIfNeeded<ConstantOp>,
        ReduceConstantContinuation<U>:
            ReduceWith2Args<ConstantOpKind, ConstantOpStorage, OpIndex, Y, (), (), (), (), ()>,
    {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(<T as Get>::get(
                Self::asm::<T>(this),
                first,
            ));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        <T as Get>::get(Self::asm::<T>(this), *input),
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
                return UniformReducerAdapter::<U>::reduce_constant::<_, EmitProjectionReducer<U>, T, ConstantOp, Y>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                <T as Get>::get(Self::asm::<T>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        <T as Get>::get(Self::asm::<T>(this), *input),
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
                return <WasmLoweringReducer<V> as ReduceRttCanon>::reduce_rtt_canon(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                )
                .base;
            }
        }
        UniformReducerAdapter::reduce_phi::<EmitProjectionReducer<U>, T, PhiOp, W, X, Y>(
            this as *mut UniformReducerAdapter<U>,
            inputs,
            rep,
        )
    }
}

pub type RequiredOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer = RequiredOptimizationReducer<
    LateEscapeAnalysisReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
        >,
    >,
>;

pub type RequiredOptimizationReducerBranchEliminationReducer = RequiredOptimizationReducer<
    MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

pub type RequiredOptimizationReducerMemoryOptimizationReducer = RequiredOptimizationReducer<
    MachineOptimizationReducer<
        MemoryOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
        >,
    >,
>;

pub type RequiredOptimizationReducerMachineOptimizationReducerSelectLoweringReducer = RequiredOptimizationReducer<
    SelectLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >,
    >,
>;

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    Construct<T, U, V, W, X, Y, Z, T2, T2_2, ()> for RequiredOptimizationReducer<Next>
where
    Next: Construct<V, W, Y, Z, T2, T2_2, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) {
        RequiredOptimizationReducer::<Next>::construct::<T, U, V, W, X, Y, Z, T2, T2_2>(this)
    }
}

impl<Next: Copy> Destroy for RequiredOptimizationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RequiredOptimizationReducer::<Next>::destroy(this) }
}

impl
    RequiredOptimizationReducer<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerTurbolevEarlyLoweringReducer::get(
                    Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerTurbolevEarlyLoweringReducer::get(
                            Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_constant::<_, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, ConstantOp, BlockOriginTrackingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerTurbolevEarlyLoweringReducer::get(
                    Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerTurbolevEarlyLoweringReducer::get(
                            Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_rtt_canon::<_, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, RttCanonOp, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, BlockOriginTrackingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        RequiredOptimizationReducer::reduce_phi::<
            AssemblerTurbolevEarlyLoweringReducer,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            RttCanonOp,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            BlockOriginTrackingReducer,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            AssemblerTurbolevEarlyLoweringReducer,
            PhiOp,
            AssemblerTurbolevEarlyLoweringReducer,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
            ConstantOp,
        >(
            this as *mut RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_variable_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(
                    Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(
                            Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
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
                return UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::reduce_constant::<
                    _,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    ConstantOp,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(
                    Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(
                            Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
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
                return WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_rtt_canon(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                )
                .base;
            }
        }
        RequiredOptimizationReducerMachineOptimizationReducerSelectLoweringReducer::reduce_phi_op_index_2::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            StringEscapeAnalysisReducer,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(this as *mut RequiredOptimizationReducerMachineOptimizationReducerSelectLoweringReducer, inputs, rep)
    }
}

rt::forward!(RequiredOptimizationReducer<AssertTypesReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index::<AssemblerAssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, (), ()>);
rt::forward!(RequiredOptimizationReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, StackCheckLoweringReducer<GrowableStacksReducer>, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor, (), (), AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>);
rt::forward!(RequiredOptimizationReducer<MaglevAssertTypesReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index::<AssemblerMaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, (), (), AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>);
rt::forward!(RequiredOptimizationReducer<TypedOptimizationsReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index::<AssemblerTypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), (), (), (), (), ()>);
rt::forward!(RequiredOptimizationReducer<WasmRevecReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index::<AssemblerWasmRevecReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>, AssemblerWasmRevecReducer, (), (), (), (), ()>);
rt::forward!(RequiredOptimizationReducer<BlockInstrumentationReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerBlockInstrumentationReducer, LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>, BlockInstrumentationReducer, LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>, BlockInstrumentationReducer, (), (), (), (), (), (), (), (), (), (), (), ()>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerGraphVisitor, AssemblerOpInterfaceGraphVisitorGraphVisitor, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>, AssemblerOpInterfaceGraphVisitorGraphVisitor, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>, AssemblerGraphVisitor, RttCanonOp, (), (), (), (), AssemblerGraphVisitor, PhiOp, (), (), (), ConstantOp>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerGraphVisitor_2, AssemblerOpInterfaceGraphVisitorReschedulingReducer, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>, AssemblerOpInterfaceGraphVisitorReschedulingReducer, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>, AssemblerGraphVisitor_2, RttCanonOp, (), (), (), (), AssemblerGraphVisitor_2, PhiOp, (), (), (), ConstantOp>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, RttCanonOp, (), (), (), (), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, PhiOp, (), (), (), ConstantOp>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerDataViewLoweringReducerVariableReducer, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, AssemblerDataViewLoweringReducerVariableReducer, RttCanonOp, (), (), (), (), AssemblerDataViewLoweringReducerVariableReducer, PhiOp, (), (), (), ConstantOp>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerTurbolevEarlyLoweringReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, RttCanonOp, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, BlockOriginTrackingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, AssemblerTurbolevEarlyLoweringReducer, PhiOp, AssemblerTurbolevEarlyLoweringReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, ConstantOp>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerSimplifiedOptimizationReducer, SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), (), (), (), (), (), AssemblerSimplifiedOptimizationReducer, PhiOp, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ()>);
rt::forward!(RequiredOptimizationReducer<IfElseCascadeToSwitchReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerIfElseCascadeToSwitchReducer, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, AssemblerIfElseCascadeToSwitchReducer, RttCanonOp, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, AssemblerIfElseCascadeToSwitchReducer, PhiOp, AssemblerIfElseCascadeToSwitchReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ConstantOp>);

impl<T: Copy, U: Copy, V: Copy> ReducePhi<U, V>
    for RequiredOptimizationReducer<LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>>
where
    U: Get + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<RttCanonOp> + WrapInTupleIfNeeded<PhiOp> + WrapInTupleIfNeeded<ConstantOp>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        RequiredOptimizationReducer::<LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>>::reduce_phi::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            RttCanonOp,
            U,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            U,
            PhiOp,
            U,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            ConstantOp,
        >(this, inputs, rep)
    }
}

rt::forward!(RequiredOptimizationReducer<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, RttCanonOp, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, PhiOp, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ConstantOp>);
rt::forward!(RequiredOptimizationReducer<LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>, AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>, AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, RttCanonOp, (), (), (), (), AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, PhiOp, (), (), (), ConstantOp>);
rt::forward!(RequiredOptimizationReducer<LoopOptimizationReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerLoopOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>, AssemblerLoopOptimizationReducer, RttCanonOp, AssemblerLoopOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>, AssemblerLoopOptimizationReducer, PhiOp, AssemblerLoopOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, ConstantOp>);
rt::forward!(RequiredOptimizationReducer<LoopPeelingReducerStackBottom> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerLoopPeelingReducerMachineOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, AssemblerLoopPeelingReducerMachineOptimizationReducer, RttCanonOp, AssemblerLoopPeelingReducerMachineOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>, AssemblerLoopPeelingReducerMachineOptimizationReducer, PhiOp, AssemblerLoopPeelingReducerMachineOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, ConstantOp>);

impl<T: Copy, U: Copy, V: Copy> ReducePhi<U, V> for RequiredOptimizationReducer<LoopStackCheckElisionReducer<T>>
where
    U: Get + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<RttCanonOp> + WrapInTupleIfNeeded<PhiOp> + WrapInTupleIfNeeded<ConstantOp>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        RequiredOptimizationReducer::<LoopStackCheckElisionReducer<T>>::reduce_phi::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            RttCanonOp,
            U,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            U,
            PhiOp,
            U,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            ConstantOp,
        >(this, inputs, rep)
    }
}

rt::forward!(RequiredOptimizationReducerBranchEliminationReducer as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerMachineOptimizationReducerBranchEliminationReducer, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, RttCanonOp, AssemblerMachineOptimizationReducerBranchEliminationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, PhiOp, AssemblerMachineOptimizationReducerBranchEliminationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ConstantOp>);
rt::forward!(RequiredOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerMachineOptimizationReducerValueNumberingReducer, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>, AssemblerMachineOptimizationReducerValueNumberingReducer, RttCanonOp, AssemblerMachineOptimizationReducerValueNumberingReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>, AssemblerMachineOptimizationReducerValueNumberingReducer, PhiOp, AssemblerMachineOptimizationReducerValueNumberingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, ConstantOp>);
rt::forward!(RequiredOptimizationReducerMemoryOptimizationReducer as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, RttCanonOp, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, PhiOp, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ConstantOp>);
rt::forward!(RequiredOptimizationReducer<WasmInJSInliningReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerWasmInJSInliningReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, RttCanonOp, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, WasmInJSInliningReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, AssemblerWasmInJSInliningReducer, PhiOp, AssemblerWasmInJSInliningReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer, ConstantOp>);
rt::forward!(RequiredOptimizationReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, RttCanonOp, (), (), (), (), AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, PhiOp, (), (), (), ConstantOp>);
rt::forward!(RequiredOptimizationReducer<WasmShuffleReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerWasmShuffleReducer, AssemblerOpInterfaceWasmShuffleReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmShuffleReducer>, AssemblerOpInterfaceWasmShuffleReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmShuffleReducer>, AssemblerWasmShuffleReducer, RttCanonOp, (), (), (), (), AssemblerWasmShuffleReducer, PhiOp, (), (), (), ConstantOp>);

impl<T: Copy, U: Copy, V: Copy> ReducePhi<U, V> for RequiredOptimizationReducer<BranchEliminationReducer<T>>
where
    U: Get + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>:
        WrapInTupleIfNeeded<ConstantOp> + WrapInTupleIfNeeded<RttCanonOp> + WrapInTupleIfNeeded<PhiOp>,
{
    #[inline(always)]
    unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        RequiredOptimizationReducer::<BranchEliminationReducer<T>>::reduce_phi_2::<
            U,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>,
        >(this, inputs, rep)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerDuplicationOptimizationReducer, AssemblerOpInterfaceDuplicationOptimizationReducer>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerVariableReducer, AssemblerOpInterfaceVariableReducer>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerValueNumberingReducer, ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor, AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerLateLoadEliminationReducer, AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerLoadStoreSimplificationReducer, AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<LoopPeelingReducerAssembler> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerLoopPeelingReducer, AssemblerOpInterfaceLoopPeelingReducerGraphVisitor>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerMachineLoweringReducer, AssemblerOpInterfaceMachineLoweringReducer>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerMachineOptimizationReducer, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerSelectLoweringReducer, AssemblerOpInterfaceSelectLoweringReducer>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerStoreStoreEliminationReducer, AssemblerOpInterfaceStoreStoreEliminationReducer>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_2::<AssemblerWasmLoadEliminationReducer, AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_assembler);
rt::forward!(RequiredOptimizationReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_stack_bottom);
rt::forward!(RequiredOptimizationReducerMachineOptimizationReducerSelectLoweringReducer as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index_2::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, StringEscapeAnalysisReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);
rt::forward!(RequiredOptimizationReducer<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index_2::<AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_variable_reducer);
