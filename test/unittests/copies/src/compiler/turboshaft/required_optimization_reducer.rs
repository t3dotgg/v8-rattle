// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::Vector_const_OpIndex;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{ConstantOp, Operation, RttCanonOp};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_04bb, Assembler_GraphVisitor_1320, Assembler_GraphVisitor_4f84,
    Assembler_GraphVisitor_79d5, Assembler_GraphVisitor_7f3a, Assembler_GraphVisitor_LoopPeelingReducer,
    Assembler_GraphVisitor_accf, Assembler_GraphVisitor_d259, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
    Assembler_GraphVisitor_f472, Assembler_GraphVisitor_f4d1, Assembler_GraphVisitor_fe30, Assembler_VariableReducer,
    EmitProjectionReducer_aef4, EmitProjectionReducer_dbf2,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer_2711, BranchEliminationReducer_6d30,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer_8db1;
use crate::test_::unittests::copies::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer_aef3;
use crate::test_::unittests::copies::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer_6180;
use crate::test_::unittests::copies::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_4396;
use crate::test_::unittests::copies::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer_7f97;
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_ec23;
use crate::test_::unittests::copies::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer_636c;
use crate::test_::unittests::copies::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_9b84;
use crate::test_::unittests::copies::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer_2c4d;
use crate::test_::unittests::copies::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer_9812;
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_0981, UniformReducerAdapter_09ef, UniformReducerAdapter_1313, UniformReducerAdapter_1add,
    UniformReducerAdapter_1d3d, UniformReducerAdapter_45ad, UniformReducerAdapter_81df, UniformReducerAdapter_898c,
    UniformReducerAdapter_8c77, UniformReducerAdapter_96cf, UniformReducerAdapter_97a1, UniformReducerAdapter_c8d0,
    UniformReducerAdapter_ca78, UniformReducerAdapter_cbd2, UniformReducerAdapter_ef05,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer_d31f;

// The RequiredOptimizationReducer performs reductions that might be needed for
// correctness, because instruction selection or other reducers rely on it. In
// particular, we have the following dependencies:
//   - VariableReducer can introduce phi nodes for call target constants, which
//     have to be reduced in order for instruction selection to detect the call
//     target. So we have to run RequiredOptimizationReducer at least once after
//     every occurence of VariableReducer.
//   - Loop peeling/unrolling can introduce phi nodes for RttCanons, which have
//     to be reduced to aid `WasmGCTypedOptimizationReducer` resolve type
//     indices corresponding to RttCanons.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_7a1c {
    pub base: BranchEliminationReducer_2711,
}

impl RequiredOptimizationReducer_7a1c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BranchEliminationReducer_2711::ctor(this as *mut BranchEliminationReducer_2711);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BranchEliminationReducer_2711::dtor(this as *mut BranchEliminationReducer_2711);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_475a {
    pub base: BranchEliminationReducer_6d30,
}

impl RequiredOptimizationReducer_475a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BranchEliminationReducer_6d30::ctor(this as *mut BranchEliminationReducer_6d30);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BranchEliminationReducer_6d30::dtor(this as *mut BranchEliminationReducer_6d30);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_345a {
    pub base: DeadCodeEliminationReducer_8db1,
}

