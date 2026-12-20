// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-js-lowering-reducer.h

use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{BranchHint, StubCallMode};
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerMaglevAssertTypesReducer, AssemblerOpInterface, ConditionWithHint, Construct,
    ControlFlowHelperIfState, Destroy, GraphEmitterMaglevAssertTypesReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducerMaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, EagerFrameState, LazyFrameState, None_, OpIndex, OptionalV, UntaggedUnion,
    UntaggedUnionWord64, V, WordWithBits,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::operations::{FrameStateOp, OpEffects, Operation, OperationT, TSCallDescriptor};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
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
    pub base: LoadStoreSimplificationReducer<DuplicationOptimizationReducerMaglevAssertTypesReducer>,
    pub isolate: *mut Isolate,
    pub source_positions: *mut SourcePositionTable,
}

impl WasmJSLoweringReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerMaglevAssertTypesReducer>::construct::<
            AssemblerMaglevAssertTypesReducer,
            (),
            AssemblerMaglevAssertTypesReducer,
        >(this as *mut LoadStoreSimplificationReducer<DuplicationOptimizationReducerMaglevAssertTypesReducer>);
        (*this).isolate = PipelineData::isolate(AssemblerMaglevAssertTypesReducer::data(Self::asm(this)));
        (*this).source_positions =
            PipelineData::source_positions(AssemblerMaglevAssertTypesReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerMaglevAssertTypesReducer>::destroy(
            this as *mut LoadStoreSimplificationReducer<DuplicationOptimizationReducerMaglevAssertTypesReducer>,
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
        condition: V<WordWithBits<32>>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        let should_trap: V<WordWithBits<32>> = if negated {
            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::word32_equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                ConstOrVWord32::from_v(condition),
                ConstOrVWord32::new(0),
            )
        } else {
            condition
        };
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_end_if_maglev_assert_types_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConditionWithHint::new(should_trap, BranchHint::False), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Self::lower_wasm_trap(this, frame_state, trap_id);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_finish_if_block_maglev_assert_types_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn lower_wasm_trap(this: *mut Self, frame_state: OptionalV<EagerFrameState>, trap_id: TrapId) {
        // All wasm_trap nodes in JS need to have a FrameState.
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
            StrongAlias::<CanThrowTag, bool>::from_move(true),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let new_frame_state = Self::create_frame_state_for_stack_trace(this, frame_state.value());
        let call_target =
            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::number_constant_f64::<()>(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                trap as f64,
            )
            .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::call_lazy_frame_state::<
            UntaggedUnion<Any, None_>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            V::<UntaggedUnionWord64>::from_op_index(call_target),
            OptionalV::<LazyFrameState>::from_v(new_frame_state),
            ConstVector::<OpIndex>::new(),
            ts_descriptor,
            OpEffects::new().can_call_anything(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::unreachable(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
        ); // The trap builtin never returns.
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
        let frame_state_op = Operation::cast::<FrameStateOp>(Graph::get_mut(
            AssemblerMaglevAssertTypesReducer::output_graph(Self::asm(this)),
            frame_state.base,
        )) as *const FrameStateOp;
        let data = (*frame_state_op).data;
        let info = (*data).frame_state_info;
        let origin = AssemblerMaglevAssertTypesReducer::current_operation_origin(Self::asm(this));
        let offset = (*GrowingOpIndexSidetable::<SourcePosition>::index_const(
            Graph::source_positions(AssemblerMaglevAssertTypesReducer::input_graph(Self::asm(this))),
            origin.base,
        ))
        .script_offset();
        let new_info = Zone::make::<FrameStateInfo>(
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm(this)),
            FrameStateInfo::new(
                BytecodeOffset::new(offset),
                FrameStateInfo::state_combine(info),
                FrameStateInfo::function_info(info),
            ),
        ) as *const FrameStateInfo;
        let new_data = Zone::make::<FrameStateData>(
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm(this)),
            FrameStateData {
                frame_state_info: new_info,
                instructions: (*data).instructions,
                machine_types: (*data).machine_types,
                int_operands: (*data).int_operands,
            },
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::frame_state_lazy_frame_state(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            OperationT::<FrameStateOp>::inputs_const(frame_state_op as *const OperationT<FrameStateOp>),
            (*frame_state_op).inlined,
            new_data,
        )
    }
}

impl Construct<(), (), (), (), (), ()> for WasmJSLoweringReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WasmJSLoweringReducer::construct(this) }
}

impl Destroy for WasmJSLoweringReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmJSLoweringReducer::destroy(this) }
}
