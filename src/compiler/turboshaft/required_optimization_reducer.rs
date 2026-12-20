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
use crate::src::compiler::turboshaft::{assembler, index};
use crate::src::compiler::turboshaft::assembler::{
    Asm_2, AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer, AssemblerData,
    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerGraphVisitor, AssemblerGraphVisitor_2,
    AssemblerIfElseCascadeToSwitchReducer, AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer, AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer, AssemblerOpInterface,
    AssemblerOpInterfaceAssertTypesReducer, AssemblerOpInterfaceBlockInstrumentationReducer,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceGraphVisitorGraphVisitor, AssemblerOpInterfaceGraphVisitorReschedulingReducer,
    AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceLoopOptimizationReducer, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer, AssemblerOpInterfaceMaglevAssertTypesReducer,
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
    EmitProjectionReducer, FinalizeBlock, GraphEmitter, InputGraph, OutputGraph, ReducePhi, ReducerBase, StackBottom,
    WrapInTupleIfNeeded, WrapInTupleIfNeeded_2,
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
    ConstantOp, ConstantOpStorage, OPERATION_T_OPCODE, Operation, OperationT, PhiOp, RttCanonOp,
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
    ReduceConstantContinuation, ReduceConstantContinuation_2, ReduceOperationWith2Args,
    ReduceOperationWith2ArgsFixedArray, ReduceOperationWith2ArgsFixedArray_2, ReduceOperationWith2ArgsOpIndexVector,
    ReduceOperationWith2ArgsOpIndexVector_2, ReduceOperationWith2Args_2, ReducePhiContinuation,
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
    >(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex
    where
        T: Get,
        V: ReduceOperationWith2ArgsFixedArray<index::V<FixedArray>, ReduceRttCanonContinuation<U>, W, X, Y, Z, (), ()>
            + ReduceOperationWith2Args<ConstantOpStorage, ReduceConstantContinuation<U>, Z, W>,
        T2_2: ReduceOperationWith2ArgsOpIndexVector<ReducePhiContinuation<T2>, T2_3, T2_4, T2_5>,
    {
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
                return UniformReducerAdapter::<U>::reduce_constant::<ConstantOpStorage, V, Z, W>(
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
                return UniformReducerAdapter::<U>::reduce_rtt_canon::<index::V<FixedArray>, V, W, X, Y, Y, Z, (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<T2>::reduce_phi::<T2_2, T2_3, T2_4, T2_5>(
            this as *mut UniformReducerAdapter<T2>,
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
        T: Get,
        EmitProjectionReducer<U>: ReduceOperationWith2Args_2<ConstantOpStorage, ReduceConstantContinuation_2<U>>
            + ReduceOperationWith2ArgsFixedArray_2<V<FixedArray>, ReduceRttCanonContinuation_2<U>>
            + ReduceOperationWith2ArgsOpIndexVector_2<ReducePhiContinuation_2<U>>,
    {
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
                return UniformReducerAdapter::<U>::reduce_constant_2::<ConstantOpStorage>(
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
                return UniformReducerAdapter::<U>::reduce_rtt_canon_3::<V<FixedArray>>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<U>::reduce_phi_2(this as *mut UniformReducerAdapter<U>, inputs, rep)
    }

    #[inline]
    pub unsafe fn reduce_phi_op_index<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex
    where
        T: Get,
        EmitProjectionReducer<V>: ReduceOperationWith2ArgsFixedArray<index::V<FixedArray>, ReduceRttCanonContinuation<V>, W, X, Y, X, (), ()>
            + ReduceOperationWith2ArgsOpIndexVector<ReducePhiContinuation<V>, W, Y, X>
            + ReduceOperationWith2Args<ConstantOpStorage, ReduceConstantContinuation<V>, X, W>,
    {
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
                return UniformReducerAdapter::<U>::reduce_constant_constant_op_kind::<ConstantOpStorage, V, X, W>(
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
                return UniformReducerAdapter::<U>::reduce_rtt_canon_2::<
                    index::V<FixedArray>,
                    V,
                    EmitProjectionReducer<V>,
                    W,
                    X,
                    Y,
                    Y,
                    X,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<U>::reduce_phi_op_index::<V, W, Y, X>(
            this as *mut UniformReducerAdapter<U>,
            inputs,
            rep,
        )
    }

    #[inline]
    pub unsafe fn reduce_phi_op_index_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex
    where
        T: Get,
        WasmLoweringReducer<V>: ReduceRttCanon,
        EmitProjectionReducer<U>: ReduceOperationWith2ArgsOpIndexVector<ReducePhiContinuation<U>, W, X, Y>
            + ReduceOperationWith2Args<ConstantOpStorage, ReduceConstantContinuation<U>, Y, W>,
    {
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
                return UniformReducerAdapter::<U>::reduce_constant::<ConstantOpStorage, EmitProjectionReducer<U>, Y, W>(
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
        UniformReducerAdapter::<U>::reduce_phi::<EmitProjectionReducer<U>, W, X, Y>(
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

impl RequiredOptimizationReducer<AssertTypesReducer> {
    #[inline]
    pub unsafe fn reduce_phi_graph_emitter(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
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
                AssemblerAssertTypesReducer::get(Self::asm::<AssemblerAssertTypesReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerAssertTypesReducer::get(Self::asm::<AssemblerAssertTypesReducer>(this), *input),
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
                    EmitProjectionReducer<
                        ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                    >,
                >::reduce_constant_assert_types_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerAssertTypesReducer>(this)),
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerAssertTypesReducer::get(Self::asm::<AssemblerAssertTypesReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerAssertTypesReducer::get(Self::asm::<AssemblerAssertTypesReducer>(this), *input),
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
                return UniformReducerAdapter::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                    >,
                >::reduce_rtt_canon_2::<
                    V<FixedArray>,
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                    >,
                    AssemblerAssertTypesReducer,
                    UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                    TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                    TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                    TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                    GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                    AssemblerAssertTypesReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerAssertTypesReducer>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::reduce_phi_op_index::<
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            AssemblerAssertTypesReducer,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            (),
        >(
            this as *mut UniformReducerAdapter<
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
            >,
            inputs,
            rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom_value_numbering_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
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
                return UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_constant::<ConstantOpStorage, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, BlockOriginTrackingReducer, AssemblerTurbolevEarlyLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), (*first_constant).kind, (*first_constant).storage);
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
                return UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_rtt_canon::<V<FixedArray>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        RequiredOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >::reduce_phi::<
            AssemblerTurbolevEarlyLoweringReducer,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            this as *mut RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<TypedOptimizationsReducer> {
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom_emit_projection_reducer(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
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
                AssemblerTypedOptimizationsReducer::get(Self::asm::<AssemblerTypedOptimizationsReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerTypedOptimizationsReducer::get(
                            Self::asm::<AssemblerTypedOptimizationsReducer>(this),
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
                    TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                >::reduce_constant_typed_optimizations_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTypedOptimizationsReducer>(this)),
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerTypedOptimizationsReducer::get(Self::asm::<AssemblerTypedOptimizationsReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerTypedOptimizationsReducer::get(
                            Self::asm::<AssemblerTypedOptimizationsReducer>(this),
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
                return UniformReducerAdapter::<
                    TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                >::reduce_rtt_canon_2::<
                    V<FixedArray>,
                    EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                    UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    AssemblerTypedOptimizationsReducer,
                    (),
                    EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTypedOptimizationsReducer>(this)),
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_phi_typed_optimizations_reducer(
            this as *mut UniformReducerAdapter<
                TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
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
                    ConstantOpStorage,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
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

rt::forward!(RequiredOptimizationReducer<AssertTypesReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = RequiredOptimizationReducer::<AssertTypesReducer>::reduce_phi_graph_emitter);
rt::forward!(RequiredOptimizationReducer<BlockInstrumentationReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerBlockInstrumentationReducer, LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>, BlockInstrumentationReducer, (), (), (), (), LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>, BlockInstrumentationReducer, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerGraphVisitor, AssemblerOpInterfaceGraphVisitorGraphVisitor, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>, (), (), (), (), AssemblerOpInterfaceGraphVisitorGraphVisitor, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerGraphVisitor_2, AssemblerOpInterfaceGraphVisitorReschedulingReducer, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>, (), (), (), (), AssemblerOpInterfaceGraphVisitorReschedulingReducer, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), (), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerDataViewLoweringReducerVariableReducer, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), (), (), (), AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerTurbolevEarlyLoweringReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>);
rt::forward!(RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerSimplifiedOptimizationReducer, SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, (), (), (), (), ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>);
rt::forward!(RequiredOptimizationReducer<IfElseCascadeToSwitchReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerIfElseCascadeToSwitchReducer, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, AssemblerIfElseCascadeToSwitchReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>);

impl<T: Copy, U: Copy, V: Copy> ReducePhi<U, V>
    for RequiredOptimizationReducer<LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>>
where
    U: Get + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U>
            + WrapInTupleIfNeeded<RttCanonOp>
            + WrapInTupleIfNeeded<PhiOp>
            + WrapInTupleIfNeeded<ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        RequiredOptimizationReducer::<LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>>::reduce_phi::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, inputs, rep)
    }
}

rt::forward!(RequiredOptimizationReducer<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>);
rt::forward!(RequiredOptimizationReducer<LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>, (), (), (), (), AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<LoopOptimizationReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerLoopOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>, AssemblerLoopOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>, AssemblerLoopOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>);
rt::forward!(RequiredOptimizationReducer<LoopPeelingReducerStackBottom> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerLoopPeelingReducerMachineOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, AssemblerLoopPeelingReducerMachineOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, AssemblerLoopPeelingReducerMachineOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>);

impl<T: Copy, U: Copy, V: Copy> ReducePhi<U, V> for RequiredOptimizationReducer<LoopStackCheckElisionReducer<T>>
where
    U: Get + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U>
            + WrapInTupleIfNeeded<RttCanonOp>
            + WrapInTupleIfNeeded<PhiOp>
            + WrapInTupleIfNeeded<ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        RequiredOptimizationReducer::<LoopStackCheckElisionReducer<T>>::reduce_phi::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, inputs, rep)
    }
}

rt::forward!(RequiredOptimizationReducerBranchEliminationReducer as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerMachineOptimizationReducerBranchEliminationReducer, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>);
rt::forward!(RequiredOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerMachineOptimizationReducerValueNumberingReducer, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>, AssemblerMachineOptimizationReducerValueNumberingReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>, AssemblerMachineOptimizationReducerValueNumberingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>);
rt::forward!(RequiredOptimizationReducerMemoryOptimizationReducer as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>);
rt::forward!(RequiredOptimizationReducer<WasmInJSInliningReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerWasmInJSInliningReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer>);
rt::forward!(RequiredOptimizationReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>, (), (), (), (), AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<WasmShuffleReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi::<AssemblerWasmShuffleReducer, AssemblerOpInterfaceWasmShuffleReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmShuffleReducer>, (), (), (), (), AssemblerOpInterfaceWasmShuffleReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmShuffleReducer>, (), (), ()>);

impl<T: Copy, U: Copy, V: Copy> ReducePhi<U, V> for RequiredOptimizationReducer<BranchEliminationReducer<T>>
where
    U: Get + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>:
        Asm_2<U> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<RttCanonOp> + WrapInTupleIfNeeded_2<PhiOp>,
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
rt::forward!(RequiredOptimizationReducer<DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = RequiredOptimizationReducer::<DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>>::reduce_phi_assembler);
rt::forward!(RequiredOptimizationReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, StackCheckLoweringReducer<GrowableStacksReducer>, ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>>>);
rt::forward!(RequiredOptimizationReducer<MaglevAssertTypesReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index::<AssemblerMaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>, AssemblerMaglevAssertTypesReducer, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>>);
rt::forward!(RequiredOptimizationReducer<WasmRevecReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index::<AssemblerWasmRevecReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>, AssemblerOpInterfaceWasmRevecReducer, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = RequiredOptimizationReducer::<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>::reduce_phi_stack_bottom_value_numbering_reducer);
rt::forward!(RequiredOptimizationReducerMachineOptimizationReducerSelectLoweringReducer as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index_2::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, StringEscapeAnalysisReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);
rt::forward!(RequiredOptimizationReducer<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = Self::reduce_phi_op_index_2::<AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>, (), (), ()>);
rt::forward!(RequiredOptimizationReducer<TypedOptimizationsReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = RequiredOptimizationReducer::<TypedOptimizationsReducer>::reduce_phi_stack_bottom_emit_projection_reducer);
rt::forward!(RequiredOptimizationReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = RequiredOptimizationReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::reduce_phi_variable_reducer);
