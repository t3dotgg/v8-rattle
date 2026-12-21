// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-js-lowering-reducer.h

use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::base::vector::Vector;
use crate::src::common::globals::{BranchHint, StubCallMode};
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerMaglevAssertTypesReducer, AssemblerOpInterfaceMaglevAssertTypesReducer, ConditionWithHint,
    ControlFlowHelperIfStateMaglevAssertTypesReducer,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::index::{
    AnyOrNone, ConstOrV, EagerFrameState, LazyFrameState, None_, OptionalV, V, Word32,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducerMaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{FrameStateOp, OpEffects, TSCallDescriptor};
use crate::src::compiler::wasm_graph_assembler::get_builtin_call_descriptor;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::utils::BytecodeOffset;
use rt::{Place as _, Ptr, Text as _};

/// This reducer is part of the JavaScript pipeline and contains lowering of
/// wasm nodes (from inlined wasm functions).
///
/// The reducer replaces all trap_if nodes with a conditional goto to deferred
/// code containing a call to the trap builtin.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSLoweringReducer {
    pub base: LoadStoreSimplificationReducerMaglevAssertTypesReducer,
    pub isolate: Ptr<Isolate>,
    pub source_positions: Ptr<SourcePositionTable>,
}

rt::derives!(WasmJSLoweringReducer, base: LoadStoreSimplificationReducerMaglevAssertTypesReducer);

impl WasmJSLoweringReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        LoadStoreSimplificationReducerMaglevAssertTypesReducer::construct(self);
        self.m().isolate = self.asm().data().isolate();
        self.m().source_positions = self.asm().data().source_positions();
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoadStoreSimplificationReducerMaglevAssertTypesReducer::destroy(self); }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerMaglevAssertTypesReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_wasm_trap(&self, frame_state: OptionalV<EagerFrameState>, trap_id: TrapId) -> V<None_> {
        self.lower_wasm_trap(frame_state, trap_id);
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        &self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        let should_trap: V<Word32> = if negated {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer)
                .word32_equal(ConstOrV::from_v(condition), <ConstOrV<Word32, u32>>::new(0))
        } else {
            condition
        };
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer)
                .control_flow_helper_bind_if(ConditionWithHint::new(should_trap, BranchHint::False), state.p())
            {
                self.lower_wasm_trap(frame_state, trap_id);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer)
                .control_flow_helper_end_if(state.p());
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn lower_wasm_trap(&self, frame_state: OptionalV<EagerFrameState>, trap_id: TrapId) {
        // All wasm_trap nodes in JS need to have a FrameState.
        // DCHECK(frame_state.valid());
        let trap = trap_id;
        let needs_frame_state = true;
        let tf_descriptor = get_builtin_call_descriptor(
            trap,
            self.asm().graph_zone(),
            StubCallMode::CallBuiltinPointer,
            needs_frame_state,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        let ts_descriptor = TSCallDescriptor::create(
            tf_descriptor,
            CanThrow::new(true),
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        let new_frame_state = self.create_frame_state_for_stack_trace(frame_state.value());
        let call_target = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer)
            .number_constant_f64(trap as f64)
            .base;
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer)
            .call_lazy_frame_state::<AnyOrNone>(
                V::from_op_index(call_target),
                OptionalV::from_v(new_frame_state),
                Vector::new(),
                ts_descriptor,
                OpEffects::new().can_call_anything(),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer).unreachable(); // The trap builtin never returns.
    }

    #[inline]
    pub unsafe fn create_frame_state_for_stack_trace(&self, frame_state: V<EagerFrameState>) -> V<LazyFrameState> {
        // TODO(dmercadier, dlehmann): Since this frame state is only used for stack
        // trace capturing and unwinding (as execution never resumes here), we could
        // optimize this to construct a simpler frame state (e.g., with empty/dead
        // locals) rather than copying all inputs from the original frame state.
        // Create new FrameState with the correct source position (the position of
        // the trap location).
        let frame_state_op = (*self.asm().output_graph().get_mut(frame_state.base)).cast_mut::<FrameStateOp>();
        let data = frame_state_op.data;
        let info = data.frame_state_info;
        let origin = self.asm().current_operation_origin();
        // DCHECK(origin.valid());
        let offset = self.asm().input_graph().source_positions().index(origin.base).script_offset();
        let new_info = self.asm().graph_zone().make(FrameStateInfo::new(
            BytecodeOffset::new(offset),
            info.state_combine(),
            info.function_info(),
        ));
        let new_data = self.asm().graph_zone().make(FrameStateData {
            frame_state_info: new_info,
            instructions: data.instructions,
            machine_types: data.machine_types,
            int_operands: data.int_operands,
        });
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer)
            .frame_state_lazy_frame_state(frame_state_op.inputs_frame_state_op(), frame_state_op.inlined, new_data)
    }
}
