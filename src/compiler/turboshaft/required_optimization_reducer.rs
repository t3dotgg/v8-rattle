// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/required-optimization-reducer.h

use crate::src::base::vector::Vector_const_OpIndex;
use crate::src::compiler::turboshaft::assembler::{
    Assembler_3cdf, Assembler_728f, Assembler_9a5c, Assembler_GraphVisitor, Assembler_GraphVisitor_0103,
    Assembler_GraphVisitor_0a00, Assembler_GraphVisitor_1865, Assembler_GraphVisitor_18f2, Assembler_GraphVisitor_23d7,
    Assembler_GraphVisitor_242c, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_5b86, Assembler_GraphVisitor_7bc5,
    Assembler_GraphVisitor_8128, Assembler_GraphVisitor_81c9, Assembler_GraphVisitor_83cf, Assembler_GraphVisitor_9720,
    Assembler_GraphVisitor_9ab6, Assembler_GraphVisitor_WasmRevecReducer, Assembler_GraphVisitor_WasmShuffleReducer,
    Assembler_GraphVisitor_a13d, Assembler_GraphVisitor_a18e, Assembler_GraphVisitor_ba3d, Assembler_GraphVisitor_bef9,
    Assembler_GraphVisitor_c1bf, Assembler_GraphVisitor_c47c, Assembler_GraphVisitor_e513,
    Assembler_ReschedulingReducer_GraphVisitor, Assembler_ee4f, EmitProjectionReducer_06b8, EmitProjectionReducer_9388,
    EmitProjectionReducer_a479, EmitProjectionReducer_c7d7, EmitProjectionReducer_cfa1, EmitProjectionReducer_e842,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer_be4f;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer_813f;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer_0696;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    LateEscapeAnalysisReducer_b439, LateEscapeAnalysisReducer_fa49,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_fce6;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer_a95e;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer_e641;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_c5ed;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{
    LoopStackCheckElisionReducer_4b9a, LoopStackCheckElisionReducer_ac2e,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer_4207, MachineOptimizationReducer_7bc5, MachineOptimizationReducer_de0b,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer_48ed;
use crate::src::compiler::turboshaft::operations::{ConstantOp, Operation, RttCanonOp};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer_4c77;
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer_5b99;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_15e1, UniformReducerAdapter_1869, UniformReducerAdapter_1d40, UniformReducerAdapter_24d3,
    UniformReducerAdapter_2788, UniformReducerAdapter_2e55, UniformReducerAdapter_2e9a, UniformReducerAdapter_3421,
    UniformReducerAdapter_3d8e, UniformReducerAdapter_4ac9, UniformReducerAdapter_4beb, UniformReducerAdapter_5133,
    UniformReducerAdapter_6738, UniformReducerAdapter_768b, UniformReducerAdapter_7827, UniformReducerAdapter_796c,
    UniformReducerAdapter_7a08, UniformReducerAdapter_85da, UniformReducerAdapter_8e5f, UniformReducerAdapter_9b64,
    UniformReducerAdapter_9d63, UniformReducerAdapter_WasmRevecReducer_b5ae, UniformReducerAdapter_a5ea,
    UniformReducerAdapter_c9da, UniformReducerAdapter_cdc9, UniformReducerAdapter_da37, UniformReducerAdapter_e4c7,
    UniformReducerAdapter_eccd, UniformReducerAdapter_fa3e, UniformReducerAdapter_fd27,
};
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer_25a5;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer_d4ce;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::{WasmLoweringReducer_3ac1, WasmLoweringReducer_8b4a};
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer_77c2;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer_c6d1;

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
pub struct RequiredOptimizationReducer_8ec6 {
    pub base: AssertTypesReducer_be4f,
}

impl RequiredOptimizationReducer_8ec6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { AssertTypesReducer_be4f::ctor(this as *mut AssertTypesReducer_be4f); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AssertTypesReducer_be4f::dtor(this as *mut AssertTypesReducer_be4f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_4dbf {
    pub base: BlockInstrumentationReducer_813f,
}

impl RequiredOptimizationReducer_4dbf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BlockInstrumentationReducer_813f::ctor(this as *mut BlockInstrumentationReducer_813f);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BlockInstrumentationReducer_813f::dtor(this as *mut BlockInstrumentationReducer_813f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_c4f0 {
    pub base: DeadCodeEliminationReducer_0696,
}

impl RequiredOptimizationReducer_c4f0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeadCodeEliminationReducer_0696::ctor(this as *mut DeadCodeEliminationReducer_0696);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeadCodeEliminationReducer_0696::dtor(this as *mut DeadCodeEliminationReducer_0696);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_8263 {
    pub base: EmitProjectionReducer_cfa1,
}

impl RequiredOptimizationReducer_8263 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_cfa1::ctor(this as *mut EmitProjectionReducer_cfa1); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_cfa1::dtor(this as *mut EmitProjectionReducer_cfa1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_521b {
    pub base: EmitProjectionReducer_e842,
}

impl RequiredOptimizationReducer_521b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_e842::ctor(this as *mut EmitProjectionReducer_e842); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_e842::dtor(this as *mut EmitProjectionReducer_e842); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_20b7 {
    pub base: EmitProjectionReducer_06b8,
}

impl RequiredOptimizationReducer_20b7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_06b8::ctor(this as *mut EmitProjectionReducer_06b8); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_06b8::dtor(this as *mut EmitProjectionReducer_06b8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_75e0 {
    pub base: EmitProjectionReducer_a479,
}

impl RequiredOptimizationReducer_75e0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_a479::ctor(this as *mut EmitProjectionReducer_a479); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_a479::dtor(this as *mut EmitProjectionReducer_a479); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_3e8e {
    pub base: EmitProjectionReducer_9388,
}

impl RequiredOptimizationReducer_3e8e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_9388::ctor(this as *mut EmitProjectionReducer_9388); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_9388::dtor(this as *mut EmitProjectionReducer_9388); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_b0e0 {
    pub base: EmitProjectionReducer_c7d7,
}

impl RequiredOptimizationReducer_b0e0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { EmitProjectionReducer_c7d7::ctor(this as *mut EmitProjectionReducer_c7d7); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_c7d7::dtor(this as *mut EmitProjectionReducer_c7d7); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_05cc {
    pub base: IfElseCascadeToSwitchReducer_84c6,
}

impl RequiredOptimizationReducer_05cc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IfElseCascadeToSwitchReducer_84c6::ctor(this as *mut IfElseCascadeToSwitchReducer_84c6);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IfElseCascadeToSwitchReducer_84c6::dtor(this as *mut IfElseCascadeToSwitchReducer_84c6);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_2904 {
    pub base: LateEscapeAnalysisReducer_fa49,
}

impl RequiredOptimizationReducer_2904 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateEscapeAnalysisReducer_fa49::ctor(this as *mut LateEscapeAnalysisReducer_fa49);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateEscapeAnalysisReducer_fa49::dtor(this as *mut LateEscapeAnalysisReducer_fa49);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_47bf {
    pub base: LateEscapeAnalysisReducer_b439,
}

impl RequiredOptimizationReducer_47bf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateEscapeAnalysisReducer_b439::ctor(this as *mut LateEscapeAnalysisReducer_b439);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateEscapeAnalysisReducer_b439::dtor(this as *mut LateEscapeAnalysisReducer_b439);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_a313 {
    pub base: LateLoadEliminationReducer_fce6,
}

impl RequiredOptimizationReducer_a313 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LateLoadEliminationReducer_fce6::ctor(this as *mut LateLoadEliminationReducer_fce6);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateLoadEliminationReducer_fce6::dtor(this as *mut LateLoadEliminationReducer_fce6);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_2f1f {
    pub base: LoadStoreSimplificationReducer_a95e,
}

impl RequiredOptimizationReducer_2f1f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadStoreSimplificationReducer_a95e::ctor(this as *mut LoadStoreSimplificationReducer_a95e);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoadStoreSimplificationReducer_a95e::dtor(this as *mut LoadStoreSimplificationReducer_a95e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_c957 {
    pub base: LoopOptimizationReducer_e641,
}

impl RequiredOptimizationReducer_c957 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopOptimizationReducer_e641::ctor(this as *mut LoopOptimizationReducer_e641);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoopOptimizationReducer_e641::dtor(this as *mut LoopOptimizationReducer_e641);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_2e19 {
    pub base: LoopPeelingReducer_c5ed,
}

impl RequiredOptimizationReducer_2e19 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { LoopPeelingReducer_c5ed::ctor(this as *mut LoopPeelingReducer_c5ed); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LoopPeelingReducer_c5ed::dtor(this as *mut LoopPeelingReducer_c5ed); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_6af5 {
    pub base: LoopStackCheckElisionReducer_ac2e,
}

impl RequiredOptimizationReducer_6af5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopStackCheckElisionReducer_ac2e::ctor(this as *mut LoopStackCheckElisionReducer_ac2e);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoopStackCheckElisionReducer_ac2e::dtor(this as *mut LoopStackCheckElisionReducer_ac2e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_3f7f {
    pub base: LoopStackCheckElisionReducer_4b9a,
}

impl RequiredOptimizationReducer_3f7f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopStackCheckElisionReducer_4b9a::ctor(this as *mut LoopStackCheckElisionReducer_4b9a);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoopStackCheckElisionReducer_4b9a::dtor(this as *mut LoopStackCheckElisionReducer_4b9a);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_7d70 {
    pub base: MachineOptimizationReducer_4207,
}

impl RequiredOptimizationReducer_7d70 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_4207::ctor(this as *mut MachineOptimizationReducer_4207);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOptimizationReducer_4207::dtor(this as *mut MachineOptimizationReducer_4207);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_bb3f {
    pub base: MachineOptimizationReducer_7bc5,
}

impl RequiredOptimizationReducer_bb3f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_7bc5::ctor(this as *mut MachineOptimizationReducer_7bc5);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOptimizationReducer_7bc5::dtor(this as *mut MachineOptimizationReducer_7bc5);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_25a4 {
    pub base: MachineOptimizationReducer_de0b,
}

impl RequiredOptimizationReducer_25a4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_de0b::ctor(this as *mut MachineOptimizationReducer_de0b);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOptimizationReducer_de0b::dtor(this as *mut MachineOptimizationReducer_de0b);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_60bf {
    pub base: MaglevAssertTypesReducer_48ed,
}

impl RequiredOptimizationReducer_60bf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssertTypesReducer_48ed::ctor(this as *mut MaglevAssertTypesReducer_48ed);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MaglevAssertTypesReducer_48ed::dtor(this as *mut MaglevAssertTypesReducer_48ed);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_7b4c {
    pub base: RequiredOptimizationReducer_3e8e,
}

impl RequiredOptimizationReducer_7b4c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RequiredOptimizationReducer_3e8e::ctor(this as *mut RequiredOptimizationReducer_3e8e);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RequiredOptimizationReducer_3e8e::dtor(this as *mut RequiredOptimizationReducer_3e8e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_5f6a {
    pub base: SelectLoweringReducer_4c77,
}

impl RequiredOptimizationReducer_5f6a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { SelectLoweringReducer_4c77::ctor(this as *mut SelectLoweringReducer_4c77); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SelectLoweringReducer_4c77::dtor(this as *mut SelectLoweringReducer_4c77); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_dec9 {
    pub base: TypedOptimizationsReducer_5b99,
}

impl RequiredOptimizationReducer_dec9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedOptimizationsReducer_5b99::ctor(this as *mut TypedOptimizationsReducer_5b99);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TypedOptimizationsReducer_5b99::dtor(this as *mut TypedOptimizationsReducer_5b99);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_56e4 {
    pub base: WasmInJSInliningReducer_25a5,
}

impl RequiredOptimizationReducer_56e4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmInJSInliningReducer_25a5::ctor(this as *mut WasmInJSInliningReducer_25a5);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmInJSInliningReducer_25a5::dtor(this as *mut WasmInJSInliningReducer_25a5);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_6288 {
    pub base: WasmLoadEliminationReducer_d4ce,
}

impl RequiredOptimizationReducer_6288 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmLoadEliminationReducer_d4ce::ctor(this as *mut WasmLoadEliminationReducer_d4ce);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmLoadEliminationReducer_d4ce::dtor(this as *mut WasmLoadEliminationReducer_d4ce);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_cdde {
    pub base: WasmLoweringReducer_8b4a,
}

impl RequiredOptimizationReducer_cdde {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { WasmLoweringReducer_8b4a::ctor(this as *mut WasmLoweringReducer_8b4a); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmLoweringReducer_8b4a::dtor(this as *mut WasmLoweringReducer_8b4a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_59c2 {
    pub base: WasmLoweringReducer_3ac1,
}

impl RequiredOptimizationReducer_59c2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { WasmLoweringReducer_3ac1::ctor(this as *mut WasmLoweringReducer_3ac1); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmLoweringReducer_3ac1::dtor(this as *mut WasmLoweringReducer_3ac1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_4351 {
    pub base: WasmRevecReducer_77c2,
}

impl RequiredOptimizationReducer_4351 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { WasmRevecReducer_77c2::ctor(this as *mut WasmRevecReducer_77c2); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRevecReducer_77c2::dtor(this as *mut WasmRevecReducer_77c2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequiredOptimizationReducer_d136 {
    pub base: WasmShuffleReducer_c6d1,
}

impl RequiredOptimizationReducer_d136 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { WasmShuffleReducer_c6d1::ctor(this as *mut WasmShuffleReducer_c6d1); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmShuffleReducer_c6d1::dtor(this as *mut WasmShuffleReducer_c6d1); }
}

impl RequiredOptimizationReducer_8ec6 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_18f2 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_18f2
    }
}

impl RequiredOptimizationReducer_4dbf {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_a18e {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_a18e
    }
}

impl RequiredOptimizationReducer_c4f0 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_81c9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_81c9
    }
}

impl RequiredOptimizationReducer_8263 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor
    }
}

impl RequiredOptimizationReducer_521b {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_ReschedulingReducer_GraphVisitor {
        (this as *mut u8).sub(32) as *mut Assembler_ReschedulingReducer_GraphVisitor
    }
}

impl RequiredOptimizationReducer_20b7 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_3cdf { (this as *mut u8).sub(32) as *mut Assembler_3cdf }
}

impl RequiredOptimizationReducer_75e0 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_9a5c { (this as *mut u8).sub(32) as *mut Assembler_9a5c }
}

impl RequiredOptimizationReducer_3e8e {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_728f { (this as *mut u8).sub(32) as *mut Assembler_728f }
}

impl RequiredOptimizationReducer_b0e0 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_ee4f { (this as *mut u8).sub(32) as *mut Assembler_ee4f }
}

impl RequiredOptimizationReducer_05cc {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_83cf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_83cf
    }
}

impl RequiredOptimizationReducer_2904 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_ba3d {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_ba3d
    }
}

impl RequiredOptimizationReducer_47bf {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0103 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0103
    }
}

impl RequiredOptimizationReducer_a313 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_23d7 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_23d7
    }
}

impl RequiredOptimizationReducer_2f1f {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_e513 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_e513
    }
}

impl RequiredOptimizationReducer_c957 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_8128 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_8128
    }
}

impl RequiredOptimizationReducer_2e19 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_9720 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_9720
    }
}

