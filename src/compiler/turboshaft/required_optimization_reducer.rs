// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::template_meta_programming::list::{List1GraphVisitor, List1WasmJSLoweringReducer};
use crate::src::base::vector::Vector;
use crate::src::compiler::turboshaft::{assembler, late_escape_analysis_reducer, variable_reducer};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer, AssemblerData,
    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerGraphVisitor, AssemblerGraphVisitor_2,
    AssemblerIfElseCascadeToSwitchReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterfaceAssertTypesReducer, AssemblerOpInterfaceBlockInstrumentationReducer,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceGraphVisitorGraphVisitor, AssemblerOpInterfaceGraphVisitorReschedulingReducer,
    AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceLoopOptimizationReducer, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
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
    AssemblerWasmRevecReducer, AssemblerWasmShuffleReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    LateEscapeAnalysisReducer, LateEscapeAnalysisReducerValueNumberingReducer,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{
    LoopStackCheckElisionReducer, LoopStackCheckElisionReducerReducerBase, LoopUnrollingReducer,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{ConstantOp, OPERATION_T_OPCODE, OperationT, RttCanonOp};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer;
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapterExplicitTruncationReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceDuplicationOptimizationReducer,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor, AssemblerOpInterfaceMachineLoweringReducer,
    AssemblerOpInterfaceStoreStoreEliminationReducer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;

pub trait Construct_4: Sized {
    unsafe fn construct(&self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

pub trait Construct_5: Sized {
    unsafe fn construct(&self);
}

pub trait Construct_6: Sized {
    unsafe fn construct(&self);
}

pub trait Construct_7: Sized {
    unsafe fn construct(&self);
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

pub trait Construct_8: Sized {
    unsafe fn construct(&self);
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(&self);
}

pub trait Construct: Sized {
    unsafe fn construct(&self);
}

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

rt::derives!([Next: Copy] RequiredOptimizationReducer<Next>, base: Next);

impl RequiredOptimizationReducer<AssertTypesReducer> {
    #[inline]
    pub unsafe fn construct(&self) { AssertTypesReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { AssertTypesReducer::destroy(self); }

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
                .asm::<AssemblerAssertTypesReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerAssertTypesReducer>()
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
                return rt::base_after!(self.asm::<AssemblerAssertTypesReducer>(), AssemblerData, UniformReducerAdapter<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>).reduce_constant_2::<_, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerAssertTypesReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerAssertTypesReducer>()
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
                    self.asm::<AssemblerAssertTypesReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        EmitProjectionReducer<
                            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                        >,
                    >
                )
                .reduce_rtt_canon_2::<_, (), ()>(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::reduce_phi_op_index::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>(
            self, inputs, rep,
        )
    }
}

impl RequiredOptimizationReducer<BlockInstrumentationReducer> {
    #[inline]
    pub unsafe fn construct(&self) { BlockInstrumentationReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { BlockInstrumentationReducer::destroy(self); }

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
                .asm::<AssemblerBlockInstrumentationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerBlockInstrumentationReducer>()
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
                    self.asm::<AssemblerBlockInstrumentationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        LoadStoreSimplificationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>,
                            >,
                        >,
                    >
                )
                .reduce_constant_3(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerBlockInstrumentationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerBlockInstrumentationReducer>()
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
                    self.asm::<AssemblerBlockInstrumentationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        LoadStoreSimplificationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>,
                            >,
                        >,
                    >
                )
                .reduce_rtt_canon_4(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::reduce_phi_block_instrumentation_reducer(self, inputs, rep)
    }
}

impl<T: Copy> RequiredOptimizationReducer<BranchEliminationReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        BranchEliminationReducer<T>: Construct_4,
    {
        <BranchEliminationReducer<T> as Construct_4>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        BranchEliminationReducer<T>: Destroy,
    {
        <BranchEliminationReducer<T> as Destroy>::destroy(self);
    }
}

impl<T: Copy> RequiredOptimizationReducer<DeadCodeEliminationReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        DeadCodeEliminationReducer<T>: Construct_5,
    {
        <DeadCodeEliminationReducer<T> as Construct_5>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        UniformReducerAdapter<T>: assembler::Destroy,
    {
        DeadCodeEliminationReducer::<T>::destroy(self);
    }
}

impl<T: Copy> RequiredOptimizationReducer<EmitProjectionReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        UniformReducerAdapter<T>: assembler::Construct,
    {
        EmitProjectionReducer::<T>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        UniformReducerAdapter<T>: assembler::Destroy,
    {
        EmitProjectionReducer::<T>::destroy(self);
    }
}

impl RequiredOptimizationReducer<IfElseCascadeToSwitchReducer> {
    #[inline]
    pub unsafe fn construct(&self) { IfElseCascadeToSwitchReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { IfElseCascadeToSwitchReducer::destroy(self); }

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
                .asm::<AssemblerIfElseCascadeToSwitchReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerIfElseCascadeToSwitchReducer>()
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
                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerIfElseCascadeToSwitchReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerIfElseCascadeToSwitchReducer>()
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
                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_phi(
            self, inputs, rep,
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

impl<T: Copy> RequiredOptimizationReducer<LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>: Construct_6,
    {
        <LateEscapeAnalysisReducer<MachineOptimizationReducer<T>> as Construct_6>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        MachineOptimizationReducer<T>: late_escape_analysis_reducer::Destroy,
    {
        LateEscapeAnalysisReducer::<MachineOptimizationReducer<T>>::destroy(self);
    }
}

impl
    RequiredOptimizationReducer<
        LateLoadEliminationReducerMachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerMachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
        >::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        LateLoadEliminationReducerMachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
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
                .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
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
                    self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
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
                    self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_phi(self, inputs, rep)
    }
}

impl<T: Copy> RequiredOptimizationReducer<LoadStoreSimplificationReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        LoadStoreSimplificationReducer<T>: Construct_7,
    {
        <LoadStoreSimplificationReducer<T> as Construct_7>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        LoadStoreSimplificationReducer<T>: Destroy_2,
    {
        <LoadStoreSimplificationReducer<T> as Destroy_2>::destroy(self);
    }
}

impl RequiredOptimizationReducer<LoopOptimizationReducer> {
    #[inline]
    pub unsafe fn construct(&self) { LoopOptimizationReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { LoopOptimizationReducer::destroy(self); }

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
                .asm::<AssemblerLoopOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLoopOptimizationReducer>()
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
                    self.asm::<AssemblerLoopOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLoopOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLoopOptimizationReducer>()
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
                    self.asm::<AssemblerLoopOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::reduce_phi(
            self, inputs, rep,
        )
    }
}

impl RequiredOptimizationReducer<LoopPeelingReducerStackBottom> {
    #[inline]
    pub unsafe fn construct(&self) { LoopPeelingReducerStackBottom::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingReducerStackBottom::destroy(self); }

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
                .asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>()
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
                    self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>()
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
                    self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>::reduce_phi(self, inputs, rep)
    }
}

impl<T: Copy> RequiredOptimizationReducer<LoopStackCheckElisionReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        LoopStackCheckElisionReducer<T>: Construct_8,
    {
        <LoopStackCheckElisionReducer<T> as Construct_8>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        LoopStackCheckElisionReducer<T>: Destroy_3,
    {
        <LoopStackCheckElisionReducer<T> as Destroy_3>::destroy(self);
    }
}

pub type RequiredOptimizationReducerBranchEliminationReducer = RequiredOptimizationReducer<
    MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

impl<T: Copy> RequiredOptimizationReducer<MachineOptimizationReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        MachineOptimizationReducer<T>: Construct,
    {
        <MachineOptimizationReducer<T> as Construct>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        MachineOptimizationReducer<T>: late_escape_analysis_reducer::Destroy,
    {
        <MachineOptimizationReducer<T> as late_escape_analysis_reducer::Destroy>::destroy(self);
    }
}

pub type RequiredOptimizationReducerMemoryOptimizationReducer = RequiredOptimizationReducer<
    MachineOptimizationReducer<
        MemoryOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
        >,
    >,
>;

impl RequiredOptimizationReducer<MaglevAssertTypesReducer> {
    #[inline]
    pub unsafe fn construct(&self) { MaglevAssertTypesReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssertTypesReducer::destroy(self); }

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
                .asm::<AssemblerMaglevAssertTypesReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerMaglevAssertTypesReducer>()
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
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                    >
                )
                .reduce_constant_2::<_, ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>(
                    first_constant.kind,
                    first_constant.storage,
                );
            }
            let first_rtt = self
                .asm::<AssemblerMaglevAssertTypesReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerMaglevAssertTypesReducer>()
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
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                    >
                )
                .reduce_rtt_canon_2::<_, AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>(
                    first_rtt.rtts(),
                    first_rtt.type_index,
                );
            }
        }
        UniformReducerAdapter::<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>::reduce_phi_op_index::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>(self, inputs, rep)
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
    pub unsafe fn construct(&self) {
        RequiredOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        RequiredOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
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
                .asm::<AssemblerTurbolevEarlyLoweringReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerTurbolevEarlyLoweringReducer>()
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
                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerTurbolevEarlyLoweringReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerTurbolevEarlyLoweringReducer>()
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
                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        RequiredOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >::reduce_phi(self, inputs, rep)
    }
}

