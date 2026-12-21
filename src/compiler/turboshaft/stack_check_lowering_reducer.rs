// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/stack-check-lowering-reducer.h

use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::codegen::interface_descriptors::NoContextDescriptor;
use crate::src::common::globals::{BranchHint, StubCallMode};
use crate::src::compiler::frame_states::FrameStateType;
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceMaglevAssertTypesReducer, ConditionWithHint,
    ControlFlowHelperIfStateDeadCodeEliminationReducer, ControlFlowHelperIfStateMaglevAssertTypesReducer,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::index::{ConstOrV, LazyFrameState, None_, OptionalV, V, Word32, Word64};
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, JSStackCheckOpKind, LoadOpKind, OpEffects, OperationT, TSCallDescriptor,
};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    HandleNoHeapWritesInterrupts, RuntimeStackGuard, StackGuardWithGap, StackGuardWithGapArguments,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    Construct_3, Destroy, ReduceJsStackCheckWithContext, ReduceWasmStackCheckWithKind, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::WasmStackGuardDescriptor;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackCheckLoweringReducer<Next> {
    pub base: Next,
}

rt::derives!([Next: Copy] StackCheckLoweringReducer<Next>, base: Next);

impl StackCheckLoweringReducer<GrowableStacksReducer> {
    #[inline]
    pub unsafe fn construct(&self) { GrowableStacksReducer::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { GrowableStacksReducer::destroy(self); }

    #[inline]
    pub unsafe fn reduce_js_stack_check(
        &self,
        context: V<Context>,
        frame_state: OptionalV<LazyFrameState>,
        kind: JSStackCheckOpKind,
    ) -> V<None_> {
        if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            // The stack check/safepoint might trigger GC, so write barriers cannot be
            // eliminated across it.
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .store_off_heap(
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .isolate_field(IsolateFieldId::LastYoungAllocation),
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .int_ptr_constant(0)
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
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .load(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .isolate_field(IsolateFieldId::JsLimit),
                        Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                        MemoryRepresentation::uint_ptr(),
                        0,
                    ),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
                if rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .stack_pointer_greater_than(limit, StackCheckKind::JSFunctionEntry),
                        BranchHint::True,
                    ),
                    state.p(),
                ) {
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .call_runtime_lazy_frame_state::<StackGuardWithGap, _, Object, 0, false, ()>(
                        OptionalV::from_v(frame_state.value()),
                        context,
                        Ptr::to(&mut StackGuardWithGapArguments {
                            gap: rt::base_after!(
                                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                            )
                            .stack_check_offset(),
                        }),
                        LazyDeoptOnThrow::new(false),
                    );
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_end_if(state.p());
            }
            JSStackCheckOpKind::BuiltinEntry => {
                let stack_limit = V::<Word64>::from_op_index(
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .load_off_heap(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .isolate_field(IsolateFieldId::JsLimit),
                        MemoryRepresentation::uint_ptr(),
                    ),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
                if rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .stack_pointer_greater_than(stack_limit, StackCheckKind::CodeStubAssembler),
                        BranchHint::True,
                    ),
                    state.p(),
                ) {
                    rt::base_after!(self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(), AssemblerData, AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer).call_runtime::<RuntimeStackGuard, _, Object, { RuntimeStackGuard::FUNCTION as i32 }, { RuntimeStackGuard::CAN_TRIGGER_LAZY_DEOPT }, ()>(context, Ptr::to(&mut NoArguments { _empty: 0 }));
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_end_if(state.p());
            }
            JSStackCheckOpKind::Loop => {
                let limit = V::<Word32>::from_op_index(
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .load(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .isolate_field(IsolateFieldId::NoHeapWriteInterruptRequest),
                        Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                        MemoryRepresentation::uint8(),
                        0,
                    ),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
                if rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .word32_equal(<ConstOrV<Word32, u32>>::from_v(limit), <ConstOrV<Word32, u32>>::new(0)),
                        BranchHint::True,
                    ),
                    state.p(),
                ) {
                    rt::base_after!(self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(), AssemblerData, AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer).call_runtime_lazy_frame_state::<HandleNoHeapWritesInterrupts, _, Object, { HandleNoHeapWritesInterrupts::FUNCTION as i32 }, { HandleNoHeapWritesInterrupts::CAN_TRIGGER_LAZY_DEOPT }, ()>(OptionalV::from_v(frame_state.value()), context, Ptr::to(&mut NoArguments { _empty: 0 }), LazyDeoptOnThrow::new(false));
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_end_if(state.p());
            }
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check(&self, kind: JSStackCheckOpKind) -> V<None_> {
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
            let range = self
                .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                .input_graph()
                .all_operations();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let op = begin.deref_const();
                let frame_state = op.try_cast::<FrameStateOp, { OperationT::<FrameStateOp>::OPCODE as u8 }>();
                if !frame_state.is_null() {
                    if matches!(frame_state.data.frame_state_info.type_(), FrameStateType::LiftoffFunction) {
                        has_liftoff_frame = true;
                        break;
                    }
                }
                begin.inc();
            }
            if rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>
            )
            .is_leaf_function()
                && !has_liftoff_frame
            {
                return V::invalid();
            }
            if V8_FLAGS.wasm_growable_stacks.to_value() {
                // wasm_stack_check should be lowered by GrowableStacksReducer
                // in a special way.
                return GrowableStacksReducer::reduce_wasm_stack_check(self, kind);
            }
            let entry_call_descriptor = Linkage::get_stub_call_descriptor(
                /* zone */
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().graph_zone(),
                /* descriptor */ Ptr::to(&mut WasmStackGuardDescriptor::new().base.base),
                /* stack parameter count */ 0,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    /* flags */ CallDescriptorFlag::NoFlags,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                StubCallMode::CallWasmRuntimeStub,
            ); // stub call mode
            let entry_ts_call_descriptor = TSCallDescriptor::create(
                entry_call_descriptor,
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().graph_zone(),
                Ptr::null(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .load(
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .isolate_field(IsolateFieldId::JsLimit),
                    Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                    MemoryRepresentation::uint_ptr(),
                    0,
                ),
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
                if rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .stack_pointer_greater_than(limit, StackCheckKind::Wasm),
                        BranchHint::True,
                    ),
                    state.p(),
                ) {
                    let gap = rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .change_int32_to_int_ptr(ConstOrV::from_v(
                        rt::base_after!(
                            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .untag_smi(
                            rt::base_after!(
                                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                            )
                            .stack_check_offset(),
                        ),
                    ));
                    let target = rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .relocatable_wasm_builtin_call_target(builtin::WasmStackGuard);
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .call(
                        V::from_v_word64_word_with_bits(target),
                        initializer_list::of(&[gap.base]),
                        entry_ts_call_descriptor,
                        OpEffects::new().can_call_anything(),
                    );
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_end_if(state.p());
            }
            return V::invalid();
        }
        // DCHECK_EQ(kind, WasmStackCheckOp::Kind::Loop);
        // TODO(14108): Cache descriptor.
        let loop_call_descriptor = Linkage::get_stub_call_descriptor(
            /* zone */ self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().graph_zone(),
            /* descriptor */ Ptr::to(&mut NoContextDescriptor::new().base.base),
            /* stack parameter count */ 0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags */ CallDescriptorFlag::NoFlags,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            StubCallMode::CallWasmRuntimeStub,
        ); // stub call mode
        let loop_ts_call_descriptor = TSCallDescriptor::create(
            loop_call_descriptor,
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().graph_zone(),
            Ptr::null(),
        );
        let limit = V::<Word32>::from_op_index(
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .load(
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .isolate_field(IsolateFieldId::NoHeapWriteInterruptRequest),
                Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                MemoryRepresentation::uint8(),
                0,
            ),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
            if rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .control_flow_helper_bind_if_not(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .word32_equal(<ConstOrV<Word32, u32>>::from_v(limit), <ConstOrV<Word32, u32>>::new(0)),
                    BranchHint::True,
                ),
                state.p(),
            ) {
                let target = rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .relocatable_wasm_builtin_call_target(builtin::WasmStackGuardLoop);
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .call(
                    V::from_v_word64_word_with_bits(target),
                    initializer_list::new(),
                    loop_ts_call_descriptor,
                    OpEffects::new().can_call_anything(),
                );
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        V::invalid()
    }
}

