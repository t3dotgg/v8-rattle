// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/stack-check-lowering-reducer.h

use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::template_meta_programming::list::List1GraphVisitor;
use crate::src::codegen::interface_descriptors::NoContextDescriptor;
use crate::src::common::globals::{BranchHint, StubCallMode};
use crate::src::compiler::frame_states::{FrameStateInfo, FrameStateType};
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterface, ConditionWithHint, Construct, ControlFlowHelperIfState, Destroy, EmitProjectionReducer,
    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer, GraphEmitterMaglevAssertTypesReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::{
    DeadCodeEliminationReducer, DeadCodeEliminationReducerEmitProjectionReducer,
};
use crate::src::compiler::turboshaft::graph::{Graph, OperationIterator};
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, LazyFrameState, None_, OpIndex, OptionalV, UntaggedUnion, UntaggedUnionWord64, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, JSStackCheckOpKind, LoadOpKind, OpEffects, Operation, OperationT, TSCallDescriptor,
};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    HandleNoHeapWritesInterrupts, RuntimeStackGuard, StackGuardWithGap, StackGuardWithGapArguments,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerMaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::WasmStackGuardDescriptor;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackCheckLoweringReducer<Next> {
    pub base: Next,
}

impl<Next: Copy> StackCheckLoweringReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct<T, (), (), (), (), ()>,
    {
        <Next as Construct<T, (), (), (), (), ()>>::construct(this as *mut Next);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), ()> for StackCheckLoweringReducer<Next>
where
    Next: Construct<T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { StackCheckLoweringReducer::<Next>::construct::<T>(this) }
}

impl<Next: Copy> Destroy for StackCheckLoweringReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StackCheckLoweringReducer::<Next>::destroy(this) }
}