impl RequiredOptimizationReducer_345a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationReducer_8db1::ctor(this as *mut DeadCodeEliminationReducer_8db1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeadCodeEliminationReducer_8db1::dtor(this as *mut DeadCodeEliminationReducer_8db1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_ca4b {
    pub base: DuplicationOptimizationReducer_aef3,
}

impl RequiredOptimizationReducer_ca4b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducer_aef3::ctor(this as *mut DuplicationOptimizationReducer_aef3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducer_aef3::dtor(this as *mut DuplicationOptimizationReducer_aef3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_d636 {
    pub base: EmitProjectionReducer_dbf2,
}

impl RequiredOptimizationReducer_d636 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_dbf2::ctor(this as *mut EmitProjectionReducer_dbf2); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_dbf2::dtor(this as *mut EmitProjectionReducer_dbf2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_fc71 {
    pub base: EmitProjectionReducer_aef4,
}

impl RequiredOptimizationReducer_fc71 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_aef4::ctor(this as *mut EmitProjectionReducer_aef4); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_aef4::dtor(this as *mut EmitProjectionReducer_aef4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_9a15 {
    pub base: InstructionSelectionNormalizationReducer_6180,
}

impl RequiredOptimizationReducer_9a15 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_6180::ctor(this as *mut InstructionSelectionNormalizationReducer_6180);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_6180::dtor(this as *mut InstructionSelectionNormalizationReducer_6180);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_c2fc {
    pub base: LateLoadEliminationReducer_4396,
}

impl RequiredOptimizationReducer_c2fc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducer_4396::ctor(this as *mut LateLoadEliminationReducer_4396);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducer_4396::dtor(this as *mut LateLoadEliminationReducer_4396);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_6447 {
    pub base: LoadStoreSimplificationReducer_7f97,
}

impl RequiredOptimizationReducer_6447 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadStoreSimplificationReducer_7f97::ctor(this as *mut LoadStoreSimplificationReducer_7f97);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoadStoreSimplificationReducer_7f97::dtor(this as *mut LoadStoreSimplificationReducer_7f97);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_24d0 {
    pub base: LoopPeelingReducer_ec23,
}

impl RequiredOptimizationReducer_24d0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { LoopPeelingReducer_ec23::ctor(this as *mut LoopPeelingReducer_ec23); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingReducer_ec23::dtor(this as *mut LoopPeelingReducer_ec23); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_2a50 {
    pub base: MachineLoweringReducer_636c,
}

impl RequiredOptimizationReducer_2a50 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { MachineLoweringReducer_636c::ctor(this as *mut MachineLoweringReducer_636c); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineLoweringReducer_636c::dtor(this as *mut MachineLoweringReducer_636c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_e8e6 {
    pub base: MachineOptimizationReducer_9b84,
}

impl RequiredOptimizationReducer_e8e6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_9b84::ctor(this as *mut MachineOptimizationReducer_9b84);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOptimizationReducer_9b84::dtor(this as *mut MachineOptimizationReducer_9b84);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_7120 {
    pub base: SelectLoweringReducer_2c4d,
}

impl RequiredOptimizationReducer_7120 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { SelectLoweringReducer_2c4d::ctor(this as *mut SelectLoweringReducer_2c4d); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SelectLoweringReducer_2c4d::dtor(this as *mut SelectLoweringReducer_2c4d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_879c {
    pub base: StoreStoreEliminationReducer_9812,
}

impl RequiredOptimizationReducer_879c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StoreStoreEliminationReducer_9812::ctor(this as *mut StoreStoreEliminationReducer_9812);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StoreStoreEliminationReducer_9812::dtor(this as *mut StoreStoreEliminationReducer_9812);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_00a5 {
    pub base: WasmLoadEliminationReducer_d31f,
}

impl RequiredOptimizationReducer_00a5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducer_d31f::ctor(this as *mut WasmLoadEliminationReducer_d31f);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducer_d31f::dtor(this as *mut WasmLoadEliminationReducer_d31f);
    }
}

impl RequiredOptimizationReducer_7a1c {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_d67f {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_d67f
    }
}

impl RequiredOptimizationReducer_475a {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_edd0 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_edd0
    }
}

impl RequiredOptimizationReducer_345a {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_1320 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_1320
    }
}

impl RequiredOptimizationReducer_ca4b {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_7f3a {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_7f3a
    }
}

impl RequiredOptimizationReducer_d636 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_VariableReducer {
        (this as *mut u8).sub(32) as *mut Assembler_VariableReducer
    }
}

impl RequiredOptimizationReducer_fc71 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_f4d1 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_f4d1
    }
}

impl RequiredOptimizationReducer_9a15 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_f472 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_f472
    }
}

impl RequiredOptimizationReducer_c2fc {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_accf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_accf
    }
}

impl RequiredOptimizationReducer_6447 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_fe30 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_fe30
    }
}

impl RequiredOptimizationReducer_24d0 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_LoopPeelingReducer {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_LoopPeelingReducer
    }
}

impl RequiredOptimizationReducer_2a50 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_04bb {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_04bb
    }
}

impl RequiredOptimizationReducer_e8e6 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_01e4 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_01e4
    }
}

impl RequiredOptimizationReducer_7120 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_4f84 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_4f84
    }
}

impl RequiredOptimizationReducer_879c {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_79d5 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_79d5
    }
}

impl RequiredOptimizationReducer_00a5 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_d259 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_d259
    }
}

impl RequiredOptimizationReducer_7a1c {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_d67f::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_d67f::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_45ad::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_d67f::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_d67f::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_45ad::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cea6.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_45ad::ReducePhi_9d81(this as *mut UniformReducerAdapter_45ad, inputs, rep)
    }
}