impl StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>> {
    #[inline]
    pub unsafe fn construct(&self) { StoreStoreEliminationReducer::<WasmJSLoweringReducer>::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { StoreStoreEliminationReducer::<WasmJSLoweringReducer>::destroy(self); }

    #[inline]
    pub unsafe fn reduce_js_stack_check(
        &self,
        context: V<Context>,
        frame_state: OptionalV<LazyFrameState>,
        kind: JSStackCheckOpKind,
    ) -> V<None_> {
        if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            // The stack check/safepoint might trigger GC, so write barriers cannot be
            // eliminated across it.
            rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .store_off_heap(
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .isolate_field(IsolateFieldId::LastYoungAllocation),
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .int_ptr_constant(0)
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
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .load(
                        rt::base_after!(
                            self.asm::<AssemblerMaglevAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMaglevAssertTypesReducer
                        )
                        .isolate_field(IsolateFieldId::JsLimit),
                        Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                        MemoryRepresentation::uint_ptr(),
                        0,
                    ),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
                if rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm::<AssemblerMaglevAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMaglevAssertTypesReducer
                        )
                        .stack_pointer_greater_than(limit, StackCheckKind::JSFunctionEntry),
                        BranchHint::True,
                    ),
                    state.p(),
                ) {
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .call_runtime_lazy_frame_state::<StackGuardWithGap, _, Object, 0, false, ()>(
                        OptionalV::from_v(frame_state.value()),
                        context,
                        Ptr::to(&mut StackGuardWithGapArguments {
                            gap: rt::base_after!(
                                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMaglevAssertTypesReducer
                            )
                            .stack_check_offset(),
                        }),
                        LazyDeoptOnThrow::new(false),
                    );
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .control_flow_helper_end_if(state.p());
            }
            JSStackCheckOpKind::BuiltinEntry => {
                let stack_limit = V::<Word64>::from_op_index(
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .load_off_heap(
                        rt::base_after!(
                            self.asm::<AssemblerMaglevAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMaglevAssertTypesReducer
                        )
                        .isolate_field(IsolateFieldId::JsLimit),
                        MemoryRepresentation::uint_ptr(),
                    ),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
                if rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm::<AssemblerMaglevAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMaglevAssertTypesReducer
                        )
                        .stack_pointer_greater_than(stack_limit, StackCheckKind::CodeStubAssembler),
                        BranchHint::True,
                    ),
                    state.p(),
                ) {
                    rt::base_after!(self.asm::<AssemblerMaglevAssertTypesReducer>(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer).call_runtime::<RuntimeStackGuard, _, Object, { RuntimeStackGuard::FUNCTION as i32 }, { RuntimeStackGuard::CAN_TRIGGER_LAZY_DEOPT }, ()>(context, Ptr::to(&mut NoArguments { _empty: 0 }));
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .control_flow_helper_end_if(state.p());
            }
            JSStackCheckOpKind::Loop => {
                let limit = V::<Word32>::from_op_index(
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .load(
                        rt::base_after!(
                            self.asm::<AssemblerMaglevAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMaglevAssertTypesReducer
                        )
                        .isolate_field(IsolateFieldId::NoHeapWriteInterruptRequest),
                        Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                        MemoryRepresentation::uint8(),
                        0,
                    ),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
                if rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm::<AssemblerMaglevAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMaglevAssertTypesReducer
                        )
                        .word32_equal(<ConstOrV<Word32, u32>>::from_v(limit), <ConstOrV<Word32, u32>>::new(0)),
                        BranchHint::True,
                    ),
                    state.p(),
                ) {
                    rt::base_after!(self.asm::<AssemblerMaglevAssertTypesReducer>(), AssemblerData, AssemblerOpInterfaceMaglevAssertTypesReducer).call_runtime_lazy_frame_state::<HandleNoHeapWritesInterrupts, _, Object, { HandleNoHeapWritesInterrupts::FUNCTION as i32 }, { HandleNoHeapWritesInterrupts::CAN_TRIGGER_LAZY_DEOPT }, ()>(OptionalV::from_v(frame_state.value()), context, Ptr::to(&mut NoArguments { _empty: 0 }), LazyDeoptOnThrow::new(false));
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .control_flow_helper_end_if(state.p());
            }
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check(&self, kind: JSStackCheckOpKind) -> V<None_> {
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
            let range = self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph().all_operations();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let op = begin.deref_const();
                let frame_state = op.try_cast::<FrameStateOp, { OperationT::<FrameStateOp>::OPCODE as u8 }>();
                if !frame_state.is_null() {
                    if matches!(frame_state.data.frame_state_info.type_(), FrameStateType::LiftoffFunction) {
                        has_liftoff_frame = true;
                        break;
                    }
                }
                begin.inc();
            }
            if rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                DeadCodeEliminationReducer<
                    StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                >
            )
            .is_leaf_function()
                && !has_liftoff_frame
            {
                return V::invalid();
            }
            if V8_FLAGS.wasm_growable_stacks.to_value() {
                // wasm_stack_check should be lowered by GrowableStacksReducer
                // in a special way.
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>,
                >::reduce_wasm_stack_check(self, kind));
            }
            let entry_call_descriptor = Linkage::get_stub_call_descriptor(
                /* zone */ self.asm::<AssemblerMaglevAssertTypesReducer>().graph_zone(),
                /* descriptor */ Ptr::to(&mut WasmStackGuardDescriptor::new().base.base),
                /* stack parameter count */ 0,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    /* flags */ CallDescriptorFlag::NoFlags,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                StubCallMode::CallWasmRuntimeStub,
            ); // stub call mode
            let entry_ts_call_descriptor = TSCallDescriptor::create(
                entry_call_descriptor,
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                self.asm::<AssemblerMaglevAssertTypesReducer>().graph_zone(),
                Ptr::null(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .load(
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .isolate_field(IsolateFieldId::JsLimit),
                    Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                    MemoryRepresentation::uint_ptr(),
                    0,
                ),
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
                if rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm::<AssemblerMaglevAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMaglevAssertTypesReducer
                        )
                        .stack_pointer_greater_than(limit, StackCheckKind::Wasm),
                        BranchHint::True,
                    ),
                    state.p(),
                ) {
                    let gap = rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .change_int32_to_int_ptr(ConstOrV::from_v(
                        rt::base_after!(
                            self.asm::<AssemblerMaglevAssertTypesReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMaglevAssertTypesReducer
                        )
                        .untag_smi(
                            rt::base_after!(
                                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMaglevAssertTypesReducer
                            )
                            .stack_check_offset(),
                        ),
                    ));
                    let target = rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .relocatable_wasm_builtin_call_target(builtin::WasmStackGuard);
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .call(
                        V::from_v_word64_word_with_bits(target),
                        initializer_list::of(&[gap.base]),
                        entry_ts_call_descriptor,
                        OpEffects::new().can_call_anything(),
                    );
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .control_flow_helper_end_if(state.p());
            }
            return V::invalid();
        }
        // DCHECK_EQ(kind, WasmStackCheckOp::Kind::Loop);
        // TODO(14108): Cache descriptor.
        let loop_call_descriptor = Linkage::get_stub_call_descriptor(
            /* zone */ self.asm::<AssemblerMaglevAssertTypesReducer>().graph_zone(),
            /* descriptor */ Ptr::to(&mut NoContextDescriptor::new().base.base),
            /* stack parameter count */ 0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags */ CallDescriptorFlag::NoFlags,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            StubCallMode::CallWasmRuntimeStub,
        ); // stub call mode
        let loop_ts_call_descriptor = TSCallDescriptor::create(
            loop_call_descriptor,
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            self.asm::<AssemblerMaglevAssertTypesReducer>().graph_zone(),
            Ptr::null(),
        );
        let limit = V::<Word32>::from_op_index(
            rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .load(
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .isolate_field(IsolateFieldId::NoHeapWriteInterruptRequest),
                Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                MemoryRepresentation::uint8(),
                0,
            ),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMaglevAssertTypesReducer);
            if rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .control_flow_helper_bind_if_not(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .word32_equal(<ConstOrV<Word32, u32>>::from_v(limit), <ConstOrV<Word32, u32>>::new(0)),
                    BranchHint::True,
                ),
                state.p(),
            ) {
                let target = rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .relocatable_wasm_builtin_call_target(builtin::WasmStackGuardLoop);
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .call(
                    V::from_v_word64_word_with_bits(target),
                    initializer_list::new(),
                    loop_ts_call_descriptor,
                    OpEffects::new().can_call_anything(),
                );
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        V::invalid()
    }
}