impl RequiredOptimizationReducer_6af5 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0a00 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0a00
    }
}

impl RequiredOptimizationReducer_3f7f {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_5b86 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_5b86
    }
}

impl RequiredOptimizationReducer_7d70 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_9ab6 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_9ab6
    }
}

impl RequiredOptimizationReducer_bb3f {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_7bc5 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_7bc5
    }
}

impl RequiredOptimizationReducer_25a4 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_1865 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_1865
    }
}

impl RequiredOptimizationReducer_60bf {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_46d9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_46d9
    }
}

impl RequiredOptimizationReducer_7b4c {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_728f { (this as *mut u8).sub(32) as *mut Assembler_728f }
}

impl RequiredOptimizationReducer_5f6a {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }
}

impl RequiredOptimizationReducer_dec9 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_c1bf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_c1bf
    }
}

impl RequiredOptimizationReducer_56e4 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_242c {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_242c
    }
}

impl RequiredOptimizationReducer_6288 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_a13d {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_a13d
    }
}

impl RequiredOptimizationReducer_cdde {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_c47c {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_c47c
    }
}

impl RequiredOptimizationReducer_59c2 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }
}

impl RequiredOptimizationReducer_4351 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_WasmRevecReducer {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_WasmRevecReducer
    }
}

impl RequiredOptimizationReducer_d136 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_WasmShuffleReducer {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_WasmShuffleReducer
    }
}

