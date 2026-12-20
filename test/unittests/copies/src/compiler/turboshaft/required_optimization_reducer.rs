// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::base_Vector_d161b;
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer, EmitProjectionReducer_1d92, EmitProjectionReducer_2ea3, EmitProjectionReducer_31bb,
    EmitProjectionReducer_3397, EmitProjectionReducer_4497, EmitProjectionReducer_5868, EmitProjectionReducer_6235,
    EmitProjectionReducer_6aec, EmitProjectionReducer_89b7, EmitProjectionReducer_a2c5, EmitProjectionReducer_a72d,
    EmitProjectionReducer_c39a, EmitProjectionReducer_dbf2,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::turboshaft_LateLoadEliminationReducer_5058f;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{ConstantOp, Operation, OperationT, RttCanonOp, opcode_};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::{
    RequiredOptimizationReducer, RequiredOptimizationReducer_475a,
};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapter_0981, UniformReducerAdapter_09ef, UniformReducerAdapter_1313,
    UniformReducerAdapter_1add, UniformReducerAdapter_1d3d, UniformReducerAdapter_45ad, UniformReducerAdapter_81df,
    UniformReducerAdapter_898c, UniformReducerAdapter_8c77, UniformReducerAdapter_97a1, UniformReducerAdapter_c8d0,
    UniformReducerAdapter_cbd2, UniformReducerAdapter_ef05,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_04bb, Assembler_GraphVisitor_1320, Assembler_GraphVisitor_4f84,
    Assembler_GraphVisitor_79d5, Assembler_GraphVisitor_7f3a, Assembler_GraphVisitor_LoopPeelingReducer,
    Assembler_GraphVisitor_accf, Assembler_GraphVisitor_d259, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
    Assembler_GraphVisitor_f472, Assembler_GraphVisitor_f4d1, Assembler_GraphVisitor_fe30, Assembler_VariableReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_ec23;