impl StackCheckLoweringReducer<GrowableStacksReducer> {
    #[inline]
    pub unsafe fn reduce_js_stack_check(
        this: *mut Self,
        context: V<Context>,
        frame_state: OptionalV<LazyFrameState>,
        kind: JSStackCheckOpKind,
    ) -> V<None_> {
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            // The stack check/safepoint might trigger GC, so write barriers cannot be
            // eliminated across it.
            AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::store_off_heap(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::isolate_field_dead_code_elimination_reducer(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, IsolateFieldId::LastYoungAllocation), AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::int_ptr_constant_dead_code_elimination_reducer(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, 0).base, MemoryRepresentation::uint_ptr(), 0);
        }
        match kind {
            JSStackCheckOpKind::FunctionEntry => {
                // Loads of the stack limit should not be load-eliminated as it can be
                // modified by another thread.
                let limit =
                    V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::load(
                        &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::isolate_field_dead_code_elimination_reducer(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            IsolateFieldId::JsLimit,
                        ),
                        LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                        MemoryRepresentation::uint_ptr(),
                        0,
                    ));
                {
                    let mut state = rt::room!(
                        ControlFlowHelperIfState<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >
                    );
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_end_if(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_bind_if_not(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >::stack_pointer_greater_than(
                                        &raw mut (*Self::asm::<
                                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                        >(this))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                                                >,
                                            >,
                                        limit,
                                        StackCheckKind::JSFunctionEntry,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::call_runtime_lazy_frame_state::<
                                StackGuardWithGapArguments,
                                Object,
                                { StackGuardWithGap::FUNCTION as i32 },
                                StackGuardWithGap,
                                StackCheckLoweringReducer<GrowableStacksReducer>,
                                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                List1GraphVisitor,
                            >(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                OptionalV::<LazyFrameState>::from_v(frame_state.value()),
                                context,
                                &StackGuardWithGapArguments {
                                    gap: AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >::stack_check_offset(
                                        &raw mut (*Self::asm::<
                                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                        >(this))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                                                >,
                                            >,
                                    ),
                                },
                                StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_finish_if_block(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            JSStackCheckOpKind::BuiltinEntry => {
                let stack_limit =
                    V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::load_off_heap(
                        &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::isolate_field_dead_code_elimination_reducer(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            IsolateFieldId::JsLimit,
                        ),
                        MemoryRepresentation::uint_ptr(),
                    ));
                {
                    let mut state = rt::room!(
                        ControlFlowHelperIfState<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >
                    );
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_end_if(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_bind_if_not(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >::stack_pointer_greater_than(
                                        &raw mut (*Self::asm::<
                                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                        >(this))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                                                >,
                                            >,
                                        stack_limit,
                                        StackCheckKind::CodeStubAssembler,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::call_runtime_no_arguments::<
                                Object,
                                { RuntimeStackGuard::FUNCTION as i32 },
                                RuntimeStackGuard,
                                StackCheckLoweringReducer<GrowableStacksReducer>,
                                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                List1GraphVisitor,
                            >(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                context,
                                &NoArguments { _empty: 0 },
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_finish_if_block(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            JSStackCheckOpKind::Loop => {
                let limit =
                    V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::load(
                        &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::isolate_field_dead_code_elimination_reducer(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            IsolateFieldId::NoHeapWriteInterruptRequest,
                        ),
                        LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                        MemoryRepresentation::uint8(),
                        0,
                    ));
                {
                    let mut state = rt::room!(
                        ControlFlowHelperIfState<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >
                    );
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_end_if(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_bind_if_not(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >::word32_equal_dead_code_elimination_reducer(
                                        &raw mut (*Self::asm::<
                                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                        >(this))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                                                >,
                                            >,
                                        ConstOrVWord32::from_v(limit),
                                        ConstOrVWord32::new(0),
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::call_runtime_lazy_frame_state_no_arguments::<
                                Object,
                                { HandleNoHeapWritesInterrupts::FUNCTION as i32 },
                                HandleNoHeapWritesInterrupts,
                                StackCheckLoweringReducer<GrowableStacksReducer>,
                                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                List1GraphVisitor,
                            >(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                OptionalV::<LazyFrameState>::from_v(frame_state.value()),
                                context,
                                &NoArguments { _empty: 0 },
                                StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_finish_if_block(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check(this: *mut Self, kind: JSStackCheckOpKind) -> V<None_> {
        if matches!(kind, JSStackCheckOpKind::FunctionEntry) {
            // As an optimization, skip stack checks in leaf functions. Rely on
            // their callers checking the stack height instead.
            // However, if the function contains Liftoff deoptimization targets
            // (indicated by LiftoffFunction frame states), it may deoptimize into
            // unoptimized Liftoff frames. Materializing these larger Liftoff frames
            // during deoptimization requires extra stack space (the stack check gap).
            // We must not eliminate the stack check in this case, even if it is a
            // leaf function, to ensure enough stack space is reserved for deopt.
            let mut has_liftoff_frame = false;
            let range =
                Graph::all_operations_const(AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(
                    Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this),
                ));
            let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
            let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
            while begin.ne(end) {
                let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                let frame_state = Operation::try_cast::<FrameStateOp, { OperationT::<FrameStateOp>::OPCODE as u8 }>(op);
                if !frame_state.is_null() {
                    if matches!(
                        FrameStateInfo::type_((*(*frame_state).data).frame_state_info),
                        FrameStateType::LiftoffFunction
                    ) {
                        has_liftoff_frame = true;
                        break;
                    }
                }
                OperationIterator::<*const Graph>::inc(&raw mut begin);
            }
            if DeadCodeEliminationReducer::<StackCheckLoweringReducer<GrowableStacksReducer>>::is_leaf_function(
                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                    .base_reducer_stack
                    as *const DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            ) && !has_liftoff_frame
            {
                return V::invalid();
            }
            if (*V8_FLAGS.p()).wasm_growable_stacks.to_bool() {
                // wasm_stack_check should be lowered by GrowableStacksReducer
                // in a special way.
                return GrowableStacksReducer::reduce_wasm_stack_check(this as *mut GrowableStacksReducer, kind);
            }
            let entry_call_descriptor = Linkage::get_stub_call_descriptor(
                /* zone */
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                /* descriptor */ &WasmStackGuardDescriptor::new().base.base,
                /* stack parameter count */ 0,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    /* flags */ CallDescriptorFlag::NoFlags,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                StubCallMode::CallWasmRuntimeStub,
            ) as *const CallDescriptor; // stub call mode
            let entry_ts_call_descriptor = TSCallDescriptor::create(
                entry_call_descriptor,
                StrongAlias::<CanThrowTag, bool>::from_move(true),
                StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::load(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::isolate_field_dead_code_elimination_reducer(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, IsolateFieldId::JsLimit), LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()), MemoryRepresentation::uint_ptr(), 0));
            {
                let mut state = rt::room!(
                    ControlFlowHelperIfState<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >
                );
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::control_flow_helper_end_if(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::control_flow_helper_bind_if_not(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >::stack_pointer_greater_than(
                                        &raw mut (*Self::asm::<
                                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                        >(this))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                                                >,
                                            >,
                                        limit,
                                        StackCheckKind::Wasm,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                    {
                        let gap =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::change_int32_to_int_ptr_assembler(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                ConstOrVWord32::from_v(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >::untag_smi_graph_visitor(
                                        &raw mut (*Self::asm::<
                                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                        >(this))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                                                >,
                                            >,
                                        AssemblerOpInterface::<
                                            ReducerBase<
                                                GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                                            >,
                                        >::stack_check_offset(
                                            &raw mut (*Self::asm::<
                                                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                                            >(this))
                                            .base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<
                                                        GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                                                    >,
                                                >,
                                        ),
                                    ),
                                ),
                            );
                        let target = AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::relocatable_wasm_builtin_call_target_assembler(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            builtin::WasmStackGuard,
                        );
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::call::<UntaggedUnion<Any, None_>>(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(target),
                            initializer_list::<OpIndex> {
                                __begin: &[gap.base] as *const [OpIndex; 1] as *const OpIndex,
                                __size: 1,
                            },
                            entry_ts_call_descriptor,
                            OpEffects::new().can_call_anything(),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::control_flow_helper_finish_if_block(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            return V::invalid();
        }
        // TODO(14108): Cache descriptor.
        let loop_call_descriptor = Linkage::get_stub_call_descriptor(
            /* zone */
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm::<
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            >(this)),
            /* descriptor */ &NoContextDescriptor::new().base.base,
            /* stack parameter count */ 0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags */ CallDescriptorFlag::NoFlags,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            StubCallMode::CallWasmRuntimeStub,
        ) as *const CallDescriptor; // stub call mode
        let loop_ts_call_descriptor = TSCallDescriptor::create(
            loop_call_descriptor,
            StrongAlias::<CanThrowTag, bool>::from_move(false),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm::<
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            >(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let limit = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::load(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::isolate_field_dead_code_elimination_reducer(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, IsolateFieldId::NoHeapWriteInterruptRequest), LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()), MemoryRepresentation::uint8(), 0));
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::control_flow_helper_end_if(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::control_flow_helper_bind_if_not(
                        &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::word32_equal_dead_code_elimination_reducer(
                                &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                                    this,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                ConstOrVWord32::from_v(limit),
                                ConstOrVWord32::new(0),
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let target = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::relocatable_wasm_builtin_call_target_assembler(
                        &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        builtin::WasmStackGuardLoop,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::call::<UntaggedUnion<Any, None_>>(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(target), initializer_list::<OpIndex>::new(), loop_ts_call_descriptor, OpEffects::new().can_call_anything());
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::control_flow_helper_finish_if_block(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::invalid()
    }
}

impl StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>> {
    #[inline]
    pub unsafe fn reduce_js_stack_check(
        this: *mut Self,
        context: V<Context>,
        frame_state: OptionalV<LazyFrameState>,
        kind: JSStackCheckOpKind,
    ) -> V<None_> {
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            // The stack check/safepoint might trigger GC, so write barriers cannot be
            // eliminated across it.
            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::store_off_heap(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::isolate_field(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    IsolateFieldId::LastYoungAllocation,
                ),
                AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::int_ptr_constant(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    0,
                )
                .base,
                MemoryRepresentation::uint_ptr(),
                0,
            );
        }
        match kind {
            JSStackCheckOpKind::FunctionEntry => {
                // Loads of the stack limit should not be load-eliminated as it can be
                // modified by another thread.
                let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
                >::load(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::isolate_field(
                        &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                        IsolateFieldId::JsLimit,
                    ),
                    LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                    MemoryRepresentation::uint_ptr(),
                    0,
                ));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_end_if_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_bind_if_not(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::stack_pointer_greater_than(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, limit, StackCheckKind::JSFunctionEntry), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::call_runtime_lazy_frame_state::<StackGuardWithGapArguments, Object, { StackGuardWithGap::FUNCTION as i32 }, StackGuardWithGap, (), (), ()>(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, OptionalV::<LazyFrameState>::from_v(frame_state.value()), context, &StackGuardWithGapArguments { gap: AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::stack_check_offset(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>) }, StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_finish_if_block_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            JSStackCheckOpKind::BuiltinEntry => {
                let stack_limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
                >::load_off_heap(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::isolate_field(
                        &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                        IsolateFieldId::JsLimit,
                    ),
                    MemoryRepresentation::uint_ptr(),
                ));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_end_if_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_bind_if_not(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::stack_pointer_greater_than(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, stack_limit, StackCheckKind::CodeStubAssembler), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::call_runtime_no_arguments::<Object, { RuntimeStackGuard::FUNCTION as i32 }, RuntimeStackGuard, (), (), ()>(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, context, &NoArguments { _empty: 0 });
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_finish_if_block_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            JSStackCheckOpKind::Loop => {
                let limit = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
                >::load(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::isolate_field(
                        &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                        IsolateFieldId::NoHeapWriteInterruptRequest,
                    ),
                    LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                    MemoryRepresentation::uint8(),
                    0,
                ));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_end_if_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_bind_if_not(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::word32_equal(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConstOrVWord32::from_v(limit), ConstOrVWord32::new(0)), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::call_runtime_lazy_frame_state_no_arguments::<Object, { HandleNoHeapWritesInterrupts::FUNCTION as i32 }, HandleNoHeapWritesInterrupts, (), (), ()>(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, OptionalV::<LazyFrameState>::from_v(frame_state.value()), context, &NoArguments { _empty: 0 }, StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_finish_if_block_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check(this: *mut Self, kind: JSStackCheckOpKind) -> V<None_> {
        if matches!(kind, JSStackCheckOpKind::FunctionEntry) {
            // As an optimization, skip stack checks in leaf functions. Rely on
            // their callers checking the stack height instead.
            // However, if the function contains Liftoff deoptimization targets
            // (indicated by LiftoffFunction frame states), it may deoptimize into
            // unoptimized Liftoff frames. Materializing these larger Liftoff frames
            // during deoptimization requires extra stack space (the stack check gap).
            // We must not eliminate the stack check in this case, even if it is a
            // leaf function, to ensure enough stack space is reserved for deopt.
            let mut has_liftoff_frame = false;
            let range = Graph::all_operations_const(AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<
                AssemblerMaglevAssertTypesReducer,
            >(this)));
            let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
            let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
            while begin.ne(end) {
                let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                let frame_state = Operation::try_cast::<FrameStateOp, { OperationT::<FrameStateOp>::OPCODE as u8 }>(op);
                if !frame_state.is_null() {
                    if matches!(
                        FrameStateInfo::type_((*(*frame_state).data).frame_state_info),
                        FrameStateType::LiftoffFunction
                    ) {
                        has_liftoff_frame = true;
                        break;
                    }
                }
                OperationIterator::<*const Graph>::inc(&raw mut begin);
            }
            if DeadCodeEliminationReducerEmitProjectionReducer::is_leaf_function(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *const DeadCodeEliminationReducerEmitProjectionReducer,
            ) && !has_liftoff_frame
            {
                return V::invalid();
            }
            if (*V8_FLAGS.p()).wasm_growable_stacks.to_bool() {
                // wasm_stack_check should be lowered by GrowableStacksReducer
                // in a special way.
                return V::from_op_index(
                    UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_wasm_stack_check::<
                        EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>,
                        AssemblerMaglevAssertTypesReducer,
                        GraphEmitterMaglevAssertTypesReducer,
                        ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
                        ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
                        (),
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>, kind
                    ),
                );
            }
            let entry_call_descriptor = Linkage::get_stub_call_descriptor(
                /* zone */
                AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                /* descriptor */ &WasmStackGuardDescriptor::new().base.base,
                /* stack parameter count */ 0,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    /* flags */ CallDescriptorFlag::NoFlags,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                StubCallMode::CallWasmRuntimeStub,
            ) as *const CallDescriptor; // stub call mode
            let entry_ts_call_descriptor = TSCallDescriptor::create(
                entry_call_descriptor,
                StrongAlias::<CanThrowTag, bool>::from_move(true),
                StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
            >::load(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::isolate_field(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    IsolateFieldId::JsLimit,
                ),
                LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                MemoryRepresentation::uint_ptr(),
                0,
            ));
            {
                let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_end_if_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_bind_if_not(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::stack_pointer_greater_than(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, limit, StackCheckKind::Wasm), BranchHint::True), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        let gap = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::change_int32_to_int_ptr(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::untag_smi(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::stack_check_offset(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>))));
                        let target = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::relocatable_wasm_builtin_call_target(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, builtin::WasmStackGuard);
                        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::call::<
                            UntaggedUnion<Any, None_>,
                        >(
                            &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                            V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(target),
                            initializer_list::<OpIndex> {
                                __begin: &[gap.base] as *const [OpIndex; 1] as *const OpIndex,
                                __size: 1,
                            },
                            entry_ts_call_descriptor,
                            OpEffects::new().can_call_anything(),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_finish_if_block_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            return V::invalid();
        }
        // TODO(14108): Cache descriptor.
        let loop_call_descriptor = Linkage::get_stub_call_descriptor(
            /* zone */
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
            /* descriptor */ &NoContextDescriptor::new().base.base,
            /* stack parameter count */ 0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags */ CallDescriptorFlag::NoFlags,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            StubCallMode::CallWasmRuntimeStub,
        ) as *const CallDescriptor; // stub call mode
        let loop_ts_call_descriptor = TSCallDescriptor::create(
            loop_call_descriptor,
            StrongAlias::<CanThrowTag, bool>::from_move(false),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let limit = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
        >::load(
            &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::isolate_field(
                &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                IsolateFieldId::NoHeapWriteInterruptRequest,
            ),
            LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
            MemoryRepresentation::uint8(),
            0,
        ));
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_end_if_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_bind_if_not(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::word32_equal(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConstOrVWord32::from_v(limit), ConstOrVWord32::new(0)), BranchHint::True), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let target = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::relocatable_wasm_builtin_call_target(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, builtin::WasmStackGuardLoop);
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::call::<
                        UntaggedUnion<Any, None_>,
                    >(
                        &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                        V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(target),
                        initializer_list::<OpIndex>::new(),
                        loop_ts_call_descriptor,
                        OpEffects::new().can_call_anything(),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::control_flow_helper_finish_if_block_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::invalid()
    }
}

pub trait ReduceJsStackCheck: Sized {
    unsafe fn reduce_js_stack_check(
        this: *mut Self,
        context: V<Context>,
        frame_state: OptionalV<LazyFrameState>,
        kind: JSStackCheckOpKind,
    ) -> V<None_>;
}

impl ReduceJsStackCheck for StackCheckLoweringReducer<GrowableStacksReducer> {
    #[inline(always)]
    unsafe fn reduce_js_stack_check(
        this: *mut Self,
        context: V<Context>,
        frame_state: OptionalV<LazyFrameState>,
        kind: JSStackCheckOpKind,
    ) -> V<None_> {
        StackCheckLoweringReducer::<GrowableStacksReducer>::reduce_js_stack_check(this, context, frame_state, kind)
    }
}

impl ReduceJsStackCheck for StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>> {
    #[inline(always)]
    unsafe fn reduce_js_stack_check(
        this: *mut Self,
        context: V<Context>,
        frame_state: OptionalV<LazyFrameState>,
        kind: JSStackCheckOpKind,
    ) -> V<None_> {
        StackCheckLoweringReducer::<StoreStoreEliminationReducer<WasmJSLoweringReducer>>::reduce_js_stack_check(
            this,
            context,
            frame_state,
            kind,
        )
    }
}

pub trait ReduceWasmStackCheck: Sized {
    unsafe fn reduce_wasm_stack_check(this: *mut Self, kind: JSStackCheckOpKind) -> V<None_>;
}

impl ReduceWasmStackCheck for StackCheckLoweringReducer<GrowableStacksReducer> {
    #[inline(always)]
    unsafe fn reduce_wasm_stack_check(this: *mut Self, kind: JSStackCheckOpKind) -> V<None_> {
        StackCheckLoweringReducer::<GrowableStacksReducer>::reduce_wasm_stack_check(this, kind)
    }
}

impl ReduceWasmStackCheck for StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>> {
    #[inline(always)]
    unsafe fn reduce_wasm_stack_check(this: *mut Self, kind: JSStackCheckOpKind) -> V<None_> {
        StackCheckLoweringReducer::<StoreStoreEliminationReducer<WasmJSLoweringReducer>>::reduce_wasm_stack_check(
            this, kind,
        )
    }
}