impl RequiredOptimizationReducer_8ec6 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_18f2::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_18f2::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_fa3e::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_18f2::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_18f2::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_fa3e::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_fa3e::ReducePhi_d570(this as *mut UniformReducerAdapter_fa3e, inputs, rep)
    }
}

impl RequiredOptimizationReducer_4dbf {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_a18e::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_a18e::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_9b64::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_a18e::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_a18e::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_9b64::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_d150.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_9b64::ReducePhi_8f94(this as *mut UniformReducerAdapter_9b64, inputs, rep)
    }
}

impl RequiredOptimizationReducer_c4f0 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_81c9::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_81c9::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_85da::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_81c9::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_81c9::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_85da::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_85da::ReducePhi_5d0b(this as *mut UniformReducerAdapter_85da, inputs, rep)
    }
}

impl RequiredOptimizationReducer_8263 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_768b::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_8ec1.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_768b::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_8ec1.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_768b::ReducePhi_4f19(this as *mut UniformReducerAdapter_768b, inputs, rep)
    }
}

impl RequiredOptimizationReducer_521b {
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_ReschedulingReducer_GraphVisitor::Get(
                Self::Asm(this),
                first,
            ));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::TryCast_ConstantOp_const(
                        Assembler_ReschedulingReducer_GraphVisitor::Get(Self::Asm(this), *input),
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
                return UniformReducerAdapter_4beb::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt =
                Operation::TryCast_RttCanonOp(Assembler_ReschedulingReducer_GraphVisitor::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_ReschedulingReducer_GraphVisitor::Get(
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
                return UniformReducerAdapter_4beb::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_ReschedulingReducer_60b4.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_4beb::ReducePhi_feaf(this as *mut UniformReducerAdapter_4beb, inputs, rep)
    }
}

impl RequiredOptimizationReducer_20b7 {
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_3cdf::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_3cdf::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_eccd::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_3cdf::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_3cdf::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_eccd::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_eccd::ReducePhi_754e(this as *mut UniformReducerAdapter_eccd, inputs, rep)
    }
}