impl<T: Copy> RequiredOptimizationReducer<SelectLoweringReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        SelectLoweringReducer<T>: Construct_2,
    {
        <SelectLoweringReducer<T> as Construct_2>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        SelectLoweringReducer<T>: Destroy_4,
    {
        <SelectLoweringReducer<T> as Destroy_4>::destroy(self);
    }
}

pub type RequiredOptimizationReducerMachineOptimizationReducerSelectLoweringReducer = RequiredOptimizationReducer<
    SelectLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >,
    >,
>;

impl RequiredOptimizationReducer<TypedOptimizationsReducer> {
    #[inline]
    pub unsafe fn construct(&self) { TypedOptimizationsReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { TypedOptimizationsReducer::destroy(self); }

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
                .asm::<AssemblerTypedOptimizationsReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerTypedOptimizationsReducer>()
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
                    self.asm::<AssemblerTypedOptimizationsReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                    >
                )
                .reduce_constant_constant_op_storage(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerTypedOptimizationsReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerTypedOptimizationsReducer>()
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
                    self.asm::<AssemblerTypedOptimizationsReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                    >
                )
                .reduce_rtt_canon_2::<_, (), ()>(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >::reduce_phi_typed_optimizations_reducer(self, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn construct(&self) { WasmInJSInliningReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { WasmInJSInliningReducer::destroy(self); }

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
                .asm::<AssemblerWasmInJSInliningReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerWasmInJSInliningReducer>()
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
                    self.asm::<AssemblerWasmInJSInliningReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerWasmInJSInliningReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerWasmInJSInliningReducer>()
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
                    self.asm::<AssemblerWasmInJSInliningReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_phi(
            self, inputs, rep,
        )
    }
}

impl<T: Copy> RequiredOptimizationReducer<WasmLoadEliminationReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        WasmLoadEliminationReducer<T>: Construct_9,
    {
        <WasmLoadEliminationReducer<T> as Construct_9>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        WasmLoadEliminationReducer<T>: Destroy_5,
    {
        <WasmLoadEliminationReducer<T> as Destroy_5>::destroy(self);
    }
}

impl<T: Copy> RequiredOptimizationReducer<WasmLoweringReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        WasmLoweringReducer<T>: Construct_3,
    {
        <WasmLoweringReducer<T> as Construct_3>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        WasmLoweringReducer<T>: Destroy_6,
    {
        <WasmLoweringReducer<T> as Destroy_6>::destroy(self);
    }
}

impl RequiredOptimizationReducer<WasmRevecReducer> {
    #[inline]
    pub unsafe fn construct(&self) { WasmRevecReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { WasmRevecReducer::destroy(self); }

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
                .asm::<AssemblerWasmRevecReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerWasmRevecReducer>()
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
                    self.asm::<AssemblerWasmRevecReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>
                )
                .reduce_constant_2::<_, AssemblerOpInterfaceWasmRevecReducer>(
                    first_constant.kind,
                    first_constant.storage,
                );
            }
            let first_rtt = self
                .asm::<AssemblerWasmRevecReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerWasmRevecReducer>()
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
                    self.asm::<AssemblerWasmRevecReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>
                )
                .reduce_rtt_canon_2::<_, (), ()>(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>>::reduce_phi_op_index::<
            AssemblerOpInterfaceWasmRevecReducer,
        >(self, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmShuffleReducer> {
    #[inline]
    pub unsafe fn construct(&self) { WasmShuffleReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { WasmShuffleReducer::destroy(self); }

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
                .asm::<AssemblerWasmShuffleReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerWasmShuffleReducer>()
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
                    self.asm::<AssemblerWasmShuffleReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceWasmShuffleReducer>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerWasmShuffleReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerWasmShuffleReducer>()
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
                    self.asm::<AssemblerWasmShuffleReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceWasmShuffleReducer>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_phi(self, inputs, rep)
    }
}

pub trait Construct_2: Sized {
    unsafe fn construct(&self);
}

pub trait Destroy_4: Sized {
    unsafe fn destroy(&self);
}

pub trait Construct_9: Sized {
    unsafe fn construct(&self);
}

pub trait Destroy_5: Sized {
    unsafe fn destroy(&self);
}

pub trait Construct_3: Sized {
    unsafe fn construct(&self);
}

pub trait Destroy_6: Sized {
    unsafe fn destroy(&self);
}

rt::forward!(RequiredOptimizationReducer<AssertTypesReducer> as variable_reducer::Destroy: destroy(&self) = Self::destroy);
rt::forward!(RequiredOptimizationReducer<BlockInstrumentationReducer> as variable_reducer::Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> variable_reducer::Destroy for RequiredOptimizationReducer<BranchEliminationReducer<T>>
where
    BranchEliminationReducer<T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { RequiredOptimizationReducer::<BranchEliminationReducer<T>>::destroy(self) }
}

impl<T: Copy> variable_reducer::Destroy for RequiredOptimizationReducer<DeadCodeEliminationReducer<T>>
where
    UniformReducerAdapter<T>: assembler::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { RequiredOptimizationReducer::<DeadCodeEliminationReducer<T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>> as variable_reducer::Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> variable_reducer::Destroy for RequiredOptimizationReducer<EmitProjectionReducer<T>>
where
    UniformReducerAdapter<T>: assembler::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { RequiredOptimizationReducer::<EmitProjectionReducer<T>>::destroy(self) }
}

rt::forward!(RequiredOptimizationReducer<IfElseCascadeToSwitchReducer> as variable_reducer::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>> as variable_reducer::Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> variable_reducer::Destroy
    for RequiredOptimizationReducer<LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>>
where
    MachineOptimizationReducer<T>: late_escape_analysis_reducer::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        RequiredOptimizationReducer::<LateEscapeAnalysisReducer<MachineOptimizationReducer<T>>>::destroy(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>> as variable_reducer::Destroy: destroy(&self) = Self::destroy);
rt::forward!(RequiredOptimizationReducer<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>> as variable_reducer::Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> variable_reducer::Destroy for RequiredOptimizationReducer<LoadStoreSimplificationReducer<T>>
where
    LoadStoreSimplificationReducer<T>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(&self) { RequiredOptimizationReducer::<LoadStoreSimplificationReducer<T>>::destroy(self) }
}

rt::forward!(RequiredOptimizationReducer<LoopOptimizationReducer> as variable_reducer::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<LoopPeelingReducerAssembler> as variable_reducer::Destroy: destroy(&self) = Self::destroy);
rt::forward!(RequiredOptimizationReducer<LoopPeelingReducerStackBottom> as variable_reducer::Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> variable_reducer::Destroy for RequiredOptimizationReducer<LoopStackCheckElisionReducer<T>>
where
    LoopStackCheckElisionReducer<T>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(&self) { RequiredOptimizationReducer::<LoopStackCheckElisionReducer<T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>> as variable_reducer::Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> variable_reducer::Destroy for RequiredOptimizationReducer<MachineOptimizationReducer<T>>
where
    MachineOptimizationReducer<T>: late_escape_analysis_reducer::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { RequiredOptimizationReducer::<MachineOptimizationReducer<T>>::destroy(self) }
}

rt::forward!(RequiredOptimizationReducer<MaglevAssertTypesReducer> as variable_reducer::Destroy: destroy(&self) = Self::destroy);
rt::forward!(RequiredOptimizationReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>> as variable_reducer::Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> variable_reducer::Construct for RequiredOptimizationReducer<SelectLoweringReducer<T>>
where
    SelectLoweringReducer<T>: Construct_2,
{
    #[inline(always)]
    unsafe fn construct(&self) { RequiredOptimizationReducer::<SelectLoweringReducer<T>>::construct(self) }
}

impl<T: Copy> variable_reducer::Destroy for RequiredOptimizationReducer<SelectLoweringReducer<T>>
where
    SelectLoweringReducer<T>: Destroy_4,
{
    #[inline(always)]
    unsafe fn destroy(&self) { RequiredOptimizationReducer::<SelectLoweringReducer<T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(RequiredOptimizationReducer<StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>> as variable_reducer::Destroy: destroy(&self) = Self::destroy);
rt::forward!(RequiredOptimizationReducer<TypedOptimizationsReducer> as variable_reducer::Destroy: destroy(&self) = Self::destroy);
rt::forward!(RequiredOptimizationReducer<WasmInJSInliningReducer> as variable_reducer::Destroy: destroy(&self) = Self::destroy);

impl<T: Copy> variable_reducer::Destroy for RequiredOptimizationReducer<WasmLoadEliminationReducer<T>>
where
    WasmLoadEliminationReducer<T>: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(&self) { RequiredOptimizationReducer::<WasmLoadEliminationReducer<T>>::destroy(self) }
}

impl<T: Copy> variable_reducer::Construct for RequiredOptimizationReducer<WasmLoweringReducer<T>>
where
    WasmLoweringReducer<T>: Construct_3,
{
    #[inline(always)]
    unsafe fn construct(&self) { RequiredOptimizationReducer::<WasmLoweringReducer<T>>::construct(self) }
}

impl<T: Copy> variable_reducer::Destroy for RequiredOptimizationReducer<WasmLoweringReducer<T>>
where
    WasmLoweringReducer<T>: Destroy_6,
{
    #[inline(always)]
    unsafe fn destroy(&self) { RequiredOptimizationReducer::<WasmLoweringReducer<T>>::destroy(self) }
}

rt::forward!(RequiredOptimizationReducer<WasmRevecReducer> as variable_reducer::Destroy: destroy(&self) = Self::destroy);
rt::forward!(RequiredOptimizationReducer<WasmShuffleReducer> as variable_reducer::Destroy: destroy(&self) = Self::destroy);

impl<Next: Copy> RequiredOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }
}

impl RequiredOptimizationReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>> {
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
                .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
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
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<StackCheckLoweringReducer<GrowableStacksReducer>>
                )
                .reduce_constant_2::<_, ValueNumberingReducer<
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
                >>(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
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
                return rt::base_after!(self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(), AssemblerData, UniformReducerAdapter<StackCheckLoweringReducer<GrowableStacksReducer>>).reduce_rtt_canon_2::<_, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<StackCheckLoweringReducer<GrowableStacksReducer>>::reduce_phi_op_index::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >(self, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>> {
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
            let first_constant =
                self.asm::<AssemblerGraphVisitor>().get(first).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerGraphVisitor>()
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
                    self.asm::<AssemblerGraphVisitor>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceGraphVisitorGraphVisitor>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerGraphVisitor>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerGraphVisitor>()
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
                    self.asm::<AssemblerGraphVisitor>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceGraphVisitorGraphVisitor>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::reduce_phi(self, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>> {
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
            let first_constant =
                self.asm::<AssemblerGraphVisitor_2>().get(first).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerGraphVisitor_2>()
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
                    self.asm::<AssemblerGraphVisitor_2>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceGraphVisitorReschedulingReducer>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerGraphVisitor_2>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerGraphVisitor_2>()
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
                    self.asm::<AssemblerGraphVisitor_2>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceGraphVisitorReschedulingReducer>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::reduce_phi(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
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
                .asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>()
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
                    self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>()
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
                    self.asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>::reduce_phi(
            self, inputs, rep,
        )
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>> {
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
                .asm::<AssemblerDataViewLoweringReducerVariableReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerDataViewLoweringReducerVariableReducer>()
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
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerDataViewLoweringReducerVariableReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerDataViewLoweringReducerVariableReducer>()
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
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>::reduce_phi(
            self, inputs, rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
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
                .asm::<AssemblerTurbolevEarlyLoweringReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerTurbolevEarlyLoweringReducer>()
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
                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerTurbolevEarlyLoweringReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerTurbolevEarlyLoweringReducer>()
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
                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_phi(
            self, inputs, rep,
        )
    }
}

impl
    RequiredOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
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
                .asm::<AssemblerSimplifiedOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerSimplifiedOptimizationReducer>()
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
                    self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapterExplicitTruncationReducer
                )
                .reduce_constant_3(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerSimplifiedOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerSimplifiedOptimizationReducer>()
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
                    self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapterExplicitTruncationReducer
                )
                .reduce_rtt_canon_explicit_truncation_reducer(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>::reduce_phi(
            self, inputs, rep,
        )
    }
}

impl RequiredOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer {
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
                .asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>()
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
                    self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>()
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
                    self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>::reduce_phi(self, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LateEscapeAnalysisReducerValueNumberingReducer> {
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
                .asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>()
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
                    self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>()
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
                    self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_phi(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >,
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
                .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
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
                    self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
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
                    self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_phi(self, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LoopStackCheckElisionReducerReducerBase> {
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
                .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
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
                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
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
                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_phi(self, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer>> {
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
                .asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>()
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
                    self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>()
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
                    self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_phi(self, inputs, rep)
    }
}

impl RequiredOptimizationReducerBranchEliminationReducer {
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
                .asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>()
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
                    self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>()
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
                    self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_phi(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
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
                .asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>()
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
                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>()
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
                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_phi(self, inputs, rep)
    }
}

impl RequiredOptimizationReducerMemoryOptimizationReducer {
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
                .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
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
                    self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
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
                    self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_phi(self, inputs, rep)
    }
}

impl RequiredOptimizationReducerMachineOptimizationReducerSelectLoweringReducer {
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
                .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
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
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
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
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    WasmLoweringReducer<StringEscapeAnalysisReducer>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index)
                .base;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>::reduce_phi(self, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>> {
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
                .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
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
                    self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>()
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
                    self.asm::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index);
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::reduce_phi(self, inputs, rep)
    }
}

impl
    RequiredOptimizationReducer<
        WasmLoweringReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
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
                .asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>()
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
                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>()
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
                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index)
                .base;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_phi(
            self, inputs, rep,
        )
    }
}

impl RequiredOptimizationReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>> {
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
                .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
                .get(first)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
            if !first_constant.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = self
                        .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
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
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >
                )
                .reduce_constant(first_constant.kind, first_constant.storage);
            }
            let first_rtt = self
                .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
                .get(first)
                .try_cast::<RttCanonOp, { OperationT::<RttCanonOp>::OPCODE as u8 }>();
            if !first_rtt.is_null() {
                let range_2 = inputs.sub_vector_from(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_rtt = self
                        .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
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
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    WasmLoweringReducer<StringEscapeAnalysisReducer>
                )
                .reduce_rtt_canon(first_rtt.rtts(), first_rtt.type_index)
                .base;
            }
        }
        RequiredOptimizationReducerMachineOptimizationReducerSelectLoweringReducer::reduce_phi(self, inputs, rep)
    }
}
