// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/stack-check-lowering-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/stack_check_lowering_reducer.rs, or alone.

use super::*;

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
            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                    >(this)),
                    IsolateFieldId::LastYoungAllocation,
                ),
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                    >(this)),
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
                let limit = V::<Word64>::from_op_index(
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::load(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                        >(this)),
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::isolate_field::<
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                            >(this)),
                            IsolateFieldId::JsLimit,
                        ),
                        LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                        MemoryRepresentation::uint_ptr(),
                        0,
                    ),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConditionWithHint::new(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::stack_pointer_greater_than::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), limit, StackCheckKind::JSFunctionEntry), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::call_runtime_lazy_frame_state::<StackGuardWithGapArguments, Object, { StackGuardWithGap::FUNCTION as i32 }, StackGuardWithGap>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), OptionalV::<LazyFrameState>::from_v(frame_state.value()), context, &StackGuardWithGapArguments { gap: AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::stack_check_offset::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))) }, LazyDeoptOnThrow::new(false));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            JSStackCheckOpKind::BuiltinEntry => {
                let stack_limit = V::<Word64>::from_op_index(
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::load_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                        >(this)),
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::isolate_field::<
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                            >(this)),
                            IsolateFieldId::JsLimit,
                        ),
                        MemoryRepresentation::uint_ptr(),
                    ),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConditionWithHint::new(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::stack_pointer_greater_than::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), stack_limit, StackCheckKind::CodeStubAssembler), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::call_runtime_no_arguments::<Object, { RuntimeStackGuard::FUNCTION as i32 }, (), RuntimeStackGuard, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), context, &NoArguments { _empty: 0 });
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            JSStackCheckOpKind::Loop => {
                let limit = V::<Word32>::from_op_index(
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::load(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                        >(this)),
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::isolate_field::<
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                            >(this)),
                            IsolateFieldId::NoHeapWriteInterruptRequest,
                        ),
                        LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                        MemoryRepresentation::uint8(),
                        0,
                    ),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConditionWithHint::new(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConstOrV::<Word32, u32>::from_v(limit), ConstOrV::<Word32, u32>::new(0)), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::call_runtime_lazy_frame_state_no_arguments::<Object, { HandleNoHeapWritesInterrupts::FUNCTION as i32 }, (), HandleNoHeapWritesInterrupts, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), OptionalV::<LazyFrameState>::from_v(frame_state.value()), context, &NoArguments { _empty: 0 }, LazyDeoptOnThrow::new(false));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), &raw mut state);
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
                Graph::all_operations(AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(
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
                (Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            ) && !has_liftoff_frame
            {
                return V::invalid();
            }
            if V8_FLAGS.wasm_growable_stacks.to_bool() {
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
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V::<Word64>::from_op_index(
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                    >(this)),
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::isolate_field::<
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                        >(this)),
                        IsolateFieldId::JsLimit,
                    ),
                    LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                    MemoryRepresentation::uint_ptr(),
                    0,
                ),
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConditionWithHint::new(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::stack_pointer_greater_than::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), limit, StackCheckKind::Wasm), BranchHint::True), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        let gap = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::untag_smi_smi_2::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::stack_check_offset::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))))));
                        let target = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::relocatable_wasm_builtin_call_target_2::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), builtin::WasmStackGuard);
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::call::<AnyOrNone>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                            >(this)),
                            V::<CallTarget>::from_v::<Word64>(target),
                            initializer_list::of(&[gap.base]),
                            entry_ts_call_descriptor,
                            OpEffects::new().can_call_anything(),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), &raw mut state);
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
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm::<
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            >(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let limit = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                    >(this)),
                    IsolateFieldId::NoHeapWriteInterruptRequest,
                ),
                LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                MemoryRepresentation::uint8(),
                0,
            ),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                        >(this)),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConditionWithHint::new(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConstOrV::<Word32, u32>::from_v(limit), ConstOrV::<Word32, u32>::new(0)), BranchHint::True), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let target = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::relocatable_wasm_builtin_call_target_2::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), builtin::WasmStackGuardLoop);
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::call::<AnyOrNone>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                        >(this)),
                        V::<CallTarget>::from_v::<Word64>(target),
                        initializer_list::<OpIndex>::new(),
                        loop_ts_call_descriptor,
                        OpEffects::new().can_call_anything(),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), &raw mut state);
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
            AssemblerOpInterfaceMaglevAssertTypesReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                AssemblerOpInterfaceMaglevAssertTypesReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    IsolateFieldId::LastYoungAllocation,
                ),
                AssemblerOpInterfaceMaglevAssertTypesReducer::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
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
                let limit = V::<Word64>::from_op_index(AssemblerOpInterfaceMaglevAssertTypesReducer::load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    AssemblerOpInterfaceMaglevAssertTypesReducer::isolate_field::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                        IsolateFieldId::JsLimit,
                    ),
                    LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                    MemoryRepresentation::uint_ptr(),
                    0,
                ));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_bind_if_not(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMaglevAssertTypesReducer::stack_pointer_greater_than::<
                                        StoreStoreEliminationReducer<WasmJSLoweringReducer>,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMaglevAssertTypesReducer,
                                        >(
                                            this
                                        )),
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
                            AssemblerOpInterfaceMaglevAssertTypesReducer::call_runtime_lazy_frame_state::<
                                StackGuardWithGapArguments,
                                Object,
                                { StackGuardWithGap::FUNCTION as i32 },
                                StackGuardWithGap,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                OptionalV::<LazyFrameState>::from_v(frame_state.value()),
                                context,
                                &StackGuardWithGapArguments {
                                    gap: AssemblerOpInterfaceMaglevAssertTypesReducer::stack_check_offset::<
                                        StoreStoreEliminationReducer<WasmJSLoweringReducer>,
                                    >(rt::base_after::<AssemblerData, _, _>(
                                        Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
                                    )),
                                },
                                LazyDeoptOnThrow::new(false),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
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
                    V::<Word64>::from_op_index(AssemblerOpInterfaceMaglevAssertTypesReducer::load_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                        AssemblerOpInterfaceMaglevAssertTypesReducer::isolate_field::<(), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                            IsolateFieldId::JsLimit,
                        ),
                        MemoryRepresentation::uint_ptr(),
                    ));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_bind_if_not(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMaglevAssertTypesReducer::stack_pointer_greater_than::<
                                        StoreStoreEliminationReducer<WasmJSLoweringReducer>,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMaglevAssertTypesReducer,
                                        >(
                                            this
                                        )),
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
                            AssemblerOpInterfaceMaglevAssertTypesReducer::call_runtime_no_arguments::<
                                Object,
                                { RuntimeStackGuard::FUNCTION as i32 },
                                (),
                                RuntimeStackGuard,
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                context,
                                &NoArguments { _empty: 0 },
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            JSStackCheckOpKind::Loop => {
                let limit = V::<Word32>::from_op_index(AssemblerOpInterfaceMaglevAssertTypesReducer::load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    AssemblerOpInterfaceMaglevAssertTypesReducer::isolate_field::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                        IsolateFieldId::NoHeapWriteInterruptRequest,
                    ),
                    LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                    MemoryRepresentation::uint8(),
                    0,
                ));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_bind_if_not(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMaglevAssertTypesReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMaglevAssertTypesReducer,
                                        >(
                                            this
                                        )),
                                        ConstOrV::<Word32, u32>::from_v(limit),
                                        ConstOrV::<Word32, u32>::new(0),
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMaglevAssertTypesReducer::call_runtime_lazy_frame_state_no_arguments::<
                                Object,
                                { HandleNoHeapWritesInterrupts::FUNCTION as i32 },
                                (),
                                HandleNoHeapWritesInterrupts,
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                OptionalV::<LazyFrameState>::from_v(frame_state.value()),
                                context,
                                &NoArguments { _empty: 0 },
                                LazyDeoptOnThrow::new(false),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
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
            let range = Graph::all_operations(AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<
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
            if DeadCodeEliminationReducer::<
                StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
            >::is_leaf_function(
                (Self::asm::<AssemblerMaglevAssertTypesReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const DeadCodeEliminationReducer<
                        StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                    >,
            ) && !has_liftoff_frame
            {
                return V::invalid();
            }
            if V8_FLAGS.wasm_growable_stacks.to_bool() {
                // wasm_stack_check should be lowered by GrowableStacksReducer
                // in a special way.
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>,
                >::reduce_wasm_stack_check::<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
                    AssemblerMaglevAssertTypesReducer,
                    GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
                    ReducerBase<
                        GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
                    >,
                    ReducerBase<
                        GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
                    >,
                    GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>,
                    >,
                    kind,
                ));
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
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V::<Word64>::from_op_index(AssemblerOpInterfaceMaglevAssertTypesReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                AssemblerOpInterfaceMaglevAssertTypesReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    IsolateFieldId::JsLimit,
                ),
                LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                MemoryRepresentation::uint_ptr(),
                0,
            ));
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_bind_if_not(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMaglevAssertTypesReducer::stack_pointer_greater_than::<
                                    StoreStoreEliminationReducer<WasmJSLoweringReducer>,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(
                                        Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
                                    ),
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
                        let gap = AssemblerOpInterfaceMaglevAssertTypesReducer::change_int32_to_int_ptr(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMaglevAssertTypesReducer::untag_smi_smi_2::<(), (), (), (), (), ()>(
                                    rt::base_after::<AssemblerData, _, _>(
                                        Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
                                    ),
                                    AssemblerOpInterfaceMaglevAssertTypesReducer::stack_check_offset::<
                                        StoreStoreEliminationReducer<WasmJSLoweringReducer>,
                                    >(rt::base_after::<AssemblerData, _, _>(
                                        Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
                                    )),
                                ),
                            ),
                        );
                        let target =
                            AssemblerOpInterfaceMaglevAssertTypesReducer::relocatable_wasm_builtin_call_target_2::<
                                StoreStoreEliminationReducer<WasmJSLoweringReducer>,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                builtin::WasmStackGuard,
                            );
                        AssemblerOpInterfaceMaglevAssertTypesReducer::call::<AnyOrNone>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                            V::<CallTarget>::from_v::<Word64>(target),
                            initializer_list::of(&[gap.base]),
                            entry_ts_call_descriptor,
                            OpEffects::new().can_call_anything(),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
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
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let limit = V::<Word32>::from_op_index(AssemblerOpInterfaceMaglevAssertTypesReducer::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
            AssemblerOpInterfaceMaglevAssertTypesReducer::isolate_field::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                IsolateFieldId::NoHeapWriteInterruptRequest,
            ),
            LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
            MemoryRepresentation::uint8(),
            0,
        ));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMaglevAssertTypesReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(
                                    this,
                                )),
                                ConstOrV::<Word32, u32>::from_v(limit),
                                ConstOrV::<Word32, u32>::new(0),
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let target = AssemblerOpInterfaceMaglevAssertTypesReducer::relocatable_wasm_builtin_call_target_2::<
                        StoreStoreEliminationReducer<WasmJSLoweringReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                        builtin::WasmStackGuardLoop,
                    );
                    AssemblerOpInterfaceMaglevAssertTypesReducer::call::<AnyOrNone>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                        V::<CallTarget>::from_v::<Word64>(target),
                        initializer_list::<OpIndex>::new(),
                        loop_ts_call_descriptor,
                        OpEffects::new().can_call_anything(),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceMaglevAssertTypesReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::invalid()
    }
}