impl RequiredOptimizationReducer_75e0 {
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_9a5c::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_9a5c::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_1869::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_9a5c::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_9a5c::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_1869::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_49ed.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_1869::ReducePhi_e6c6(this as *mut UniformReducerAdapter_1869, inputs, rep)
    }
}

impl RequiredOptimizationReducer_3e8e {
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_728f::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_728f::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_cdc9::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this))
                        .base_BlockOriginTrackingReducer_7550
                        .base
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
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_728f::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_728f::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_cdc9::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this))
                        .base_BlockOriginTrackingReducer_7550
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_cdc9::ReducePhi_6747(this as *mut UniformReducerAdapter_cdc9, inputs, rep)
    }
}

impl RequiredOptimizationReducer_b0e0 {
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_ee4f::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_ee4f::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_9d63::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_ee4f::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_ee4f::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_9d63::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_2e55::ReducePhi_f69f(this as *mut UniformReducerAdapter_2e55, inputs, rep)
    }
}

impl RequiredOptimizationReducer_05cc {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_83cf::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_83cf::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_da37::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_83cf::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_83cf::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_da37::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_da37::ReducePhi_b100(this as *mut UniformReducerAdapter_da37, inputs, rep)
    }
}

impl RequiredOptimizationReducer_2904 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_ba3d::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_ba3d::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_8e5f::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_ba3d::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_ba3d::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_8e5f::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_7b6f.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_8e5f::ReducePhi_e095(this as *mut UniformReducerAdapter_8e5f, inputs, rep)
    }
}

