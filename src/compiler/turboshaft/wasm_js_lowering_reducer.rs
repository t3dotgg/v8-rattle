// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-js-lowering-reducer.h

use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{branch_hint, stub_call_mode};
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, Assembler_GraphVisitor_46d9,
    ConditionWithHint, GraphEmitter_2ebf, ReducerBase,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer_4b8e;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    CallTarget, ConstOrV_Word32_u32, EagerFrameState, LazyFrameState, None_, OpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::operations::{FrameStateOp, OpEffects, Operation, OperationT, TSCallDescriptor};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::wasm_graph_assembler::GetBuiltinCallDescriptor;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;

/// This reducer is part of the JavaScript pipeline and contains lowering of
/// wasm nodes (from inlined wasm functions).
///
/// The reducer replaces all TrapIf nodes with a conditional goto to deferred
/// code containing a call to the trap builtin.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSLoweringReducer_a4ab {
    pub base: LoadStoreSimplificationReducer<DuplicationOptimizationReducer_4b8e>,
    pub isolate_: *mut Isolate,
    pub source_positions_: *mut SourcePositionTable,
}

impl WasmJSLoweringReducer_a4ab {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducer_4b8e>::turboshaft_ctor_cb315(
            this as *mut LoadStoreSimplificationReducer<DuplicationOptimizationReducer_4b8e>,
        );
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_46d9::data(Self::Asm(this)));
        (*this).source_positions_ = PipelineData::source_positions(Assembler_GraphVisitor_46d9::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducer_4b8e>::turboshaft_dtor_6fc57(
            this as *mut LoadStoreSimplificationReducer<DuplicationOptimizationReducer_4b8e>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_46d9 {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_GraphVisitor_46d9
    }

    #[inline]
    pub unsafe fn ReduceWasmTrap(
        this: *mut Self,
        frame_state: OptionalV<EagerFrameState>,
        trap_id: TrapId,
    ) -> V<None_> {
        Self::LowerWasmTrap(this, frame_state, trap_id);
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn ReduceTrapIf(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        let should_trap: V<WordWithBits<32>> = if negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a15a(&raw mut (*Self::Asm(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(condition), ConstOrV_Word32_u32::new(0))
        } else {
            condition
        };
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2ebf>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_87b5b(&raw mut (*Self::Asm(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_12648(&raw mut (*Self::Asm(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(should_trap, branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Self::LowerWasmTrap(this, frame_state, trap_id);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6dce8(&raw mut (*Self::Asm(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn LowerWasmTrap(this: *mut Self, frame_state: OptionalV<EagerFrameState>, trap_id: TrapId) {
        // All WasmTrap nodes in JS need to have a FrameState.
        let trap = trap_id;
        let needs_frame_state = true;
        let tf_descriptor = GetBuiltinCallDescriptor(
            trap,
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            stub_call_mode::kCallBuiltinPointer,
            needs_frame_state,
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        ) as *const CallDescriptor;
        let ts_descriptor = TSCallDescriptor::Create(
            tf_descriptor,
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let new_frame_state = Self::CreateFrameStateForStackTrace(this, frame_state.value());
        let call_target = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_NumberConstant_f64_5ed8e(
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
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_8ec0e(&raw mut (*Self::Asm(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(call_target), OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(new_frame_state), base_Vector_d161b::<OpIndex>::new(), ts_descriptor, OpEffects::new().CanCallAnything());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Unreachable_1fc23(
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
        ); // The trap builtin never returns.
    }

    #[inline]
    pub unsafe fn CreateFrameStateForStackTrace(this: *mut Self, frame_state: V<EagerFrameState>) -> V<LazyFrameState> {
        // TODO(dmercadier, dlehmann): Since this frame state is only used for stack
        // trace capturing and unwinding (as execution never resumes here), we could
        // optimize this to construct a simpler frame state (e.g., with empty/dead
        // locals) rather than copying all inputs from the original frame state.
        // Create new FrameState with the correct source position (the position of
        // the trap location).
        let frame_state_op = Operation::Cast::<FrameStateOp>(Graph::Get(
            Assembler_GraphVisitor_46d9::output_graph(Self::Asm(this)),
            frame_state.base,
        )) as *const FrameStateOp;
        let data = (*frame_state_op).data;
        let info = (*data).frame_state_info;
        let origin = Assembler_GraphVisitor_46d9::current_operation_origin(Self::Asm(this));
        let offset = (*GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_const_67144(
            Graph::source_positions_const(Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this))),
            origin.base,
        ))
        .ScriptOffset();
        let new_info = Zone::internal_New_T_102_41a51::<FrameStateInfo>(
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            FrameStateInfo::new(
                BytecodeOffset::new(offset),
                FrameStateInfo::state_combine(info),
                FrameStateInfo::function_info(info),
            ),
        ) as *const FrameStateInfo;
        let new_data = Zone::internal_New_T_102_41a51::<FrameStateData>(
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            FrameStateData {
                frame_state_info: new_info,
                instructions: (*data).instructions,
                machine_types: (*data).machine_types,
                int_operands: (*data).int_operands,
            },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_FrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_5f5df::<LazyFrameState>(&raw mut (*Self::Asm(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, OperationT::<FrameStateOp>::turboshaft_inputs_const_2a652(frame_state_op as *const OperationT<FrameStateOp>), (*frame_state_op).inlined, new_data)
    }
}