impl RequiredOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer_a72d>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_19afc(this: *mut Self) {
        BranchEliminationReducer::<EmitProjectionReducer_a72d>::turboshaft_ctor_fd354(
            this as *mut BranchEliminationReducer<EmitProjectionReducer_a72d>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_fae7e(this: *mut Self) {
        BranchEliminationReducer::<EmitProjectionReducer_a72d>::turboshaft_dtor_fa377(
            this as *mut BranchEliminationReducer<EmitProjectionReducer_a72d>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_7da92(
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
                Assembler_GraphVisitor_d67f::Get(Self::Asm::<Assembler_GraphVisitor_d67f>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_d67f::Get(Self::Asm::<Assembler_GraphVisitor_d67f>(this), *input),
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
                return UniformReducerAdapter_45ad::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_e33e9(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this))
                        .base_GraphVisitor_cea6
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
            >(Assembler_GraphVisitor_d67f::Get(
                Self::Asm::<Assembler_GraphVisitor_d67f>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_d67f::Get(
                        Self::Asm::<Assembler_GraphVisitor_d67f>(this),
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
                return UniformReducerAdapter_45ad::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_7e27a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d67f>(this)).base_GraphVisitor_cea6.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_45ad::ReducePhi_9d81(this as *mut UniformReducerAdapter_45ad, inputs, rep)
    }
}

impl RequiredOptimizationReducer_475a {
    #[inline]
    pub unsafe fn turboshaft_ctor_ee6e3(this: *mut Self) {
        BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::turboshaft_ctor_1efdb(
            this as *mut BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_f25a7(this: *mut Self) {
        BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::turboshaft_dtor_9476e(
            this as *mut BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_ff768(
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
                Assembler_GraphVisitor_edd0::Get(Self::Asm::<Assembler_GraphVisitor_edd0>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_edd0::Get(Self::Asm::<Assembler_GraphVisitor_edd0>(this), *input),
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
                return UniformReducerAdapter_cbd2::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_6f43b(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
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
            >(Assembler_GraphVisitor_edd0::Get(
                Self::Asm::<Assembler_GraphVisitor_edd0>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_edd0::Get(
                        Self::Asm::<Assembler_GraphVisitor_edd0>(this),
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
                return UniformReducerAdapter_cbd2::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_7e544(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_cbd2::ReducePhi_0a72(this as *mut UniformReducerAdapter_cbd2, inputs, rep)
    }
}

impl RequiredOptimizationReducer<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_f6e85(this: *mut Self) {
        DeadCodeEliminationReducer::<EmitProjectionReducer_6aec>::turboshaft_ctor_d83d7(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducer_6aec>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_791de(this: *mut Self) {
        DeadCodeEliminationReducer::<EmitProjectionReducer_6aec>::turboshaft_dtor_76372(
            this as *mut DeadCodeEliminationReducer<EmitProjectionReducer_6aec>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_eb87f(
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
                Assembler_GraphVisitor_1320::Get(Self::Asm::<Assembler_GraphVisitor_1320>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_1320::Get(Self::Asm::<Assembler_GraphVisitor_1320>(this), *input),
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
                return UniformReducerAdapter::<EmitProjectionReducer_6aec>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_d12dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1320>(this)).base_GraphVisitor_a699.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_1320::Get(
                Self::Asm::<Assembler_GraphVisitor_1320>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_1320::Get(
                        Self::Asm::<Assembler_GraphVisitor_1320>(this),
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
                return UniformReducerAdapter::<EmitProjectionReducer_6aec>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_445d2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1320>(this)).base_GraphVisitor_a699.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<EmitProjectionReducer_6aec>::ReducePhi_0b58(
            this as *mut UniformReducerAdapter<EmitProjectionReducer_6aec>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_25d9e(this: *mut Self) {
        DuplicationOptimizationReducer::<EmitProjectionReducer_1d92>::turboshaft_ctor_43a3a(
            this as *mut DuplicationOptimizationReducer<EmitProjectionReducer_1d92>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_3638e(this: *mut Self) {
        DuplicationOptimizationReducer::<EmitProjectionReducer_1d92>::turboshaft_dtor_28e50(
            this as *mut DuplicationOptimizationReducer<EmitProjectionReducer_1d92>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_ca2fa(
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
                Assembler_GraphVisitor_7f3a::Get(Self::Asm::<Assembler_GraphVisitor_7f3a>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_7f3a::Get(Self::Asm::<Assembler_GraphVisitor_7f3a>(this), *input),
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
                return UniformReducerAdapter_ef05::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_7f270(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this))
                        .base_GraphVisitor_2609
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
            >(Assembler_GraphVisitor_7f3a::Get(
                Self::Asm::<Assembler_GraphVisitor_7f3a>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_7f3a::Get(
                        Self::Asm::<Assembler_GraphVisitor_7f3a>(this),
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
                return UniformReducerAdapter_ef05::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_d8b98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_7f3a>(this)).base_GraphVisitor_2609.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_ef05::ReducePhi_1563(this as *mut UniformReducerAdapter_ef05, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer_dbf2> {
    #[inline]
    pub unsafe fn turboshaft_ctor_0a2de(this: *mut Self) {
        EmitProjectionReducer_dbf2::turboshaft_ctor_7de77(this as *mut EmitProjectionReducer_dbf2);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_4d23b(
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
                Assembler_VariableReducer::Get(Self::Asm::<Assembler_VariableReducer>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_VariableReducer::Get(Self::Asm::<Assembler_VariableReducer>(this), *input),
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
                return UniformReducerAdapter_0981::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_c7ab8(
                    &raw mut (*Self::Asm::<Assembler_VariableReducer>(this)).base_VariableReducer_c677.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt =
                Operation::turboshaft_TryCast_const_1024_c504d::<
                    RttCanonOp,
                    { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                >(Assembler_VariableReducer::Get(Self::Asm::<Assembler_VariableReducer>(this), first));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_VariableReducer::Get(
                        Self::Asm::<Assembler_VariableReducer>(this),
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
                return UniformReducerAdapter_0981::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_213f8(&raw mut (*Self::Asm::<Assembler_VariableReducer>(this)).base_VariableReducer_c677.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_0981::ReducePhi_9055(this as *mut UniformReducerAdapter_0981, inputs, rep)
    }
}

impl RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_c194>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_32c0d(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_c194>::turboshaft_ctor_5a029(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_c194>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_579f7(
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
                Assembler_GraphVisitor_f4d1::Get(Self::Asm::<Assembler_GraphVisitor_f4d1>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_f4d1::Get(Self::Asm::<Assembler_GraphVisitor_f4d1>(this), *input),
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
                return UniformReducerAdapter::<ValueNumberingReducer_c194>::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_1c6ea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f4d1>(this)).base_GraphVisitor_4e79.base.base.base.base.base, (*first_constant).kind, (*first_constant).storage);
            }
            let first_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                RttCanonOp,
                { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
            >(Assembler_GraphVisitor_f4d1::Get(
                Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_f4d1::Get(
                        Self::Asm::<Assembler_GraphVisitor_f4d1>(this),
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
                return UniformReducerAdapter::<ValueNumberingReducer_c194>::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_e6683(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f4d1>(this)).base_GraphVisitor_4e79.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_c194>::ReducePhi_18cb(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_c194>,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_71471(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer_3397>::turboshaft_ctor_ae270(
            this as *mut InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_d010e(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer_3397>::turboshaft_dtor_bc2c9(
            this as *mut InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_2e0e4(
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
                Assembler_GraphVisitor_f472::Get(Self::Asm::<Assembler_GraphVisitor_f472>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_f472::Get(Self::Asm::<Assembler_GraphVisitor_f472>(this), *input),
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
                return UniformReducerAdapter_898c::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_3eca2(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_f472>(this))
                        .base_GraphVisitor_2a23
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
            >(Assembler_GraphVisitor_f472::Get(
                Self::Asm::<Assembler_GraphVisitor_f472>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_f472::Get(
                        Self::Asm::<Assembler_GraphVisitor_f472>(this),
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
                return UniformReducerAdapter_898c::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_36d64(&raw mut (*Self::Asm::<Assembler_GraphVisitor_f472>(this)).base_GraphVisitor_2a23.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_898c::ReducePhi_4388(this as *mut UniformReducerAdapter_898c, inputs, rep)
    }
}

impl RequiredOptimizationReducer<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_11571(this: *mut Self) {
        turboshaft_LateLoadEliminationReducer_5058f::<EmitProjectionReducer_6235>::turboshaft_ctor_9c40c(
            this as *mut turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_980d3(this: *mut Self) {
        turboshaft_LateLoadEliminationReducer_5058f::<EmitProjectionReducer_6235>::turboshaft_dtor_4ce13(
            this as *mut turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_52867(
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
                Assembler_GraphVisitor_accf::Get(Self::Asm::<Assembler_GraphVisitor_accf>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_accf::Get(Self::Asm::<Assembler_GraphVisitor_accf>(this), *input),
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
                return UniformReducerAdapter_c8d0::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_3619c(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this))
                        .base_GraphVisitor_a230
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
            >(Assembler_GraphVisitor_accf::Get(
                Self::Asm::<Assembler_GraphVisitor_accf>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_accf::Get(
                        Self::Asm::<Assembler_GraphVisitor_accf>(this),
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
                return UniformReducerAdapter_c8d0::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_b6bb5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_accf>(this)).base_GraphVisitor_a230.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_c8d0::ReducePhi_3e9d(this as *mut UniformReducerAdapter_c8d0, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_51d5c(this: *mut Self) {
        LoadStoreSimplificationReducer::<EmitProjectionReducer_5868>::turboshaft_ctor_2bd7c(
            this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer_5868>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_526e5(this: *mut Self) {
        LoadStoreSimplificationReducer::<EmitProjectionReducer_5868>::turboshaft_dtor_8b563(
            this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer_5868>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_c6bf8(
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
                Assembler_GraphVisitor_fe30::Get(Self::Asm::<Assembler_GraphVisitor_fe30>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_fe30::Get(Self::Asm::<Assembler_GraphVisitor_fe30>(this), *input),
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
                return UniformReducerAdapter_1313::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_474dd(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this))
                        .base_GraphVisitor_3294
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
            >(Assembler_GraphVisitor_fe30::Get(
                Self::Asm::<Assembler_GraphVisitor_fe30>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_fe30::Get(
                        Self::Asm::<Assembler_GraphVisitor_fe30>(this),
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
                return UniformReducerAdapter_1313::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_33151(&raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this)).base_GraphVisitor_3294.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_1313::ReducePhi_63a3(this as *mut UniformReducerAdapter_1313, inputs, rep)
    }
}

impl RequiredOptimizationReducer<LoopPeelingReducer_ec23> {
    #[inline]
    pub unsafe fn turboshaft_ctor_1094d(this: *mut Self) {
        LoopPeelingReducer_ec23::ctor(this as *mut LoopPeelingReducer_ec23);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_a521b(this: *mut Self) {
        LoopPeelingReducer_ec23::dtor(this as *mut LoopPeelingReducer_ec23);
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_70206(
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
                Assembler_GraphVisitor_LoopPeelingReducer::Get(
                    Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
                    first,
                ),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_LoopPeelingReducer::Get(
                            Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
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
                return UniformReducerAdapter_1add::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_0901b(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this))
                        .base_GraphVisitor_d639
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
            >(Assembler_GraphVisitor_LoopPeelingReducer::Get(
                Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_LoopPeelingReducer::Get(
                        Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this),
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
                return UniformReducerAdapter_1add::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_3bdbc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_LoopPeelingReducer>(this)).base_GraphVisitor_d639.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_1add::ReducePhi_7af5(this as *mut UniformReducerAdapter_1add, inputs, rep)
    }
}

impl RequiredOptimizationReducer<MachineLoweringReducer<EmitProjectionReducer_4497>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_c9169(this: *mut Self) {
        MachineLoweringReducer::<EmitProjectionReducer_4497>::turboshaft_ctor_22789(
            this as *mut MachineLoweringReducer<EmitProjectionReducer_4497>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_18960(this: *mut Self) {
        MachineLoweringReducer::<EmitProjectionReducer_4497>::turboshaft_dtor_df7d6(
            this as *mut MachineLoweringReducer<EmitProjectionReducer_4497>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_b5609(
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
                Assembler_GraphVisitor_04bb::Get(Self::Asm::<Assembler_GraphVisitor_04bb>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_04bb::Get(Self::Asm::<Assembler_GraphVisitor_04bb>(this), *input),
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
                return UniformReducerAdapter_97a1::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_7bfc2(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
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
            >(Assembler_GraphVisitor_04bb::Get(
                Self::Asm::<Assembler_GraphVisitor_04bb>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_04bb::Get(
                        Self::Asm::<Assembler_GraphVisitor_04bb>(this),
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
                return UniformReducerAdapter_97a1::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_1ed25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_97a1::ReducePhi_a89c(this as *mut UniformReducerAdapter_97a1, inputs, rep)
    }
}

impl RequiredOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer_c39a>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_d991e(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer_c39a>::turboshaft_ctor_e3233(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer_c39a>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_cafe3(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer_c39a>::turboshaft_dtor_407ff(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer_c39a>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_ac897(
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
                Assembler_GraphVisitor_01e4::Get(Self::Asm::<Assembler_GraphVisitor_01e4>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_01e4::Get(Self::Asm::<Assembler_GraphVisitor_01e4>(this), *input),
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
                return UniformReducerAdapter_8c77::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_a1eb8(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                        .base_GraphVisitor_161e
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
            >(Assembler_GraphVisitor_01e4::Get(
                Self::Asm::<Assembler_GraphVisitor_01e4>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_01e4::Get(
                        Self::Asm::<Assembler_GraphVisitor_01e4>(this),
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
                return UniformReducerAdapter_8c77::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_96b57(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_8c77::ReducePhi_dcf9(this as *mut UniformReducerAdapter_8c77, inputs, rep)
    }
}

impl RequiredOptimizationReducer<SelectLoweringReducer<EmitProjectionReducer_31bb>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_f2cdb(this: *mut Self) {
        SelectLoweringReducer::<EmitProjectionReducer_31bb>::turboshaft_ctor_6fa00(
            this as *mut SelectLoweringReducer<EmitProjectionReducer_31bb>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_94da8(this: *mut Self) {
        SelectLoweringReducer::<EmitProjectionReducer_31bb>::turboshaft_dtor_1b3b8(
            this as *mut SelectLoweringReducer<EmitProjectionReducer_31bb>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_9c545(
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
                Assembler_GraphVisitor_4f84::Get(Self::Asm::<Assembler_GraphVisitor_4f84>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_4f84::Get(Self::Asm::<Assembler_GraphVisitor_4f84>(this), *input),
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
                return UniformReducerAdapter_1d3d::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_d4cff(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this))
                        .base_GraphVisitor_f4f1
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
            >(Assembler_GraphVisitor_4f84::Get(
                Self::Asm::<Assembler_GraphVisitor_4f84>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_4f84::Get(
                        Self::Asm::<Assembler_GraphVisitor_4f84>(this),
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
                return UniformReducerAdapter_1d3d::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_8671a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_4f84>(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_1d3d::ReducePhi_ca9a(this as *mut UniformReducerAdapter_1d3d, inputs, rep)
    }
}

impl RequiredOptimizationReducer<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_0a77e(this: *mut Self) {
        StoreStoreEliminationReducer::<EmitProjectionReducer_89b7>::turboshaft_ctor_abdba(
            this as *mut StoreStoreEliminationReducer<EmitProjectionReducer_89b7>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_affa0(this: *mut Self) {
        StoreStoreEliminationReducer::<EmitProjectionReducer_89b7>::turboshaft_dtor_b199d(
            this as *mut StoreStoreEliminationReducer<EmitProjectionReducer_89b7>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_e77b6(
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
                Assembler_GraphVisitor_79d5::Get(Self::Asm::<Assembler_GraphVisitor_79d5>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_79d5::Get(Self::Asm::<Assembler_GraphVisitor_79d5>(this), *input),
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
                return UniformReducerAdapter_81df::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_6d9f1(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_79d5>(this))
                        .base_GraphVisitor_eef9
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
            >(Assembler_GraphVisitor_79d5::Get(
                Self::Asm::<Assembler_GraphVisitor_79d5>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_79d5::Get(
                        Self::Asm::<Assembler_GraphVisitor_79d5>(this),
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
                return UniformReducerAdapter_81df::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_a1a90(&raw mut (*Self::Asm::<Assembler_GraphVisitor_79d5>(this)).base_GraphVisitor_eef9.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_81df::ReducePhi_c3dd(this as *mut UniformReducerAdapter_81df, inputs, rep)
    }
}

impl RequiredOptimizationReducer<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_2f511(this: *mut Self) {
        WasmLoadEliminationReducer::<EmitProjectionReducer_a2c5>::turboshaft_ctor_0daf0(
            this as *mut WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_e41cf(this: *mut Self) {
        WasmLoadEliminationReducer::<EmitProjectionReducer_a2c5>::turboshaft_dtor_59b09(
            this as *mut WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_0b73d(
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
                Assembler_GraphVisitor_d259::Get(Self::Asm::<Assembler_GraphVisitor_d259>(this), first),
            );
            if !first_constant.is_null() {
                let range_2 = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
                        Assembler_GraphVisitor_d259::Get(Self::Asm::<Assembler_GraphVisitor_d259>(this), *input),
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
                return UniformReducerAdapter_09ef::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_79de1(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this))
                        .base_GraphVisitor_4c4c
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
            >(Assembler_GraphVisitor_d259::Get(
                Self::Asm::<Assembler_GraphVisitor_d259>(this),
                first,
            ));
            if !first_rtt.is_null() {
                let range_3 = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::turboshaft_TryCast_const_1024_c504d::<
                        RttCanonOp,
                        { OperationT::<RttCanonOp>::turboshaft_opcode_6232a },
                    >(Assembler_GraphVisitor_d259::Get(
                        Self::Asm::<Assembler_GraphVisitor_d259>(this),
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
                return UniformReducerAdapter_09ef::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_5008f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_d259>(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base, RttCanonOp::rtts(first_rtt), (*first_rtt).type_index);
            }
        }
        UniformReducerAdapter_09ef::ReducePhi_0c5c(this as *mut UniformReducerAdapter_09ef, inputs, rep)
    }
}