impl RequiredOptimizationReducer_47bf {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_0103::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_0103::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_e4c7::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_98b2
                        .base
                        .base
                        .base
                        .base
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
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_0103::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_0103::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_e4c7::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_98b2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_e4c7::ReducePhi_5819(this as *mut UniformReducerAdapter_e4c7, inputs, rep)
    }
}

impl RequiredOptimizationReducer_a313 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_23d7::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_23d7::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_2788::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_7001.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_23d7::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_23d7::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_2788::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_7001.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_2788::ReducePhi_26f8(this as *mut UniformReducerAdapter_2788, inputs, rep)
    }
}

impl RequiredOptimizationReducer_2f1f {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_e513::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_e513::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_3421::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_e513::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_e513::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_3421::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_3421::ReducePhi_8115(this as *mut UniformReducerAdapter_3421, inputs, rep)
    }
}

impl RequiredOptimizationReducer_c957 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_8128::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_8128::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_fd27::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_8128::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_8128::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_fd27::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1f8f.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_fd27::ReducePhi_fc53(this as *mut UniformReducerAdapter_fd27, inputs, rep)
    }
}

impl RequiredOptimizationReducer_2e19 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_9720::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_9720::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_6738::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_9720::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_9720::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_6738::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_20bd.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_6738::ReducePhi_64d3(this as *mut UniformReducerAdapter_6738, inputs, rep)
    }
}

