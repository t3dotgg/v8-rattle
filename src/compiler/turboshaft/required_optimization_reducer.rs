// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::base_Vector_d161b;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_3cdf, Assembler_728f, Assembler_9a5c, Assembler_GraphVisitor,
    Assembler_GraphVisitor_0103, Assembler_GraphVisitor_0a00, Assembler_GraphVisitor_1865, Assembler_GraphVisitor_18f2,
    Assembler_GraphVisitor_23d7, Assembler_GraphVisitor_242c, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_5b86,
    Assembler_GraphVisitor_7bc5, Assembler_GraphVisitor_8128, Assembler_GraphVisitor_81c9, Assembler_GraphVisitor_83cf,
    Assembler_GraphVisitor_9720, Assembler_GraphVisitor_9ab6, Assembler_GraphVisitor_WasmRevecReducer,
    Assembler_GraphVisitor_WasmShuffleReducer, Assembler_GraphVisitor_a13d, Assembler_GraphVisitor_a18e,
    Assembler_GraphVisitor_ba3d, Assembler_GraphVisitor_bef9, Assembler_GraphVisitor_c1bf, Assembler_GraphVisitor_c47c,
    Assembler_GraphVisitor_e513, Assembler_ReschedulingReducer_GraphVisitor, Assembler_ee4f, EmitProjectionReducer,
    EmitProjectionReducer_06b8, EmitProjectionReducer_1d91, EmitProjectionReducer_3688, EmitProjectionReducer_511d,
    EmitProjectionReducer_a479, EmitProjectionReducer_aeb9, EmitProjectionReducer_cfa1, EmitProjectionReducer_e842,
    GraphEmitter, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer_be4f;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer_813f;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer_5e3e;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    LateEscapeAnalysisReducer, LateEscapeAnalysisReducer_fa49,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationReducer_9dc1, turboshaft_LateLoadEliminationReducer_19d5f,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer_e641;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_c5ed;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{LoopStackCheckElisionReducer, LoopUnrollingReducer_c2d0};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducer_4207, MachineOptimizationReducer_de0b,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer_48ed;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer_9a00;
use crate::src::compiler::turboshaft::operations::{ConstantOp, Operation, OperationT, RttCanonOp, opcode_};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer_4c77;
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer_52fc;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f;
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducer;
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer_5b99;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapter_15e1, UniformReducerAdapter_1869, UniformReducerAdapter_3421,
    UniformReducerAdapter_4beb, UniformReducerAdapter_5133, UniformReducerAdapter_768b, UniformReducerAdapter_7a08,
    UniformReducerAdapter_9b64, UniformReducerAdapter_c9da, UniformReducerAdapter_eccd, UniformReducerAdapter_fa3e,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer, ValueNumberingReducer_0cb1, ValueNumberingReducer_0d5c, ValueNumberingReducer_22df,
    ValueNumberingReducer_490a, ValueNumberingReducer_5545, ValueNumberingReducer_5969, ValueNumberingReducer_60ea,
    ValueNumberingReducer_6aca, ValueNumberingReducer_6f0a, ValueNumberingReducer_8925, ValueNumberingReducer_d082,
    ValueNumberingReducer_dc90, ValueNumberingReducer_ed69, ValueNumberingReducer_ee82, ValueNumberingReducer_eec5,
};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer_50fe;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer_25a5;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer_77c2;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer_c6d1;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_2ea3;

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

