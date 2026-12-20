// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::ConstVector;
use crate::src::compiler::turboshaft::{assembler, index};
use crate::src::compiler::turboshaft::assembler::{
    Assembler, AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer, AssemblerData,
    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerGraphVisitor, AssemblerGraphVisitor_2, AssemblerIfElseCascadeToSwitchReducer,
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer, AssemblerOpInterface,
    AssemblerSimplifiedOptimizationReducer, AssemblerTurbolevEarlyLoweringReducer, AssemblerTypedOptimizationsReducer,
    AssemblerWasmInJSInliningReducer, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmRevecReducer, AssemblerWasmShuffleReducer, Construct, Destroy, EmitProjectionReducer,
    EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
    EmitProjectionReducerDataViewLoweringReducerVariableReducer, EmitProjectionReducerGraphVisitorGraphVisitor,
    EmitProjectionReducerGraphVisitorReschedulingReducer,
    EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    EmitProjectionReducerTypedOptimizationsReducer,
    EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    EmitProjectionReducerWasmLoweringReducer, EmitProjectionReducerWasmRevecReducer,
    EmitProjectionReducerWasmShuffleReducer, GraphEmitterAssertTypesReducer, GraphEmitterIfElseCascadeToSwitchReducer,
    GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer,
    GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer, GraphEmitterLoopOptimizationReducer,
    GraphEmitterLoopPeelingReducerMachineOptimizationReducer,
    GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer,
    GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer,
    GraphEmitterMachineOptimizationReducerBranchEliminationReducer,
    GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer,
    GraphEmitterMachineOptimizationReducerValueNumberingReducer, GraphEmitterMaglevAssertTypesReducer,
    GraphEmitterSimplifiedOptimizationReducer, GraphEmitterTurbolevEarlyLoweringReducer,
    GraphEmitterWasmInJSInliningReducer, GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer,
    GraphEmitterWasmRevecReducer, ReduceConstant, ReduceRttCanon, ReducerBase,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::explicit_truncation_reducer::ExplicitTruncationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    LateEscapeAnalysisReducer, LateEscapeAnalysisReducerStackBottom,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationReducer, LateLoadEliminationReducerGraphEmitter,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{LoopStackCheckElisionReducer, LoopUnrollingReducer};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducerBranchEliminationReducer,
    MachineOptimizationReducerMemoryOptimizationReducer,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducerReducerBase;
use crate::src::compiler::turboshaft::operations::{
    ConstantOp, ConstantOpStorage, OPERATION_T_OPCODE, Operation, OperationT, RttCanonOp,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducerStackBottom;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::type_inference_reducer::{TypeInferenceReducer, TypeInferenceReducerAssembler};
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReducePhi, UniformReducerAdapter, UniformReducerAdapterAssemblerAssertTypesReducer,
    UniformReducerAdapterAssemblerBlockInstrumentationReducer,
    UniformReducerAdapterAssemblerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducer,
    UniformReducerAdapterAssertTypesReducer, UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer,
    UniformReducerAdapterDataViewLoweringReducerVariableReducer, UniformReducerAdapterGraphVisitorGraphVisitor,
    UniformReducerAdapterGraphVisitorReschedulingReducer,
    UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    UniformReducerAdapterWasmLoweringReducer, UniformReducerAdapterWasmShuffleReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer, ValueNumberingReducerIfElseCascadeToSwitchReducer,
    ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer,
    ValueNumberingReducerLateLoadEliminationReducer, ValueNumberingReducerLoopOptimizationReducer,
    ValueNumberingReducerLoopPeelingReducer,
    ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer,
    ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer,
    ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer,
    ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer,
    ValueNumberingReducerMaglevAssertTypesReducer, ValueNumberingReducerSimplifiedOptimizationReducer,
    ValueNumberingReducerTurbolevEarlyLoweringReducer, ValueNumberingReducerWasmInJSInliningReducer,
    ValueNumberingReducerWasmLoweringReducer,
};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer;
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer;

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
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self)
    where
        Next: Construct<V, W, X, (), (), ()>,
    {
        <Next as Construct<V, W, X, (), (), ()>>::construct(this as *mut Next);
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
    pub unsafe fn reduce_phi<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex
    where
        UniformReducerAdapter<T>: ReduceConstant<ConstantOpStorage, X, Y>
            + ReduceRttCanon<index::V<FixedArray>, Assembler<Next>, U, (), (), (), W>
            + ReducePhi<Assembler<Next>, V>,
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                Assembler::<Next>::get(Self::asm::<Assembler<Next>>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Assembler::<Next>::get(
                            Self::asm::<Assembler<Next>>(this),
                            *input,
                        ));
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
                return <UniformReducerAdapter<T> as ReduceConstant<ConstantOpStorage, X, Y>>::reduce_constant(
                    &raw mut (*Self::asm::<Assembler<Next>>(this)).base_reducer_stack as *mut UniformReducerAdapter<T>,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt =
                Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(Assembler::<Next>::get(
                    Self::asm::<Assembler<Next>>(this),
                    first,
                ));
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        Assembler::<Next>::get(Self::asm::<Assembler<Next>>(this), *input),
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
                return <UniformReducerAdapter<T> as ReduceRttCanon<
                    index::V<FixedArray>,
                    Assembler<Next>,
                    U,
                    (),
                    (),
                    (),
                    W,
                >>::reduce_rtt_canon(
                    &raw mut (*Self::asm::<Assembler<Next>>(this)).base_reducer_stack as *mut UniformReducerAdapter<T>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        <UniformReducerAdapter<T> as ReducePhi<Assembler<Next>, V>>::reduce_phi(
            this as *mut UniformReducerAdapter<T>,
            inputs,
            rep,
        )
    }
}

#[cfg(feature = "unittests")]
pub type RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer =
    RequiredOptimizationReducer<
        BranchEliminationReducer<
            MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>,
        >,
    >;

pub type RequiredOptimizationReducerEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer =
    RequiredOptimizationReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>;

pub type RequiredOptimizationReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer =
    RequiredOptimizationReducer<
        LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducerReducerBase>>,
    >;

pub type RequiredOptimizationReducerGraphEmitter = RequiredOptimizationReducer<
    LateLoadEliminationReducer<EmitProjectionReducer<ValueNumberingReducerLateLoadEliminationReducer>>,
>;

pub type RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer =
    RequiredOptimizationReducer<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
        >,
    >;

pub type RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer =
    RequiredOptimizationReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>,
        >,
    >;

pub type RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer =
    RequiredOptimizationReducer<
        RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>>,
    >;

pub type RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer =
    RequiredOptimizationReducer<
        WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>,
    >;

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Construct<T, U, V, W, X, ()>
    for RequiredOptimizationReducer<Next>
where
    Next: Construct<V, W, X, (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { RequiredOptimizationReducer::<Next>::construct::<T, U, V, W, X>(this) }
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
    pub unsafe fn reduce_phi_graph_emitter_reducer_base_assembler_op_interface_type_inference_reducer_value_numbering_reducer_emit_projection_reducer_assert_types_reducer(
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
                return UniformReducerAdapterAssemblerAssertTypesReducer::reduce_constant_constant_op_kind::<
                    ConstantOpStorage,
                    ValueNumberingReducer<TypeInferenceReducerAssembler>,
                >(
                    &raw mut (*Self::asm::<AssemblerAssertTypesReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterAssemblerAssertTypesReducer,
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
                return UniformReducerAdapterAssemblerAssertTypesReducer::reduce_rtt_canon_2::<
                    V<FixedArray>,
                    ValueNumberingReducer<TypeInferenceReducerAssembler>,
                    AssemblerAssertTypesReducer,
                    UniformReducerAdapterAssertTypesReducer,
                    TypeInferenceReducerAssembler,
                    AssemblerAssertTypesReducer,
                    GraphEmitterAssertTypesReducer,
                    TypeInferenceReducerAssembler,
                >(
                    &raw mut (*Self::asm::<AssemblerAssertTypesReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterAssemblerAssertTypesReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterAssemblerAssertTypesReducer::reduce_phi_op_index::<
            ValueNumberingReducer<TypeInferenceReducerAssembler>,
            AssemblerAssertTypesReducer,
            TypeInferenceReducerAssembler,
        >(this as *mut UniformReducerAdapterAssemblerAssertTypesReducer, inputs, rep)
    }
}

impl RequiredOptimizationReducer<BlockInstrumentationReducer> {
    #[inline]
    pub unsafe fn reduce_phi_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_load_store_simplification_reducer_block_instrumentation_reducer(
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
                AssemblerBlockInstrumentationReducer::get(
                    Self::asm::<AssemblerBlockInstrumentationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerBlockInstrumentationReducer::get(
                            Self::asm::<AssemblerBlockInstrumentationReducer>(this),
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
                return UniformReducerAdapterAssemblerBlockInstrumentationReducer::reduce_constant::<
                    ConstantOpStorage,
                    BlockInstrumentationReducer,
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterAssemblerBlockInstrumentationReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerBlockInstrumentationReducer::get(
                    Self::asm::<AssemblerBlockInstrumentationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerBlockInstrumentationReducer::get(
                            Self::asm::<AssemblerBlockInstrumentationReducer>(this),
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
                return UniformReducerAdapterAssemblerBlockInstrumentationReducer::reduce_rtt_canon::<
                    V<FixedArray>,
                    BlockInstrumentationReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterAssemblerBlockInstrumentationReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterAssemblerBlockInstrumentationReducer::reduce_phi::<BlockInstrumentationReducer, (), ()>(
            this as *mut UniformReducerAdapterAssemblerBlockInstrumentationReducer,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducerGraphVisitorGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(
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
                AssemblerGraphVisitor::get(Self::asm::<AssemblerGraphVisitor>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerGraphVisitor::get(Self::asm::<AssemblerGraphVisitor>(this), *input),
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
                return UniformReducerAdapterGraphVisitorGraphVisitor::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducerGraphVisitorGraphVisitor,
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerGraphVisitor>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterGraphVisitorGraphVisitor,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerGraphVisitor::get(Self::asm::<AssemblerGraphVisitor>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerGraphVisitor::get(Self::asm::<AssemblerGraphVisitor>(this), *input),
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
                return UniformReducerAdapterGraphVisitorGraphVisitor::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducerGraphVisitorGraphVisitor,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerGraphVisitor>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterGraphVisitorGraphVisitor,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterGraphVisitorGraphVisitor::reduce_phi::<EmitProjectionReducerGraphVisitorGraphVisitor, (), ()>(
            this as *mut UniformReducerAdapterGraphVisitorGraphVisitor,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducerGraphVisitorReschedulingReducer> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(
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
                AssemblerGraphVisitor_2::get(Self::asm::<AssemblerGraphVisitor_2>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerGraphVisitor_2::get(Self::asm::<AssemblerGraphVisitor_2>(this), *input),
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
                return UniformReducerAdapterGraphVisitorReschedulingReducer::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducerGraphVisitorReschedulingReducer,
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerGraphVisitor_2>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterGraphVisitorReschedulingReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerGraphVisitor_2::get(Self::asm::<AssemblerGraphVisitor_2>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerGraphVisitor_2::get(Self::asm::<AssemblerGraphVisitor_2>(this), *input),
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
                return UniformReducerAdapterGraphVisitorReschedulingReducer::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducerGraphVisitorReschedulingReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerGraphVisitor_2>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterGraphVisitorReschedulingReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterGraphVisitorReschedulingReducer::reduce_phi::<
            EmitProjectionReducerGraphVisitorReschedulingReducer,
            (),
            (),
        >(this as *mut UniformReducerAdapterGraphVisitorReschedulingReducer, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(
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
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::get(
                    Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::get(
                            Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this),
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
                return UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::get(
                    Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::get(
                            Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this),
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
                return UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer::reduce_phi::<
            EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
        >(this as *mut UniformReducerAdapterDataViewLoweringReducerFastApiCallLoweringReducer, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(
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
                AssemblerDataViewLoweringReducerVariableReducer::get(
                    Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerDataViewLoweringReducerVariableReducer::get(
                            Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this),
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
                return UniformReducerAdapterDataViewLoweringReducerVariableReducer::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducerDataViewLoweringReducerVariableReducer,
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterDataViewLoweringReducerVariableReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerDataViewLoweringReducerVariableReducer::get(
                    Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerDataViewLoweringReducerVariableReducer::get(
                            Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this),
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
                return UniformReducerAdapterDataViewLoweringReducerVariableReducer::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducerDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterDataViewLoweringReducerVariableReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterDataViewLoweringReducerVariableReducer::reduce_phi::<
            EmitProjectionReducerDataViewLoweringReducerVariableReducer,
            (),
            (),
        >(this as *mut UniformReducerAdapterDataViewLoweringReducerVariableReducer, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(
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
                return UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>,
                    AssemblerTurbolevEarlyLoweringReducer,
                >(
                    &raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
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
                return UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>,
                    AssemblerTurbolevEarlyLoweringReducer,
                    GraphEmitterTurbolevEarlyLoweringReducer,
                    GraphEmitterTurbolevEarlyLoweringReducer,
                    (),
                    (),
                    (),
                    ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
                >(
                    &raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
        >(this as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(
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
                AssemblerSimplifiedOptimizationReducer::get(
                    Self::asm::<AssemblerSimplifiedOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerSimplifiedOptimizationReducer::get(
                            Self::asm::<AssemblerSimplifiedOptimizationReducer>(this),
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
                return UniformReducerAdapter::<SimplifiedOptimizationReducerStackBottom>::reduce_constant::<
                    ConstantOpStorage,
                    ExplicitTruncationReducer,
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<SimplifiedOptimizationReducerStackBottom>,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerSimplifiedOptimizationReducer::get(
                    Self::asm::<AssemblerSimplifiedOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerSimplifiedOptimizationReducer::get(
                            Self::asm::<AssemblerSimplifiedOptimizationReducer>(this),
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
                return UniformReducerAdapter::<SimplifiedOptimizationReducerStackBottom>::reduce_rtt_canon::<
                    V<FixedArray>,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<SimplifiedOptimizationReducerStackBottom>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
            AssemblerSimplifiedOptimizationReducer,
            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
        >(this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<IfElseCascadeToSwitchReducer> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer(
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
                AssemblerIfElseCascadeToSwitchReducer::get(
                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerIfElseCascadeToSwitchReducer::get(
                            Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerIfElseCascadeToSwitchReducer>::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducer<ValueNumberingReducerIfElseCascadeToSwitchReducer>,
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    &raw mut (*Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerIfElseCascadeToSwitchReducer>,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerIfElseCascadeToSwitchReducer::get(
                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerIfElseCascadeToSwitchReducer::get(
                            Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerIfElseCascadeToSwitchReducer>::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducer<ValueNumberingReducerIfElseCascadeToSwitchReducer>,
                    AssemblerIfElseCascadeToSwitchReducer,
                    GraphEmitterIfElseCascadeToSwitchReducer,
                    GraphEmitterIfElseCascadeToSwitchReducer,
                    (),
                    (),
                    (),
                    ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
                >(
                    &raw mut (*Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerIfElseCascadeToSwitchReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerIfElseCascadeToSwitchReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerIfElseCascadeToSwitchReducer>,
            AssemblerIfElseCascadeToSwitchReducer,
            ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
        >(this as *mut UniformReducerAdapter<ValueNumberingReducerIfElseCascadeToSwitchReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LateEscapeAnalysisReducerStackBottom> {
    #[inline]
    pub unsafe fn reduce_phi_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_escape_analysis_reducer(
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
                AssemblerLateEscapeAnalysisReducerValueNumberingReducer::get(
                    Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer::get(
                            Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer>::reduce_constant::<ConstantOpStorage, EmitProjectionReducer<ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(&raw mut (*Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer>, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerLateEscapeAnalysisReducerValueNumberingReducer::get(
                    Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer::get(
                            Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer>::reduce_rtt_canon::<V<FixedArray>, EmitProjectionReducer<ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer, GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer, GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer, (), (), (), ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>>(&raw mut (*Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer>, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer>,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            ReducerBase<GraphEmitterLateEscapeAnalysisReducerValueNumberingReducer>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerLateEscapeAnalysisReducerValueNumberingReducer>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducerGraphEmitter {
    #[inline]
    pub unsafe fn reduce_phi_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_late_load_elimination_reducer(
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
                AssemblerLateLoadEliminationReducerMachineOptimizationReducer::get(
                    Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer::get(
                            Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLateLoadEliminationReducer>::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducer<ValueNumberingReducerLateLoadEliminationReducer>,
                    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                >(
                    &raw mut (*Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerLateLoadEliminationReducer>,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerLateLoadEliminationReducerMachineOptimizationReducer::get(
                    Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer::get(
                            Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLateLoadEliminationReducer>::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducer<ValueNumberingReducerLateLoadEliminationReducer>,
                    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                    GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer,
                    GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer,
                    (),
                    (),
                    (),
                    ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>,
                >(
                    &raw mut (*Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerLateLoadEliminationReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerLateLoadEliminationReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerLateLoadEliminationReducer>,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            ReducerBase<GraphEmitterLateLoadEliminationReducerMachineOptimizationReducer>,
        >(this as *mut UniformReducerAdapter<ValueNumberingReducerLateLoadEliminationReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer {
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_instruction_selection_normalization_reducer_load_store_simplification_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::get(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this), first));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::get(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this), *input));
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
                return UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::reduce_constant::<ConstantOpStorage, EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, ()>(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::get(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this), first));
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::get(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this), *input));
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
                return UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::reduce_rtt_canon::<V<FixedArray>, EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, (), (), (), (), (), (), ()>(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::reduce_phi::<EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, (), ()>(this as *mut UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LoopOptimizationReducer> {
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_loop_optimization_reducer(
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
                AssemblerLoopOptimizationReducer::get(Self::asm::<AssemblerLoopOptimizationReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerLoopOptimizationReducer::get(
                            Self::asm::<AssemblerLoopOptimizationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLoopOptimizationReducer>::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducer<ValueNumberingReducerLoopOptimizationReducer>,
                    AssemblerLoopOptimizationReducer,
                >(
                    &raw mut (*Self::asm::<AssemblerLoopOptimizationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerLoopOptimizationReducer>,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerLoopOptimizationReducer::get(Self::asm::<AssemblerLoopOptimizationReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerLoopOptimizationReducer::get(
                            Self::asm::<AssemblerLoopOptimizationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLoopOptimizationReducer>::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducer<ValueNumberingReducerLoopOptimizationReducer>,
                    AssemblerLoopOptimizationReducer,
                    GraphEmitterLoopOptimizationReducer,
                    GraphEmitterLoopOptimizationReducer,
                    (),
                    (),
                    (),
                    ReducerBase<GraphEmitterLoopOptimizationReducer>,
                >(
                    &raw mut (*Self::asm::<AssemblerLoopOptimizationReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerLoopOptimizationReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerLoopOptimizationReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerLoopOptimizationReducer>,
            AssemblerLoopOptimizationReducer,
            ReducerBase<GraphEmitterLoopOptimizationReducer>,
        >(this as *mut UniformReducerAdapter<ValueNumberingReducerLoopOptimizationReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LoopPeelingReducerStackBottom> {
    #[inline]
    pub unsafe fn reduce_phi_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_loop_peeling_reducer(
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
                AssemblerLoopPeelingReducerMachineOptimizationReducer::get(
                    Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerLoopPeelingReducerMachineOptimizationReducer::get(
                            Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLoopPeelingReducer>::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducer<ValueNumberingReducerLoopPeelingReducer>,
                    AssemblerLoopPeelingReducerMachineOptimizationReducer,
                >(
                    &raw mut (*Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerLoopPeelingReducer>,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerLoopPeelingReducerMachineOptimizationReducer::get(
                    Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerLoopPeelingReducerMachineOptimizationReducer::get(
                            Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLoopPeelingReducer>::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducer<ValueNumberingReducerLoopPeelingReducer>,
                    AssemblerLoopPeelingReducerMachineOptimizationReducer,
                    GraphEmitterLoopPeelingReducerMachineOptimizationReducer,
                    GraphEmitterLoopPeelingReducerMachineOptimizationReducer,
                    (),
                    (),
                    (),
                    ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>,
                >(
                    &raw mut (*Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerLoopPeelingReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerLoopPeelingReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerLoopPeelingReducer>,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            ReducerBase<GraphEmitterLoopPeelingReducerMachineOptimizationReducer>,
        >(this as *mut UniformReducerAdapter<ValueNumberingReducerLoopPeelingReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer_late_load_elimination_reducer_loop_stack_check_elision_reducer(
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
                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::get(
                    Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::get(
                            Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this),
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
                    ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >(
                    &raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapter<
                            ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::get(
                    Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer::get(
                            Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this),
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
                    ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    (),
                    (),
                    (),
                    ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >(
                    &raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapter<
                            ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            ReducerBase<GraphEmitterLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            >,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_reducer_base(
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
                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::get(
                    Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::get(
                            Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer>::reduce_constant::<ConstantOpStorage, EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer>, AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(&raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer>, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::get(
                    Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer::get(
                            Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer>::reduce_rtt_canon::<V<FixedArray>, EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer>, AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer, GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer, (), (), (), ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>>(&raw mut (*Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer>, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer>,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            ReducerBase<GraphEmitterLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerLoopStackCheckElisionReducerLoopUnrollingReducer>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<MachineOptimizationReducerBranchEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_phi_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_branch_elimination_reducer_machine_optimization_reducer(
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
                AssemblerMachineOptimizationReducerBranchEliminationReducer::get(
                    Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerMachineOptimizationReducerBranchEliminationReducer::get(
                            Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>::reduce_constant::<ConstantOpStorage, EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>, AssemblerMachineOptimizationReducerBranchEliminationReducer>(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerMachineOptimizationReducerBranchEliminationReducer::get(
                    Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerMachineOptimizationReducerBranchEliminationReducer::get(
                            Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>::reduce_rtt_canon::<V<FixedArray>, EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>, AssemblerMachineOptimizationReducerBranchEliminationReducer, GraphEmitterMachineOptimizationReducerBranchEliminationReducer, GraphEmitterMachineOptimizationReducerBranchEliminationReducer, (), (), (), ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>>(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            ReducerBase<GraphEmitterMachineOptimizationReducerBranchEliminationReducer>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer {
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerMachineOptimizationReducerValueNumberingReducer::get(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this), first));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerMachineOptimizationReducerValueNumberingReducer::get(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this), *input));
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
                return UniformReducerAdapter::<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>::reduce_constant::<ConstantOpStorage, EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>, AssemblerMachineOptimizationReducerValueNumberingReducer>(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerMachineOptimizationReducerValueNumberingReducer::get(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this), first));
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerMachineOptimizationReducerValueNumberingReducer::get(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this), *input));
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
                return UniformReducerAdapter::<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>::reduce_rtt_canon::<V<FixedArray>, EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>, AssemblerMachineOptimizationReducerValueNumberingReducer, GraphEmitterMachineOptimizationReducerValueNumberingReducer, GraphEmitterMachineOptimizationReducerValueNumberingReducer, (), (), (), ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>::reduce_phi::<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>, AssemblerMachineOptimizationReducerValueNumberingReducer, ReducerBase<GraphEmitterMachineOptimizationReducerValueNumberingReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerMachineOptimizationReducerValueNumberingReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<MachineOptimizationReducerMemoryOptimizationReducer> {
    #[inline]
    pub unsafe fn reduce_phi_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer(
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
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer::get(
                    Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer::get(
                            Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>::reduce_constant::<ConstantOpStorage, EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer::get(
                    Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer::get(
                            Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>::reduce_rtt_canon::<V<FixedArray>, EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer, (), (), (), ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>(&raw mut (*Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer,
            >,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<MaglevAssertTypesReducer> {
    #[inline]
    pub unsafe fn reduce_phi_duplication_optimization_reducer(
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
                AssemblerMaglevAssertTypesReducer::get(Self::asm::<AssemblerMaglevAssertTypesReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerMaglevAssertTypesReducer::get(
                            Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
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
                return UniformReducerAdapterAssemblerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducer::reduce_constant_constant_op_kind::<ConstantOpStorage, ValueNumberingReducerMaglevAssertTypesReducer>(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut UniformReducerAdapterAssemblerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducer, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerMaglevAssertTypesReducer::get(Self::asm::<AssemblerMaglevAssertTypesReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerMaglevAssertTypesReducer::get(
                            Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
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
                return UniformReducerAdapterAssemblerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducer::reduce_rtt_canon_2::<V<FixedArray>, ValueNumberingReducerMaglevAssertTypesReducer, AssemblerMaglevAssertTypesReducer, GraphEmitterMaglevAssertTypesReducer, (), (), (), ReducerBase<GraphEmitterMaglevAssertTypesReducer>>(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut UniformReducerAdapterAssemblerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducer, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapterAssemblerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducer::reduce_phi_op_index::<ValueNumberingReducerMaglevAssertTypesReducer, AssemblerMaglevAssertTypesReducer, ReducerBase<GraphEmitterMaglevAssertTypesReducer>>(this as *mut UniformReducerAdapterAssemblerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducer, inputs, rep)
    }
}

impl RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer {
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_required_optimization_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerTurbolevEarlyLoweringReducer::get(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), first));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerTurbolevEarlyLoweringReducer::get(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), *input));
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
                return UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_constant::<ConstantOpStorage, EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer>(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerTurbolevEarlyLoweringReducer::get(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), first));
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerTurbolevEarlyLoweringReducer::get(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), *input));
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
                return UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_rtt_canon::<V<FixedArray>, EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitterTurbolevEarlyLoweringReducer, GraphEmitterTurbolevEarlyLoweringReducer, (), (), (), ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        RequiredOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>>::reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(this as *mut RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn reduce_phi_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_select_lowering_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this), first));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this), *input));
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
                return UniformReducerAdapter::<ValueNumberingReducerWasmLoweringReducer>::reduce_constant::<ConstantOpStorage, EmitProjectionReducer<ValueNumberingReducerWasmLoweringReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<ValueNumberingReducerWasmLoweringReducer>, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this), first));
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this), *input));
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
                return WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_rtt_canon(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut WasmLoweringReducer<StringEscapeAnalysisReducer>, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index).base;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerWasmLoweringReducer>::reduce_phi::<EmitProjectionReducer<ValueNumberingReducerWasmLoweringReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerWasmLoweringReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<TypedOptimizationsReducer> {
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_type_inference_reducer_typed_optimizations_reducer(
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
                return UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>::reduce_constant_typed_optimizations_reducer(&raw mut (*Self::asm::<AssemblerTypedOptimizationsReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>, (*first_constant).kind, (*first_constant).storage);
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
                return UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>::reduce_rtt_canon_2::<V<FixedArray>, EmitProjectionReducerTypedOptimizationsReducer, (), (), (), (), (), ()>(&raw mut (*Self::asm::<AssemblerTypedOptimizationsReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>::reduce_phi_typed_optimizations_reducer(this as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn reduce_phi_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_simplified_optimization_reducer_wasm_in_js_inlining_reducer(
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
                AssemblerWasmInJSInliningReducer::get(Self::asm::<AssemblerWasmInJSInliningReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerWasmInJSInliningReducer::get(
                            Self::asm::<AssemblerWasmInJSInliningReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerWasmInJSInliningReducer>::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                >(
                    &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerWasmInJSInliningReducer>,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerWasmInJSInliningReducer::get(Self::asm::<AssemblerWasmInJSInliningReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerWasmInJSInliningReducer::get(
                            Self::asm::<AssemblerWasmInJSInliningReducer>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducerWasmInJSInliningReducer>::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitterWasmInJSInliningReducer,
                    GraphEmitterWasmInJSInliningReducer,
                    (),
                    (),
                    (),
                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                >(
                    &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerWasmInJSInliningReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerWasmInJSInliningReducer>::reduce_phi::<
            EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
        >(this as *mut UniformReducerAdapter<ValueNumberingReducerWasmInJSInliningReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> {
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer(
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
                AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::get(
                    Self::asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::get(
                            Self::asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(this),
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
                return UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::get(
                    Self::asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(this),
                    first,
                ),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::get(
                            Self::asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(this),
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
                return UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_phi::<
            EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            (),
            (),
        >(
            this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, inputs, rep
        )
    }
}

impl RequiredOptimizationReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer {
    #[inline]
    pub unsafe fn reduce_phi_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_machine_optimization_reducer_wasm_lowering_reducer(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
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
            let first_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerWasmLoweringReducerMachineOptimizationReducer::get(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this), first));
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(AssemblerWasmLoweringReducerMachineOptimizationReducer::get(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this), *input));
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
                return UniformReducerAdapterWasmLoweringReducer::reduce_constant::<ConstantOpStorage, EmitProjectionReducerWasmLoweringReducer, ()>(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut UniformReducerAdapterWasmLoweringReducer, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerWasmLoweringReducerMachineOptimizationReducer::get(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this), first));
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(AssemblerWasmLoweringReducerMachineOptimizationReducer::get(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this), *input));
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
                return WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>::reduce_rtt_canon(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)).base_reducer_stack as *mut WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducerWasmLoweringReducer>>, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index).base;
            }
        }
        UniformReducerAdapterWasmLoweringReducer::reduce_phi::<EmitProjectionReducerWasmLoweringReducer, (), ()>(this as *mut UniformReducerAdapterWasmLoweringReducer, inputs, rep)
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
                return UniformReducerAdapter::<ValueNumberingReducerWasmLoweringReducer>::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducer<ValueNumberingReducerWasmLoweringReducer>,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(
                    &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                        .base_reducer_stack
                        as *mut UniformReducerAdapter<ValueNumberingReducerWasmLoweringReducer>,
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
                    &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                        .base_reducer_stack
                        as *mut WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                )
                .base;
            }
        }
        RequiredOptimizationReducer::<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>::reduce_phi_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_select_lowering_reducer(this as *mut RequiredOptimizationReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmRevecReducer> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_revec_reducer(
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
                AssemblerWasmRevecReducer::get(Self::asm::<AssemblerWasmRevecReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerWasmRevecReducer::get(Self::asm::<AssemblerWasmRevecReducer>(this), *input),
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
                return UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_constant_constant_op_kind::<ConstantOpStorage, AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>>(&raw mut (*Self::asm::<AssemblerWasmRevecReducer>(this)).base_reducer_stack as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerWasmRevecReducer::get(Self::asm::<AssemblerWasmRevecReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerWasmRevecReducer::get(Self::asm::<AssemblerWasmRevecReducer>(this), *input),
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
                return UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_rtt_canon_2::<
                    V<FixedArray>,
                    AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
                    EmitProjectionReducerWasmRevecReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerWasmRevecReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter::<EmitProjectionReducerWasmRevecReducer>::reduce_phi_op_index::<
            AssemblerOpInterface<ReducerBase<GraphEmitterWasmRevecReducer>>,
            (),
            (),
        >(this as *mut UniformReducerAdapter<EmitProjectionReducerWasmRevecReducer>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmShuffleReducer> {
    #[inline]
    pub unsafe fn reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_shuffle_reducer(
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
                AssemblerWasmShuffleReducer::get(Self::asm::<AssemblerWasmShuffleReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
                        AssemblerWasmShuffleReducer::get(Self::asm::<AssemblerWasmShuffleReducer>(this), *input),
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
                return UniformReducerAdapterWasmShuffleReducer::reduce_constant::<
                    ConstantOpStorage,
                    EmitProjectionReducerWasmShuffleReducer,
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerWasmShuffleReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterWasmShuffleReducer,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                AssemblerWasmShuffleReducer::get(Self::asm::<AssemblerWasmShuffleReducer>(this), first),
            );
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = Operation::try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>(
                        AssemblerWasmShuffleReducer::get(Self::asm::<AssemblerWasmShuffleReducer>(this), *input),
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
                return UniformReducerAdapterWasmShuffleReducer::reduce_rtt_canon::<
                    V<FixedArray>,
                    EmitProjectionReducerWasmShuffleReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm::<AssemblerWasmShuffleReducer>(this)).base_reducer_stack
                        as *mut UniformReducerAdapterWasmShuffleReducer,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapterWasmShuffleReducer::reduce_phi::<EmitProjectionReducerWasmShuffleReducer, (), ()>(
            this as *mut UniformReducerAdapterWasmShuffleReducer,
            inputs,
            rep,
        )
    }
}

impl assembler::ReducePhi
    for RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>
{
    #[inline(always)]
    unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        RequiredOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::reduce_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer(this, inputs, rep)
    }
}
