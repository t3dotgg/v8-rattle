// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-js-lowering-reducer.h

use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::base::vector::Vector_const_OpIndex;
use crate::src::common::globals::{branch_hint, stub_call_mode};
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_7df2, AssemblerOpInterface_7df2_ControlFlowHelper_IfState, Assembler_GraphVisitor_46d9,
    ConditionWithHint,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, OptionalV_EagerFrameState, OptionalV_LazyFrameState, V_CallTarget, V_EagerFrameState,
    V_LazyFrameState, V_None_, V_Word32,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer_c220;
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, OpEffects, Operation, OperationT_FrameStateOp, TSCallDescriptor,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable_SourcePosition;
use crate::src::compiler::wasm_graph_assembler::GetBuiltinCallDescriptor;
use crate::src::copies::base::flags::Flags_Property_u8;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;

// This reducer is part of the JavaScript pipeline and contains lowering of
// wasm nodes (from inlined wasm functions).
//
// The reducer replaces all TrapIf nodes with a conditional goto to deferred
// code containing a call to the trap builtin.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSLoweringReducer_a4ab {
    pub base: LoadStoreSimplificationReducer_c220,
    pub isolate_: *mut Isolate,
    pub source_positions_: *mut SourcePositionTable,
}

impl WasmJSLoweringReducer_a4ab {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadStoreSimplificationReducer_c220::ctor(this as *mut LoadStoreSimplificationReducer_c220);
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_46d9::data(Self::Asm(this)));
        (*this).source_positions_ = PipelineData::source_positions(Assembler_GraphVisitor_46d9::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoadStoreSimplificationReducer_c220::dtor(this as *mut LoadStoreSimplificationReducer_c220);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_46d9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_46d9
    }

    #[inline]
    pub unsafe fn ReduceWasmTrap(this: *mut Self, frame_state: OptionalV_EagerFrameState, trap_id: TrapId) -> V_None_ {
        Self::LowerWasmTrap(this, frame_state, trap_id);
        V_None_::Invalid()
    }

    #[inline]
    pub unsafe fn ReduceTrapIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: OptionalV_EagerFrameState,
        negated: bool,
        trap_id: TrapId,
    ) -> V_None_ {
        let should_trap: V_Word32 = if negated {
            AssemblerOpInterface_7df2::Word32Equal(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_d752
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
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(condition),
                ConstOrV_Word32_u32::new(0),
            )
        } else {
            condition
        };
        {
            let mut state = rt::room!(AssemblerOpInterface_7df2_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_7df2::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_d752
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
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_7df2::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_d752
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
                            .base
                            .base,
                        ConditionWithHint::new(should_trap, branch_hint::kFalse),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Self::LowerWasmTrap(this, frame_state, trap_id);
                }
                if bound != 0 {
                    AssemblerOpInterface_7df2::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_d752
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
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V_None_::Invalid()
    }

    #[inline]
    pub unsafe fn LowerWasmTrap(this: *mut Self, frame_state: OptionalV_EagerFrameState, trap_id: TrapId) {
        let trap = trap_id;
        let needs_frame_state: bool = true;
        let tf_descriptor = GetBuiltinCallDescriptor(
            trap,
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            stub_call_mode::kCallBuiltinPointer,
            needs_frame_state,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
        ) as *const CallDescriptor;
        let ts_descriptor = TSCallDescriptor::Create(
            tf_descriptor,
            CanThrow::new(true),
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let new_frame_state = Self::CreateFrameStateForStackTrace(this, frame_state.value());
        let call_target = AssemblerOpInterface_7df2::NumberConstant(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_d752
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
                .base
                .base,
            trap as f64,
        )
        .base;
        AssemblerOpInterface_7df2::Call_AnyOrNone_OptionalV_LazyFrameState(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_d752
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
                .base
                .base,
            V_CallTarget::new_OpIndex(call_target),
            OptionalV_LazyFrameState::new_LazyFrameState(new_frame_state),
            Vector_const_OpIndex::new(),
            ts_descriptor,
            OpEffects::new().CanCallAnything(),
        );
        AssemblerOpInterface_7df2::Unreachable(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_d752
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
                .base
                .base,
        );
    }

    #[inline]
    pub unsafe fn CreateFrameStateForStackTrace(this: *mut Self, frame_state: V_EagerFrameState) -> V_LazyFrameState {
        // TODO(dmercadier, dlehmann): Since this frame state is only used for stack
        // trace capturing and unwinding (as execution never resumes here), we could
        // optimize this to construct a simpler frame state (e.g., with empty/dead
        // locals) rather than copying all inputs from the original frame state.
        // Create new FrameState with the correct source position (the position of
        // the trap location).
        let frame_state_op: *const FrameStateOp = Operation::Cast_FrameStateOp(Graph::Get(
            Assembler_GraphVisitor_46d9::output_graph(Self::Asm(this)),
            frame_state.base,
        ));
        let data = (*frame_state_op).data;
        let info: *const FrameStateInfo = (*data).frame_state_info;
        let origin = Assembler_GraphVisitor_46d9::current_operation_origin(Self::Asm(this));
        let offset: i32 = (*GrowingOpIndexSidetable_SourcePosition::op_index_const(
            Graph::source_positions_const(Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this))),
            origin.base,
        ))
        .ScriptOffset();
        let new_info = Zone::New_FrameStateInfo_2d27(
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            &mut BytecodeOffset::new(offset),
            &mut FrameStateInfo::state_combine(info),
            &mut FrameStateInfo::function_info(info),
        ) as *const FrameStateInfo;
        let new_data = Zone::New_FrameStateData_FrameStateData(
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            &mut FrameStateData {
                frame_state_info: new_info,
                instructions: (*data).instructions,
                machine_types: (*data).machine_types,
                int_operands: (*data).int_operands,
            },
        );
        AssemblerOpInterface_7df2::FrameState_LazyFrameState(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_d752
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
                .base
                .base,
            OperationT_FrameStateOp::inputs_const(frame_state_op as *const OperationT_FrameStateOp),
            (*frame_state_op).inlined,
            new_data,
        )
    }
}