rt::forward!(StackCheckLoweringReducer<GrowableStacksReducer> as Construct_3: construct(&self) = Self::construct);
rt::forward!(StackCheckLoweringReducer<GrowableStacksReducer> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>> as Construct_3: construct(&self) = Self::construct);
rt::forward!(StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>> as Destroy: destroy(&self) = Self::destroy);

impl<Next: Copy> StackCheckLoweringReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }
}

rt::forward!(StackCheckLoweringReducer<GrowableStacksReducer> as ReduceJsStackCheckWithContext: reduce_js_stack_check(&self, context: V<Context>, frame_state: OptionalV<LazyFrameState>, kind: JSStackCheckOpKind) -> V<None_> = Self::reduce_js_stack_check);
rt::forward!(StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>> as ReduceJsStackCheckWithContext: reduce_js_stack_check(&self, context: V<Context>, frame_state: OptionalV<LazyFrameState>, kind: JSStackCheckOpKind) -> V<None_> = Self::reduce_js_stack_check);
rt::forward!(StackCheckLoweringReducer<GrowableStacksReducer> as ReduceWasmStackCheckWithKind: reduce_wasm_stack_check(&self, kind: JSStackCheckOpKind) -> V<None_> = Self::reduce_wasm_stack_check);
rt::forward!(StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>> as ReduceWasmStackCheckWithKind: reduce_wasm_stack_check(&self, kind: JSStackCheckOpKind) -> V<None_> = Self::reduce_wasm_stack_check);