impl RequiredOptimizationReducer_6af5 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_0a00::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_0a00::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_796c::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_0a00::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_0a00::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_796c::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_dc2a.base.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_796c::ReducePhi_2b6a(this as *mut UniformReducerAdapter_796c, inputs, rep)
    }
}

impl RequiredOptimizationReducer_3f7f {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_5b86::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_5b86::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_7827::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_5b86::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_5b86::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_7827::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_7827::ReducePhi_6e41(this as *mut UniformReducerAdapter_7827, inputs, rep)
    }
}

impl RequiredOptimizationReducer_7d70 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_9ab6::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_9ab6::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_1d40::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_9ab6::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_9ab6::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_1d40::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2c35.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_1d40::ReducePhi_6243(this as *mut UniformReducerAdapter_1d40, inputs, rep)
    }
}

impl RequiredOptimizationReducer_bb3f {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_7bc5::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_7bc5::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_2e9a::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_7bc5::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_7bc5::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_2e9a::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e8b0.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_2e9a::ReducePhi_f7c9(this as *mut UniformReducerAdapter_2e9a, inputs, rep)
    }
}

impl RequiredOptimizationReducer_25a4 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_1865::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_1865::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_4ac9::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_1865::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_1865::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_4ac9::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_4ac9::ReducePhi_b839(this as *mut UniformReducerAdapter_4ac9, inputs, rep)
    }
}

impl RequiredOptimizationReducer_60bf {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_46d9::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_46d9::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_15e1::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_d752.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_46d9::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_46d9::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_15e1::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_d752.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_15e1::ReducePhi_9310(this as *mut UniformReducerAdapter_15e1, inputs, rep)
    }
}

impl RequiredOptimizationReducer_7b4c {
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_728f::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_728f::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_cdc9::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this))
                        .base_BlockOriginTrackingReducer_7550
                        .base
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
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_728f::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_728f::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_cdc9::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this))
                        .base_BlockOriginTrackingReducer_7550
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        RequiredOptimizationReducer_3e8e::ReducePhi(this as *mut RequiredOptimizationReducer_3e8e, inputs, rep)
    }
}

impl RequiredOptimizationReducer_5f6a {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_bef9::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_bef9::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_3d8e::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_bef9::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_bef9::Get(Self::Asm(this), *input));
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
                return WasmLoweringReducer_3ac1::ReduceRttCanon(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                )
                .base;
            }
        }
        UniformReducerAdapter_3d8e::ReducePhi_b23c(this as *mut UniformReducerAdapter_3d8e, inputs, rep)
    }
}

