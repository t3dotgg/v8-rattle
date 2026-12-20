// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-js-lowering-reducer.h

use std::ptr;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::base::template_meta_programming::list::List1WasmJSLoweringReducer;
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::{BranchHint, StubCallMode};
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerMaglevAssertTypesReducer, AssemblerOpInterfaceMaglevAssertTypesReducer, ConditionWithHint,
    ControlFlowHelperIfStateMaglevAssertTypesReducer, GraphEmitter, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{ConstOrV, EagerFrameState, LazyFrameState, None_, OptionalV, V, Word32};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducerMaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{FrameStateOp, OpEffects, Operation, OperationT, TSCallDescriptor};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::wasm_graph_assembler::get_builtin_call_descriptor;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;

/// This reducer is part of the JavaScript pipeline and contains lowering of
/// wasm nodes (from inlined wasm functions).
///
/// The reducer replaces all trap_if nodes with a conditional goto to deferred
/// code containing a call to the trap builtin.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJSLoweringReducer {
    pub base: LoadStoreSimplificationReducerMaglevAssertTypesReducer,
    pub isolate: *mut Isolate,
    pub source_positions: *mut SourcePositionTable,
}

impl WasmJSLoweringReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadStoreSimplificationReducerMaglevAssertTypesReducer::construct::<
            AssemblerMaglevAssertTypesReducer,
            (),
            AssemblerMaglevAssertTypesReducer,
        >(this as *mut LoadStoreSimplificationReducerMaglevAssertTypesReducer);
        (*this).isolate = PipelineData::isolate(AssemblerMaglevAssertTypesReducer::data(Self::asm(this)));
        (*this).source_positions =
            PipelineData::source_positions(AssemblerMaglevAssertTypesReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoadStoreSimplificationReducerMaglevAssertTypesReducer::destroy(
            this as *mut LoadStoreSimplificationReducerMaglevAssertTypesReducer,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMaglevAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerMaglevAssertTypesReducer
    }

    #[inline]
    pub unsafe fn reduce_wasm_trap(
        this: *mut Self,
        frame_state: OptionalV<EagerFrameState>,
        trap_id: TrapId,
    ) -> V<None_> {
        Self::lower_wasm_trap(this, frame_state, trap_id);
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        let should_trap: V<Word32> = if negated {
            AssemblerOpInterfaceMaglevAssertTypesReducer::word32_equal_stack_check_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(condition),
                ConstOrV::new(0),
            )
        } else {
            condition
        };
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
            if AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(should_trap, BranchHint::False),
                &raw mut state,
            ) {
                Self::lower_wasm_trap(this, frame_state, trap_id);
                AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn lower_wasm_trap(this: *mut Self, frame_state: OptionalV<EagerFrameState>, trap_id: TrapId) {
        // All wasm_trap nodes in JS need to have a FrameState.
        // DCHECK(frame_state.valid());
        let trap = trap_id;
        let needs_frame_state = true;
        let tf_descriptor = get_builtin_call_descriptor(
            trap,
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm(this)),
            StubCallMode::CallBuiltinPointer,
            needs_frame_state,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        ) as *const CallDescriptor;
        let ts_descriptor = TSCallDescriptor::create(
            tf_descriptor,
            CanThrow::new(true),
            LazyDeoptOnThrow::new(false),
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm(this)),
            ptr::null(),
        );
        let new_frame_state = Self::create_frame_state_for_stack_trace(this, frame_state.value());
        let call_target = AssemblerOpInterfaceMaglevAssertTypesReducer::number_constant_f64_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            trap as f64,
        )
        .base;
        AssemblerOpInterfaceMaglevAssertTypesReducer::call_lazy_frame_state_any_or_none::<
            StackCheckLoweringReducer<StoreStoreEliminationReducer<Self>>,
            AssemblerMaglevAssertTypesReducer,
            List1WasmJSLoweringReducer,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_op_index(call_target),
            OptionalV::from_v(new_frame_state),
            ConstVector::new(),
            ts_descriptor,
            OpEffects::new().can_call_anything(),
        );
        AssemblerOpInterfaceMaglevAssertTypesReducer::unreachable_maglev_assert_types_reducer(rt::base_after::<
            AssemblerData,
            _,
            _,
        >(Self::asm(
            this,
        ))); // The trap builtin never returns.
    }

    #[inline]
    pub unsafe fn create_frame_state_for_stack_trace(
        this: *mut Self,
        frame_state: V<EagerFrameState>,
    ) -> V<LazyFrameState> {
        // TODO(dmercadier, dlehmann): Since this frame state is only used for stack
        // trace capturing and unwinding (as execution never resumes here), we could
        // optimize this to construct a simpler frame state (e.g., with empty/dead
        // locals) rather than copying all inputs from the original frame state.
        // Create new FrameState with the correct source position (the position of
        // the trap location).
        let frame_state_op = Operation::cast_mut::<FrameStateOp>(Graph::get_mut(
            AssemblerMaglevAssertTypesReducer::output_graph(Self::asm(this)),
            frame_state.base,
        )) as *const FrameStateOp;
        let data = (*frame_state_op).data;
        let info = (*data).frame_state_info;
        let origin = AssemblerMaglevAssertTypesReducer::current_operation_origin(Self::asm(this));
        // DCHECK(origin.valid());
        let offset = (*GrowingOpIndexSidetable::index(
            Graph::source_positions(AssemblerMaglevAssertTypesReducer::input_graph(Self::asm(this))),
            origin.base,
        ))
        .script_offset();
        let new_info = Zone::make(
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm(this)),
            FrameStateInfo::new(
                BytecodeOffset::new(offset),
                FrameStateInfo::state_combine(info),
                FrameStateInfo::function_info(info),
            ),
        ) as *const FrameStateInfo;
        let new_data = Zone::make(
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm(this)),
            FrameStateData {
                frame_state_info: new_info,
                instructions: (*data).instructions,
                machine_types: (*data).machine_types,
                int_operands: (*data).int_operands,
            },
        );
        AssemblerOpInterfaceMaglevAssertTypesReducer::frame_state_2::<
            LazyFrameState,
            StackCheckLoweringReducer<StoreStoreEliminationReducer<Self>>,
            AssemblerMaglevAssertTypesReducer,
            List1WasmJSLoweringReducer,
            List1WasmJSLoweringReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            OperationT::inputs(frame_state_op as *const OperationT<FrameStateOp>),
            (*frame_state_op).inlined,
            new_data,
        )
    }
}

rt::forward!(WasmJSLoweringReducer as Construct<(), (), (), (), (), (), (), (), (), ()>: construct(this: *mut Self) = Self::construct);
rt::forward!(WasmJSLoweringReducer as Destroy: destroy(this: *mut Self) = Self::destroy);