impl RequiredOptimizationReducer_475a {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_edd0::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_edd0::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_cbd2::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_edd0::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_edd0::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_cbd2::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_cbd2::ReducePhi_0a72(this as *mut UniformReducerAdapter_cbd2, inputs, rep)
    }
}

impl RequiredOptimizationReducer_345a {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_1320::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_1320::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_ca78::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_a699.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_1320::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_1320::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_ca78::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_a699.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_ca78::ReducePhi_0b58(this as *mut UniformReducerAdapter_ca78, inputs, rep)
    }
}

impl RequiredOptimizationReducer_ca4b {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_7f3a::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_7f3a::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_ef05::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2609.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_7f3a::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_7f3a::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_ef05::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2609.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_ef05::ReducePhi_1563(this as *mut UniformReducerAdapter_ef05, inputs, rep)
    }
}

impl RequiredOptimizationReducer_d636 {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_VariableReducer::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_VariableReducer::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_0981::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_VariableReducer_c677.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_VariableReducer::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_VariableReducer::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_0981::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_VariableReducer_c677.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_0981::ReducePhi_9055(this as *mut UniformReducerAdapter_0981, inputs, rep)
    }
}

impl RequiredOptimizationReducer_fc71 {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_96cf::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4e79.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_f4d1::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_96cf::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4e79.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_96cf::ReducePhi_18cb(this as *mut UniformReducerAdapter_96cf, inputs, rep)
    }
}

impl RequiredOptimizationReducer_9a15 {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_f472::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_f472::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_898c::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2a23.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_f472::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_f472::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_898c::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2a23.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_898c::ReducePhi_4388(this as *mut UniformReducerAdapter_898c, inputs, rep)
    }
}

impl RequiredOptimizationReducer_c2fc {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_accf::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_accf::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_c8d0::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_a230.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_accf::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_accf::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_c8d0::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_a230.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_c8d0::ReducePhi_3e9d(this as *mut UniformReducerAdapter_c8d0, inputs, rep)
    }
}

impl RequiredOptimizationReducer_6447 {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_fe30::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_fe30::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_1313::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_fe30::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_fe30::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_1313::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_1313::ReducePhi_63a3(this as *mut UniformReducerAdapter_1313, inputs, rep)
    }
}

impl RequiredOptimizationReducer_24d0 {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_LoopPeelingReducer::Get(
                Self::Asm(this),
                first,
            ));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::TryCast_ConstantOp_const(
                        Assembler_GraphVisitor_LoopPeelingReducer::Get(Self::Asm(this), *input),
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
                return UniformReducerAdapter_1add::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_d639.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt =
                Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_LoopPeelingReducer::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_LoopPeelingReducer::Get(
                        Self::Asm(this),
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
                return UniformReducerAdapter_1add::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_d639.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_1add::ReducePhi_7af5(this as *mut UniformReducerAdapter_1add, inputs, rep)
    }
}

impl RequiredOptimizationReducer_2a50 {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_04bb::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_04bb::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_97a1::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_24f2.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_04bb::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_04bb::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_97a1::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_24f2.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_97a1::ReducePhi_a89c(this as *mut UniformReducerAdapter_97a1, inputs, rep)
    }
}

impl RequiredOptimizationReducer_e8e6 {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_01e4::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_01e4::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_8c77::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_01e4::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_01e4::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_8c77::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_8c77::ReducePhi_dcf9(this as *mut UniformReducerAdapter_8c77, inputs, rep)
    }
}

impl RequiredOptimizationReducer_7120 {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_4f84::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_4f84::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_1d3d::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_4f84::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_4f84::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_1d3d::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f4f1.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_1d3d::ReducePhi_ca9a(this as *mut UniformReducerAdapter_1d3d, inputs, rep)
    }
}

impl RequiredOptimizationReducer_879c {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_79d5::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_79d5::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_81df::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_eef9.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_79d5::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_79d5::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_81df::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_eef9.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_81df::ReducePhi_c3dd(this as *mut UniformReducerAdapter_81df, inputs, rep)
    }
}

impl RequiredOptimizationReducer_00a5 {
    #[inline]
    pub unsafe fn ReducePhi(this: *mut Self, inputs: Vector_const_OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let first = *inputs.front();
        let mut same_inputs: bool = true;
        let range_1: Vector_const_OpIndex = inputs.SubVectorFrom(1);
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
            let first_constant =
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_d259::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_d259::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_09ef::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_d259::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_d259::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_09ef::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_4c4c.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_09ef::ReducePhi_0c5c(this as *mut UniformReducerAdapter_09ef, inputs, rep)
    }
}