impl RequiredOptimizationReducer_dec9 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_c1bf::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_c1bf::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_24d3::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_c1bf::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_c1bf::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_24d3::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f483.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_24d3::ReducePhi_ec05(this as *mut UniformReducerAdapter_24d3, inputs, rep)
    }
}

impl RequiredOptimizationReducer_56e4 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_242c::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_242c::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_a5ea::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_242c::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_242c::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_a5ea::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_a5ea::ReducePhi_9868(this as *mut UniformReducerAdapter_a5ea, inputs, rep)
    }
}

impl RequiredOptimizationReducer_6288 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_a13d::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_a13d::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_5133::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_a13d::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_a13d::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_5133::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_5133::ReducePhi_67cd(this as *mut UniformReducerAdapter_5133, inputs, rep)
    }
}

impl RequiredOptimizationReducer_cdde {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_c47c::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_c47c::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_7a08::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_c47c::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_c47c::Get(Self::Asm(this), *input));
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
                return WasmLoweringReducer_8b4a::ReduceRttCanon(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_f667.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                )
                .base;
            }
        }
        UniformReducerAdapter_7a08::ReducePhi_23f7(this as *mut UniformReducerAdapter_7a08, inputs, rep)
    }
}

impl RequiredOptimizationReducer_59c2 {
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
                Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_bef9::Get(Self::Asm(this), first));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant =
                        Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_bef9::Get(Self::Asm(this), *input));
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
                return UniformReducerAdapter_3d8e::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
            let first_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_bef9::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt =
                        Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_bef9::Get(Self::Asm(this), *input));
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
                return WasmLoweringReducer_3ac1::ReduceRttCanon(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                )
                .base;
            }
        }
        RequiredOptimizationReducer_5f6a::ReducePhi(this as *mut RequiredOptimizationReducer_5f6a, inputs, rep)
    }
}

impl RequiredOptimizationReducer_4351 {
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_WasmRevecReducer::Get(
                Self::Asm(this),
                first,
            ));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::TryCast_ConstantOp_const(
                        Assembler_GraphVisitor_WasmRevecReducer::Get(Self::Asm(this), *input),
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
                return UniformReducerAdapter_WasmRevecReducer_b5ae::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_17cd.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt =
                Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_WasmRevecReducer::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_WasmRevecReducer::Get(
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
                return UniformReducerAdapter_WasmRevecReducer_b5ae::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_17cd.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_WasmRevecReducer_b5ae::ReducePhi_a20c(
            this as *mut UniformReducerAdapter_WasmRevecReducer_b5ae,
            inputs,
            rep,
        )
    }
}

impl RequiredOptimizationReducer_d136 {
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
            let first_constant = Operation::TryCast_ConstantOp_const(Assembler_GraphVisitor_WasmShuffleReducer::Get(
                Self::Asm(this),
                first,
            ));
            if !first_constant.is_null() {
                let range_2: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_2.begin(), range_2.end()) {
                    let maybe_constant = Operation::TryCast_ConstantOp_const(
                        Assembler_GraphVisitor_WasmShuffleReducer::Get(Self::Asm(this), *input),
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
                return UniformReducerAdapter_c9da::ReduceConstant_Kind_Storage(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base,
                    (*first_constant).kind,
                    (*first_constant).storage,
                );
            }
            let first_rtt =
                Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_WasmShuffleReducer::Get(Self::Asm(this), first));
            if !first_rtt.is_null() {
                let range_3: Vector_const_OpIndex = inputs.SubVectorFrom(1);
                for input in rt::each(range_3.begin(), range_3.end()) {
                    let maybe_rtt = Operation::TryCast_RttCanonOp(Assembler_GraphVisitor_WasmShuffleReducer::Get(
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
                return UniformReducerAdapter_c9da::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_1be8.base.base.base.base.base.base,
                    RttCanonOp::rtts(first_rtt),
                    (*first_rtt).type_index,
                );
            }
        }
        UniformReducerAdapter_c9da::ReducePhi_68be(this as *mut UniformReducerAdapter_c9da, inputs, rep)
    }
}