impl RequiredOptimizationReducer<AssertTypesReducer_be4f> {
    #[inline]
    pub unsafe fn turboshaft_ctor_80f56(this: *mut Self) {
        AssertTypesReducer_be4f::ctor(this as *mut AssertTypesReducer_be4f);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_9fb4d(this: *mut Self) {
        AssertTypesReducer_be4f::dtor(this as *mut AssertTypesReducer_be4f);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_a9db3(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_18f2::Get(Self::Asm::<Assembler_GraphVisitor_18f2>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_18f2::Get(Self::Asm::<Assembler_GraphVisitor_18f2>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_fa3e::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_31a10(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_18f2>(this))
                        .base_GraphVisitor_02ab
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_18f2::Get(
                Self::Asm::<Assembler_GraphVisitor_18f2>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_18f2::Get(
                        Self::Asm::<Assembler_GraphVisitor_18f2>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_fa3e::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_b7c65(&raw mut (*Self::Asm::<Assembler_GraphVisitor_18f2>(this)).base_GraphVisitor_02ab.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_fa3e::ReducePhi_d570(this as *mut UniformReducerAdapter_fa3e, inputs, rep)
    }
}

impl RequiredOptimizationReducer<BlockInstrumentationReducer_813f> {
    #[inline]
    pub unsafe fn turboshaft_ctor_6ebfd(this: *mut Self) {
        BlockInstrumentationReducer_813f::ctor(this as *mut BlockInstrumentationReducer_813f);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_4a6ae(this: *mut Self) {
        BlockInstrumentationReducer_813f::dtor(this as *mut BlockInstrumentationReducer_813f);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_d264a(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_a18e::Get(Self::Asm::<Assembler_GraphVisitor_a18e>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_a18e::Get(Self::Asm::<Assembler_GraphVisitor_a18e>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_9b64::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_84451(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this))
                        .base_GraphVisitor_d150
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_a18e::Get(
                Self::Asm::<Assembler_GraphVisitor_a18e>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_a18e::Get(
                        Self::Asm::<Assembler_GraphVisitor_a18e>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_9b64::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_8eb35(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this)).base_GraphVisitor_d150.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_9b64::ReducePhi_8f94(this as *mut UniformReducerAdapter_9b64, inputs, rep)
    }
}

#[cfg(feature = "unittests")]
pub type RequiredOptimizationReducer_475a =
    RequiredOptimizationReducer<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>>;

pub type RequiredOptimizationReducer_c4f0 =
    RequiredOptimizationReducer<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>>;

impl RequiredOptimizationReducer_c4f0 {
    #[inline]
    pub unsafe fn turboshaft_ctor_6849d(this: *mut Self) {
        DeadCodeEliminationReducer::<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>::turboshaft_ctor_5c224(
            this as *mut DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_1bffd(this: *mut Self) {
        DeadCodeEliminationReducer::<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>::turboshaft_dtor_06da5(
            this as *mut DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_ba2be(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_81c9::Get(Self::Asm::<Assembler_GraphVisitor_81c9>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_81c9::Get(Self::Asm::<Assembler_GraphVisitor_81c9>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_43de7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_81c9::Get(
                Self::Asm::<Assembler_GraphVisitor_81c9>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_81c9::Get(
                        Self::Asm::<Assembler_GraphVisitor_81c9>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_4f8f5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>::ReducePhi_5d0b(
            this as *mut UniformReducerAdapter<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>,
            inputs,
            rep,
        )
    }
}

impl<T: Copy, U: Copy>
    RequiredOptimizationReducer<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
{
    #[inline]
    pub unsafe fn turboshaft_dtor_8b1c1(this: *mut Self) {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>);
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer_cfa1> {
    #[inline]
    pub unsafe fn turboshaft_ctor_bcbbe(this: *mut Self) {
        EmitProjectionReducer_cfa1::turboshaft_ctor_29740(this as *mut EmitProjectionReducer_cfa1);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_0fa37(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor::Get(Self::Asm::<Assembler_GraphVisitor>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor::Get(Self::Asm::<Assembler_GraphVisitor>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_768b::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_931f8(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor>(this))
                        .base_GraphVisitor_8ec1
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt =
                Operation::turboshaft_TryCast_const_1024_c504d::<
                    RttCanonOp,
                    { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                >(Assembler_GraphVisitor::Get(Self::Asm::<Assembler_GraphVisitor>(this), first));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor::Get(
                        Self::Asm::<Assembler_GraphVisitor>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_768b::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_73828(&raw mut (*Self::Asm::<Assembler_GraphVisitor>(this)).base_GraphVisitor_8ec1.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_768b::ReducePhi_4f19(this as *mut UniformReducerAdapter_768b, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer_e842> {
    #[inline]
    pub unsafe fn turboshaft_ctor_0b68b(this: *mut Self) {
        EmitProjectionReducer_e842::turboshaft_ctor_92682(this as *mut EmitProjectionReducer_e842);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_8356b(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_ReschedulingReducer_GraphVisitor::Get(
                    Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_ReschedulingReducer_GraphVisitor::Get(
                            Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_4beb::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_aa825(
                    &raw mut (*Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this))
                        .base_ReschedulingReducer_60b4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_ReschedulingReducer_GraphVisitor::Get(
                Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_ReschedulingReducer_GraphVisitor::Get(
                        Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_4beb::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_ab121(&raw mut (*Self::Asm::<Assembler_ReschedulingReducer_GraphVisitor>(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_4beb::ReducePhi_feaf(this as *mut UniformReducerAdapter_4beb, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer_06b8> {
    #[inline]
    pub unsafe fn turboshaft_ctor_1fb2e(this: *mut Self) {
        EmitProjectionReducer_06b8::turboshaft_ctor_05e97(this as *mut EmitProjectionReducer_06b8);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_6e6ec(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_3cdf::Get(Self::Asm::<Assembler_3cdf>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_3cdf::Get(Self::Asm::<Assembler_3cdf>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_eccd::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_285c3(
                    &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_3cdf::Get(Self::Asm::<Assembler_3cdf>(this), first));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::turboshaft_TryCast_const_1024_c504d::<
                            RttCanonOp,
                            { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                        >(Assembler_3cdf::Get(Self::Asm::<Assembler_3cdf>(this), *input));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_eccd::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_8f813(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_eccd::ReducePhi_754e(this as *mut UniformReducerAdapter_eccd, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer_a479> {
    #[inline]
    pub unsafe fn turboshaft_ctor_151d3(this: *mut Self) {
        EmitProjectionReducer_a479::turboshaft_ctor_6d2e2(this as *mut EmitProjectionReducer_a479);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_e26f0(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_9a5c::Get(Self::Asm::<Assembler_9a5c>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_9a5c::Get(Self::Asm::<Assembler_9a5c>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_1869::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_3eb5a(
                    &raw mut (*Self::Asm::<Assembler_9a5c>(this))
                        .base_SelectLoweringReducer_49ed
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_9a5c::Get(Self::Asm::<Assembler_9a5c>(this), first));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::turboshaft_TryCast_const_1024_c504d::<
                            RttCanonOp,
                            { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                        >(Assembler_9a5c::Get(Self::Asm::<Assembler_9a5c>(this), *input));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_1869::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_e0e4a(&raw mut (*Self::Asm::<Assembler_9a5c>(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_1869::ReducePhi_e6c6(this as *mut UniformReducerAdapter_1869, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_44ca0(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_ee82>::turboshaft_ctor_52e6b(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_ee82>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_63994(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_728f::Get(Self::Asm::<Assembler_728f>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_728f::Get(Self::Asm::<Assembler_728f>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_ee82>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_00868(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_728f::Get(Self::Asm::<Assembler_728f>(this), first));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::turboshaft_TryCast_const_1024_c504d::<
                            RttCanonOp,
                            { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                        >(Assembler_728f::Get(Self::Asm::<Assembler_728f>(this), *input));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_ee82>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_20a11(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_ee82>::ReducePhi_6747(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_ee82>,
            inputs,
            rep,
        )
    }
}

impl<T: Copy, U: Copy>
    RequiredOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn turboshaft_dtor_144b5(this: *mut Self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::turboshaft_dtor_73c71(
            this as *mut EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        );
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ed69>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_68638(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_ed69>::turboshaft_ctor_28bf9(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_ed69>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_25998(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_ee4f::Get(Self::Asm::<Assembler_ee4f>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_ee4f::Get(Self::Asm::<Assembler_ee4f>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<SimplifiedOptimizationReducer_52fc>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_10f6c(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_ee4f::Get(Self::Asm::<Assembler_ee4f>(this), first));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::turboshaft_TryCast_const_1024_c504d::<
                            RttCanonOp,
                            { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                        >(Assembler_ee4f::Get(Self::Asm::<Assembler_ee4f>(this), *input));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<SimplifiedOptimizationReducer_52fc>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_77358(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReducePhi_f69f(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<IfElseCascadeToSwitchReducer_84c6> {
    #[inline]
    pub unsafe fn turboshaft_ctor_8c6af(this: *mut Self) {
        IfElseCascadeToSwitchReducer_84c6::ctor(this as *mut IfElseCascadeToSwitchReducer_84c6);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_c485d(this: *mut Self) {
        IfElseCascadeToSwitchReducer_84c6::dtor(this as *mut IfElseCascadeToSwitchReducer_84c6);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_c286f(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_83cf::Get(Self::Asm::<Assembler_GraphVisitor_83cf>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_83cf::Get(Self::Asm::<Assembler_GraphVisitor_83cf>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_490a>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_3d219(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_83cf::Get(
                Self::Asm::<Assembler_GraphVisitor_83cf>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_83cf::Get(
                        Self::Asm::<Assembler_GraphVisitor_83cf>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_490a>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_4fbcf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_490a>::ReducePhi_b100(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_490a>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<LateEscapeAnalysisReducer_fa49> {
    #[inline]
    pub unsafe fn turboshaft_ctor_948c0(this: *mut Self) {
        LateEscapeAnalysisReducer_fa49::turboshaft_ctor_50cdb(this as *mut LateEscapeAnalysisReducer_fa49);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_e7bf8(this: *mut Self) {
        LateEscapeAnalysisReducer_fa49::turboshaft_dtor_05866(this as *mut LateEscapeAnalysisReducer_fa49);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_41d89(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_ba3d::Get(Self::Asm::<Assembler_GraphVisitor_ba3d>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_ba3d::Get(Self::Asm::<Assembler_GraphVisitor_ba3d>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_22df>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_32f7b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_ba3d>(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_ba3d::Get(
                Self::Asm::<Assembler_GraphVisitor_ba3d>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_ba3d::Get(
                        Self::Asm::<Assembler_GraphVisitor_ba3d>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_22df>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_0eeb8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_ba3d>(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_22df>::ReducePhi_e095(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_22df>,
            inputs,
            rep,
        )
    }
}

pub type RequiredOptimizationReducer_47bf =
    RequiredOptimizationReducer<LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>>;

impl RequiredOptimizationReducer_47bf {
    #[inline]
    pub unsafe fn turboshaft_ctor_5dc7b(this: *mut Self) {
        LateEscapeAnalysisReducer::<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>::turboshaft_ctor_47fe9(
            this as *mut LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_e876e(this: *mut Self) {
        LateEscapeAnalysisReducer::<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>::turboshaft_dtor_518b2(
            this as *mut LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_d1c06(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_0103::Get(Self::Asm::<Assembler_GraphVisitor_0103>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_0103::Get(Self::Asm::<Assembler_GraphVisitor_0103>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_60ea>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_e4af9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_0103::Get(
                Self::Asm::<Assembler_GraphVisitor_0103>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_0103::Get(
                        Self::Asm::<Assembler_GraphVisitor_0103>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_60ea>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_dcd64(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_60ea>::ReducePhi_5819(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>,
            inputs,
            rep,
        )
    }
}

pub type RequiredOptimizationReducer_a313 = RequiredOptimizationReducer<
    turboshaft_LateLoadEliminationReducer_19d5f<EmitProjectionReducer<ValueNumberingReducer_5969>>,
>;

impl RequiredOptimizationReducer_a313 {
    #[inline]
    pub unsafe fn turboshaft_ctor_1f0bd(this: *mut Self) {
        turboshaft_LateLoadEliminationReducer_19d5f::<EmitProjectionReducer<ValueNumberingReducer_5969>>::turboshaft_ctor_4410e(this as *mut turboshaft_LateLoadEliminationReducer_19d5f<EmitProjectionReducer<ValueNumberingReducer_5969>>);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_208d4(this: *mut Self) {
        turboshaft_LateLoadEliminationReducer_19d5f::<EmitProjectionReducer<ValueNumberingReducer_5969>>::turboshaft_dtor_28e70(this as *mut turboshaft_LateLoadEliminationReducer_19d5f<EmitProjectionReducer<ValueNumberingReducer_5969>>);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_0df66(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_23d7::Get(Self::Asm::<Assembler_GraphVisitor_23d7>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_23d7::Get(Self::Asm::<Assembler_GraphVisitor_23d7>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_5969>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_15525(&raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_23d7::Get(
                Self::Asm::<Assembler_GraphVisitor_23d7>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_23d7::Get(
                        Self::Asm::<Assembler_GraphVisitor_23d7>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_5969>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_bea5e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_23d7>(this)).base_GraphVisitor_7001.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_5969>::ReducePhi_26f8(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_5969>,
            inputs,
            rep,
        )
    }
}

pub type RequiredOptimizationReducer_2f1f = RequiredOptimizationReducer<
    LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>,
>;

impl RequiredOptimizationReducer_2f1f {
    #[inline]
    pub unsafe fn turboshaft_ctor_82f10(this: *mut Self) {
        LoadStoreSimplificationReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>::turboshaft_ctor_65ed0(this as *mut LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_28851(this: *mut Self) {
        LoadStoreSimplificationReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>::turboshaft_dtor_2f029(this as *mut LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>>);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_45e06(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_e513::Get(Self::Asm::<Assembler_GraphVisitor_e513>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_e513::Get(Self::Asm::<Assembler_GraphVisitor_e513>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_3421::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_3e74f(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this))
                        .base_GraphVisitor_0378
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_e513::Get(
                Self::Asm::<Assembler_GraphVisitor_e513>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_e513::Get(
                        Self::Asm::<Assembler_GraphVisitor_e513>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_3421::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_e9b88(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_3421::ReducePhi_8115(this as *mut UniformReducerAdapter_3421, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LoopOptimizationReducer_e641> {
    #[inline]
    pub unsafe fn turboshaft_ctor_2ec3d(this: *mut Self) {
        LoopOptimizationReducer_e641::ctor(this as *mut LoopOptimizationReducer_e641);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_bb6e8(this: *mut Self) {
        LoopOptimizationReducer_e641::dtor(this as *mut LoopOptimizationReducer_e641);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_3bf82(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_8128::Get(Self::Asm::<Assembler_GraphVisitor_8128>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_8128::Get(Self::Asm::<Assembler_GraphVisitor_8128>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_d082>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_f0477(&raw mut (*Self::Asm::<Assembler_GraphVisitor_8128>(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_8128::Get(
                Self::Asm::<Assembler_GraphVisitor_8128>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_8128::Get(
                        Self::Asm::<Assembler_GraphVisitor_8128>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_d082>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_aa8c2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_8128>(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_d082>::ReducePhi_fc53(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_d082>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<LoopPeelingReducer_c5ed> {
    #[inline]
    pub unsafe fn turboshaft_ctor_449d4(this: *mut Self) {
        LoopPeelingReducer_c5ed::ctor(this as *mut LoopPeelingReducer_c5ed);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_2bead(this: *mut Self) {
        LoopPeelingReducer_c5ed::dtor(this as *mut LoopPeelingReducer_c5ed);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_c0429(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_9720::Get(Self::Asm::<Assembler_GraphVisitor_9720>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_9720::Get(Self::Asm::<Assembler_GraphVisitor_9720>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_6aca>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_4950c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9720>(this)).base_GraphVisitor_20bd.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_9720::Get(
                Self::Asm::<Assembler_GraphVisitor_9720>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_9720::Get(
                        Self::Asm::<Assembler_GraphVisitor_9720>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_6aca>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_57ba2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9720>(this)).base_GraphVisitor_20bd.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_6aca>::ReducePhi_64d3(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_6aca>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_c7c87(this: *mut Self) {
        LoopStackCheckElisionReducer::<LateLoadEliminationReducer_9dc1>::turboshaft_ctor_decea(
            this as *mut LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_504f9(this: *mut Self) {
        LoopStackCheckElisionReducer::<LateLoadEliminationReducer_9dc1>::turboshaft_dtor_482d6(
            this as *mut LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_472f8(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_0a00::Get(Self::Asm::<Assembler_GraphVisitor_0a00>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_0a00::Get(Self::Asm::<Assembler_GraphVisitor_0a00>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_dc90>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_c7542(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_0a00::Get(
                Self::Asm::<Assembler_GraphVisitor_0a00>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_0a00::Get(
                        Self::Asm::<Assembler_GraphVisitor_0a00>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_dc90>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_0a938(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0a00>(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_dc90>::ReducePhi_2b6a(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_81049(this: *mut Self) {
        LoopStackCheckElisionReducer::<LoopUnrollingReducer_c2d0>::turboshaft_ctor_0d285(
            this as *mut LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_43a23(this: *mut Self) {
        LoopStackCheckElisionReducer::<LoopUnrollingReducer_c2d0>::turboshaft_dtor_8351a(
            this as *mut LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_413f0(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_5b86::Get(Self::Asm::<Assembler_GraphVisitor_5b86>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_5b86::Get(Self::Asm::<Assembler_GraphVisitor_5b86>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_6f0a>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_bd89a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_5b86>(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_5b86::Get(
                Self::Asm::<Assembler_GraphVisitor_5b86>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_5b86::Get(
                        Self::Asm::<Assembler_GraphVisitor_5b86>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_6f0a>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_579a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_5b86>(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_6f0a>::ReducePhi_6e41(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_6f0a>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<MachineOptimizationReducer_4207> {
    #[inline]
    pub unsafe fn turboshaft_ctor_bc2fa(this: *mut Self) {
        MachineOptimizationReducer_4207::turboshaft_ctor_87a05(this as *mut MachineOptimizationReducer_4207);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_716ef(this: *mut Self) {
        MachineOptimizationReducer_4207::turboshaft_dtor_e70b5(this as *mut MachineOptimizationReducer_4207);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_9f3dd(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_9ab6::Get(Self::Asm::<Assembler_GraphVisitor_9ab6>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_9ab6::Get(Self::Asm::<Assembler_GraphVisitor_9ab6>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_eec5>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_00391(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_9ab6::Get(
                Self::Asm::<Assembler_GraphVisitor_9ab6>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_9ab6::Get(
                        Self::Asm::<Assembler_GraphVisitor_9ab6>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_eec5>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_a2e8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_9ab6>(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_eec5>::ReducePhi_6243(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_eec5>,
            inputs,
            rep,
        )
    }
}

pub type RequiredOptimizationReducer_bb3f =
    RequiredOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5545>>>;

impl RequiredOptimizationReducer_bb3f {
    #[inline]
    pub unsafe fn turboshaft_ctor_e77d2(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_5545>>::turboshaft_ctor_ee4c8(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5545>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_73231(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_5545>>::turboshaft_dtor_117d3(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_5545>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_d05c8(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_7bc5::Get(Self::Asm::<Assembler_GraphVisitor_7bc5>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_7bc5::Get(Self::Asm::<Assembler_GraphVisitor_7bc5>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_5545>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_604b4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7bc5>(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_7bc5::Get(
                Self::Asm::<Assembler_GraphVisitor_7bc5>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_7bc5::Get(
                        Self::Asm::<Assembler_GraphVisitor_7bc5>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_5545>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_afd37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7bc5>(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_5545>::ReducePhi_f7c9(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_5545>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<MachineOptimizationReducer_de0b> {
    #[inline]
    pub unsafe fn turboshaft_ctor_2e4ed(this: *mut Self) {
        MachineOptimizationReducer_de0b::turboshaft_ctor_c6bda(this as *mut MachineOptimizationReducer_de0b);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_d7a76(this: *mut Self) {
        MachineOptimizationReducer_de0b::turboshaft_dtor_9b02a(this as *mut MachineOptimizationReducer_de0b);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_f81c7(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_1865::Get(Self::Asm::<Assembler_GraphVisitor_1865>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_1865::Get(Self::Asm::<Assembler_GraphVisitor_1865>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_8925>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_d8135(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_1865::Get(
                Self::Asm::<Assembler_GraphVisitor_1865>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_1865::Get(
                        Self::Asm::<Assembler_GraphVisitor_1865>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_8925>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_8a991(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_8925>::ReducePhi_b839(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_8925>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<MaglevAssertTypesReducer_48ed> {
    #[inline]
    pub unsafe fn turboshaft_ctor_e7f52(this: *mut Self) {
        MaglevAssertTypesReducer_48ed::ctor(this as *mut MaglevAssertTypesReducer_48ed);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_4a03e(this: *mut Self) {
        MaglevAssertTypesReducer_48ed::dtor(this as *mut MaglevAssertTypesReducer_48ed);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_ba8cb(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_46d9::Get(Self::Asm::<Assembler_GraphVisitor_46d9>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_46d9::Get(Self::Asm::<Assembler_GraphVisitor_46d9>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_15e1::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_ef720(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this))
                        .base_GraphVisitor_d752
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_46d9::Get(
                Self::Asm::<Assembler_GraphVisitor_46d9>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_46d9::Get(
                        Self::Asm::<Assembler_GraphVisitor_46d9>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_15e1::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_015ae(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_15e1::ReducePhi_9310(this as *mut UniformReducerAdapter_15e1, inputs, rep)
    }
}

pub type RequiredOptimizationReducer_7b4c =
    RequiredOptimizationReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>>>;

impl RequiredOptimizationReducer_7b4c {
    #[inline]
    pub unsafe fn turboshaft_ctor_b5bc1(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_ee82>>::turboshaft_ctor_44ca0(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_1c1ca(this: *mut Self) {
        RequiredOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_ee82>>::turboshaft_dtor_144b5(
            this as *mut RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_ddf8e(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_728f::Get(Self::Asm::<Assembler_728f>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_728f::Get(Self::Asm::<Assembler_728f>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_ee82>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_00868(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_728f::Get(Self::Asm::<Assembler_728f>(this), first));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::turboshaft_TryCast_const_1024_c504d::<
                            RttCanonOp,
                            { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                        >(Assembler_728f::Get(Self::Asm::<Assembler_728f>(this), *input));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_ee82>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_20a11(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        RequiredOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_ee82>>::turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_63994(this as *mut RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_ee82>>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<SelectLoweringReducer_4c77> {
    #[inline]
    pub unsafe fn turboshaft_ctor_24e28(this: *mut Self) {
        SelectLoweringReducer_4c77::turboshaft_ctor_0a2e6(this as *mut SelectLoweringReducer_4c77);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_5ace4(this: *mut Self) {
        SelectLoweringReducer_4c77::turboshaft_dtor_3688c(this as *mut SelectLoweringReducer_4c77);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_ae55e(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_bef9::Get(Self::Asm::<Assembler_GraphVisitor_bef9>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_bef9::Get(Self::Asm::<Assembler_GraphVisitor_bef9>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_0cb1>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_5cf78(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_bef9::Get(
                Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_bef9::Get(
                        Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_84565(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index).base;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_0cb1>::ReducePhi_b23c(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_0cb1>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<TypedOptimizationsReducer_5b99> {
    #[inline]
    pub unsafe fn turboshaft_ctor_6da45(this: *mut Self) {
        TypedOptimizationsReducer_5b99::ctor(this as *mut TypedOptimizationsReducer_5b99);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_29bd2(this: *mut Self) {
        TypedOptimizationsReducer_5b99::dtor(this as *mut TypedOptimizationsReducer_5b99);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_91b8c(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_c1bf::Get(Self::Asm::<Assembler_GraphVisitor_c1bf>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_c1bf::Get(Self::Asm::<Assembler_GraphVisitor_c1bf>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_27fa5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c1bf>(this)).base_GraphVisitor_f483.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_c1bf::Get(
                Self::Asm::<Assembler_GraphVisitor_c1bf>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_c1bf::Get(
                        Self::Asm::<Assembler_GraphVisitor_c1bf>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducer_511d>>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_7e093(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c1bf>(this)).base_GraphVisitor_f483.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<TypeInferenceReducer<EmitProjectionReducer_511d>>::ReducePhi_ec05(
            this as *mut UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducer_511d>>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<WasmInJSInliningReducer_25a5> {
    #[inline]
    pub unsafe fn turboshaft_ctor_20dac(this: *mut Self) {
        WasmInJSInliningReducer_25a5::ctor(this as *mut WasmInJSInliningReducer_25a5);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_b2ef7(this: *mut Self) {
        WasmInJSInliningReducer_25a5::dtor(this as *mut WasmInJSInliningReducer_25a5);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_14182(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_242c::Get(Self::Asm::<Assembler_GraphVisitor_242c>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_242c::Get(Self::Asm::<Assembler_GraphVisitor_242c>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_0d5c>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_3e4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_242c::Get(
                Self::Asm::<Assembler_GraphVisitor_242c>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_242c::Get(
                        Self::Asm::<Assembler_GraphVisitor_242c>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<ValueNumberingReducer_0d5c>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_dc74b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_0d5c>::ReducePhi_9868(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_d002d(this: *mut Self) {
        WasmLoadEliminationReducer::<WasmGCTypedOptimizationReducer_50fe>::turboshaft_ctor_35b3b(
            this as *mut WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_639ef(this: *mut Self) {
        WasmLoadEliminationReducer::<WasmGCTypedOptimizationReducer_50fe>::turboshaft_dtor_0b799(
            this as *mut WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_60de4(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_a13d::Get(Self::Asm::<Assembler_GraphVisitor_a13d>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_a13d::Get(Self::Asm::<Assembler_GraphVisitor_a13d>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_5133::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_a2d1c(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this))
                        .base_GraphVisitor_2eb8
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_a13d::Get(
                Self::Asm::<Assembler_GraphVisitor_a13d>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_a13d::Get(
                        Self::Asm::<Assembler_GraphVisitor_a13d>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_5133::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_59b17(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a13d>(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_5133::ReducePhi_67cd(this as *mut UniformReducerAdapter_5133, inputs, rep)
    }
}

pub type RequiredOptimizationReducer_cdde =
    RequiredOptimizationReducer<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer_3688>>>;

impl RequiredOptimizationReducer_cdde {
    #[inline]
    pub unsafe fn turboshaft_ctor_077fe(this: *mut Self) {
        WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_ctor_00755(
            this as *mut WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer_3688>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_55e74(this: *mut Self) {
        WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_dtor_a0605(
            this as *mut WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer_3688>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_ecc7a(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_c47c::Get(Self::Asm::<Assembler_GraphVisitor_c47c>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_c47c::Get(Self::Asm::<Assembler_GraphVisitor_c47c>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_7a08::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_255a8(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this))
                        .base_GraphVisitor_f667
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_c47c::Get(
                Self::Asm::<Assembler_GraphVisitor_c47c>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_c47c::Get(
                        Self::Asm::<Assembler_GraphVisitor_c47c>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer_3688>>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_da6c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_c47c>(this)).base_GraphVisitor_f667.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index).base;
            }
        }
        UniformReducerAdapter_7a08::ReducePhi_23f7(this as *mut UniformReducerAdapter_7a08, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_5c543(this: *mut Self) {
        WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::turboshaft_ctor_67627(
            this as *mut WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_ab4e7(this: *mut Self) {
        WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::turboshaft_dtor_dc55f(
            this as *mut WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_8b45f(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_bef9::Get(Self::Asm::<Assembler_GraphVisitor_bef9>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_bef9::Get(Self::Asm::<Assembler_GraphVisitor_bef9>(this), *input),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<ValueNumberingReducer_0cb1>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_5cf78(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_bef9::Get(
                Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_bef9::Get(
                        Self::Asm::<Assembler_GraphVisitor_bef9>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return WasmLoweringReducer::<StringEscapeAnalysisReducer_6c3f>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_84565(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index).base;
            }
        }
        RequiredOptimizationReducer::<SelectLoweringReducer_4c77>::turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_ae55e(this as *mut RequiredOptimizationReducer<SelectLoweringReducer_4c77>, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmRevecReducer_77c2> {
    #[inline]
    pub unsafe fn turboshaft_ctor_b6ae8(this: *mut Self) {
        WasmRevecReducer_77c2::ctor(this as *mut WasmRevecReducer_77c2);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_9e5c3(this: *mut Self) {
        WasmRevecReducer_77c2::dtor(this as *mut WasmRevecReducer_77c2);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_e76c2(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_WasmRevecReducer::Get(
                    Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_WasmRevecReducer::Get(
                            Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter::<EmitProjectionReducer_aeb9>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_ef02a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this)).base_GraphVisitor_17cd.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_WasmRevecReducer::Get(
                Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_WasmRevecReducer::Get(
                        Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter::<EmitProjectionReducer_aeb9>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_91a26(&raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmRevecReducer>(this)).base_GraphVisitor_17cd.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<EmitProjectionReducer_aeb9>::ReducePhi_a20c(
            this as *mut UniformReducerAdapter<EmitProjectionReducer_aeb9>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<WasmShuffleReducer_c6d1> {
    #[inline]
    pub unsafe fn turboshaft_ctor_c46b9(this: *mut Self) {
        WasmShuffleReducer_c6d1::ctor(this as *mut WasmShuffleReducer_c6d1);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_28c65(this: *mut Self) {
        WasmShuffleReducer_c6d1::dtor(this as *mut WasmShuffleReducer_c6d1);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_87b3a(
        this: *mut Self,
        inputs: base_Vector_d161b<OpIndex>,
        rep: RegisterRepresentation,
    ) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs = true;
        let range_1 = inputs.SubVectorFrom(1);
        for input in rt::each(range_1.begin(), range_1.end()) {
            if (*input).op_ne(first) {
                same_inputs = false;
                break;
            }
        }
        if same_inputs {
            return first;
        }
        'no_change: {
            let first_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                Assembler_GraphVisitor_WasmShuffleReducer::Get(
                    Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_WasmShuffleReducer::Get(
                            Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
                            *input,
                        ),
                    );
                    if !(!maybe_constant.is_null() && ConstantOp::op_eq(maybe_constant, first_constant)) {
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
                return UniformReducerAdapter_c9da::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_6c9c4(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this))
                        .base_GraphVisitor_1be8
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_WasmShuffleReducer::Get(
                Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_WasmShuffleReducer::Get(
                        Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this),
                        *input,
                    ));
                    if !(!maybe_rtt.is_null()
                        && RttCanonOp::rtts(maybe_rtt).base.op_eq(RttCanonOp::rtts(first_rtt).base)
                        && (*maybe_rtt).type_index.op_eq((*first_rtt).type_index))
                    {
                        break 'no_change;
                    }
                }
                // If all of the predecessors are the same RttCanon, then we re-emit this
                // RttCanon rather than emitting a Phi. This helps the subsequent
                // phases (in particular, `WasmGCTypedOptimizationReducer`) to resolve the
                // type index corresponding to an RttCanon.
                // Note: this relies on all RttCanons having the same `rtts()` input,
                // which is the case due to instance field caching during graph
                // generation.
                // TODO(manoskouk): Can we generalize these two (and possibly more) cases?
                return UniformReducerAdapter_c9da::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_03ffa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_WasmShuffleReducer>(this)).base_GraphVisitor_1be8.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_c9da::ReducePhi_68be(this as *mut UniformReducerAdapter_c9da, inputs, rep)
    }
}

impl<Next: Copy> RequiredOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }
}
