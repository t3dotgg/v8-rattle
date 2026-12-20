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
use crate::src::codegen::interface_descriptors::NoContextDescriptor;
use crate::src::common::globals::{branch_hint, stub_call_mode};
use crate::src::compiler::frame_states::{FrameStateInfo, frame_state_type};
use crate::src::compiler::globals::stack_check_kind;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, Assembler_GraphVisitor_46d9,
    Assembler_GraphVisitor_81c9, ConditionWithHint, GraphEmitter_002e, GraphEmitter_2ebf, ReducerBase,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::{
    DeadCodeEliminationReducer, DeadCodeEliminationReducer_ca24,
};
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator};
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer_5e3e;
use crate::src::compiler::turboshaft::index::{
    CallTarget, ConstOrV_Word32_u32, LazyFrameState, None_, OpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, JSStackCheckOp_Kind, LoadOp_Kind, OpEffects, Operation, OperationT, TSCallDescriptor,
    js_stack_check_op_kind,
};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::runtime_StackGuardWithGap_Arguments;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_5f26;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer_a4ab;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::interface_descriptors::WasmStackGuardDescriptor;
use crate::src::objects::contexts::Context;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackCheckLoweringReducer<Next> {
    pub base: Next,
}

impl StackCheckLoweringReducer<GrowableStacksReducer_5e3e> {
    #[inline]
    pub unsafe fn turboshaft_ctor_4fa93(this: *mut Self) {
        GrowableStacksReducer_5e3e::ctor(this as *mut GrowableStacksReducer_5e3e);
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_49dca(this: *mut Self) {
        GrowableStacksReducer_5e3e::dtor(this as *mut GrowableStacksReducer_5e3e);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceJSStackCheck_V_Context_OptionalV_LazyFrameState_Kind_69fca(
        this: *mut Self,
        context: V<Context>,
        frame_state: OptionalV<LazyFrameState>,
        kind: JSStackCheckOp_Kind,
    ) -> V<None_> {
        if FlagValues::verify_write_barriers.to_bool() {
            // The stack check/safepoint might trigger GC, so write barriers cannot be
            // eliminated across it.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_340f2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IsolateField_IsolateFieldId_83810(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kLastYoungAllocation), AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IntPtrConstant_isize_dcd0d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, 0).base, MemoryRepresentation::UintPtr(), 0);
        }
        match kind {
            js_stack_check_op_kind::kFunctionEntry => {
                // Loads of the stack limit should not be load-eliminated as it can be
                // modified by another thread.
                let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_d60fb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IsolateField_IsolateFieldId_83810(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kJsLimit), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::UintPtr(), 0));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_002e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5013a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_4a7f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_StackPointerGreaterThan_V_Word64_StackCheckKind_f49f8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, limit, stack_check_kind::kJSFunctionEntry), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_CallRuntime_StackGuardWithGap_OptionalV_LazyFrameState_V_Context_Arguments_re_30d78(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state.value()), context, &runtime_StackGuardWithGap_Arguments { gap: AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_StackCheckOffset_32bdb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base) }, StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_1d6f5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
            js_stack_check_op_kind::kBuiltinEntry => {
                let stack_limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_eff30(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IsolateField_IsolateFieldId_83810(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kJsLimit), MemoryRepresentation::UintPtr()));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_002e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5013a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_4a7f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_StackPointerGreaterThan_V_Word64_StackCheckKind_f49f8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, stack_limit, stack_check_kind::kCodeStubAssembler), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_CallRuntime_StackGuard_V_Context_NoArguments_ref_4065_3ccdd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, context, &CallDescriptorBuilder_NoArguments { _empty: 0 });
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_1d6f5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
            js_stack_check_op_kind::kLoop => {
                let limit = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_d60fb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IsolateField_IsolateFieldId_83810(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kNoHeapWriteInterruptRequest), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::Uint8(), 0));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_002e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5013a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_4a7f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d1d1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(limit), ConstOrV_Word32_u32::new(0)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_CallRuntime_HandleNoHeapWritesInterrupts_OptionalV_LazyFrameState_V_Context_NoArguments__15fba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state.value()), context, &CallDescriptorBuilder_NoArguments { _empty: 0 }, StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_1d6f5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
            _ => {}
        }
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmStackCheck_Kind_13aec(this: *mut Self, kind: JSStackCheckOp_Kind) -> V<None_> {
        if kind == js_stack_check_op_kind::kFunctionEntry {
            // As an optimization, skip stack checks in leaf functions. Rely on
            // their callers checking the stack height instead.
            // However, if the function contains Liftoff deoptimization targets
            // (indicated by kLiftoffFunction frame states), it may deoptimize into
            // unoptimized Liftoff frames. Materializing these larger Liftoff frames
            // during deoptimization requires extra stack space (the stack check gap).
            // We must not eliminate the stack check in this case, even if it is a
            // leaf function, to ensure enough stack space is reserved for deopt.
            let mut has_liftoff_frame = false;
            let range_1 = Graph::AllOperations_const(Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<
                Assembler_GraphVisitor_81c9,
            >(this)));
            let mut begin_1 =
                iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
            let end_1 =
                iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
            while begin_1.op_ne(end_1) {
                let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
                let frame_state = Operation::turboshaft_TryCast_const_1024_c504d::<
                    FrameStateOp,
                    { OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 },
                >(op);
                if !frame_state.is_null() {
                    if FrameStateInfo::type_((*(*frame_state).data).frame_state_info)
                        == frame_state_type::kLiftoffFunction
                    {
                        has_liftoff_frame = true;
                        break;
                    }
                }
                Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
            }
            if DeadCodeEliminationReducer::<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>::IsLeafFunction(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base,
            ) && !has_liftoff_frame
            {
                return V::<None_>::Invalid();
            }
            if (*v8_flags.p()).wasm_growable_stacks.to_bool() {
                // WasmStackCheck should be lowered by GrowableStacksReducer
                // in a special way.
                return GrowableStacksReducer_5e3e::ReduceWasmStackCheck(this as *mut GrowableStacksReducer_5e3e, kind);
            }
            let entry_call_descriptor = Linkage::GetStubCallDescriptor(
                /* zone */
                Assembler_GraphVisitor_81c9::graph_zone(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
                /* descriptor */ &WasmStackGuardDescriptor::new().base.base,
                /* stack parameter count */ 0,
                Flags::<u32, u32>::base_new_T_a7beb(/* flags */ CallDescriptor::kNoFlags),
                Flags::<u8, u8>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
                stub_call_mode::kCallWasmRuntimeStub,
            ) as *const CallDescriptor; // stub call mode
            let entry_ts_call_descriptor = TSCallDescriptor::Create(
                entry_call_descriptor,
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
                StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
                Assembler_GraphVisitor_81c9::graph_zone(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_d60fb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IsolateField_IsolateFieldId_83810(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kJsLimit), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::UintPtr(), 0));
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_002e>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5013a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_4a7f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_StackPointerGreaterThan_V_Word64_StackCheckKind_f49f8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, limit, stack_check_kind::kWasm), branch_hint::kTrue), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        let gap = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_072c3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_UntagSmi_V_Smi_7c264(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_StackCheckOffset_32bdb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base))));
                        let target = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_RelocatableWasmBuiltinCallTarget_Builtin_f0793(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, builtin::WasmStackGuard);
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_25eca(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(target), initializer_list::<OpIndex> { __begin_: &[gap.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, entry_ts_call_descriptor, OpEffects::new().CanCallAnything());
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_1d6f5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
            return V::<None_>::Invalid();
        }
        // TODO(14108): Cache descriptor.
        let loop_call_descriptor = Linkage::GetStubCallDescriptor(
            /* zone */ Assembler_GraphVisitor_81c9::graph_zone(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
            /* descriptor */ &NoContextDescriptor::new().base.base,
            /* stack parameter count */ 0,
            Flags::<u32, u32>::base_new_T_a7beb(/* flags */ CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
            stub_call_mode::kCallWasmRuntimeStub,
        ) as *const CallDescriptor; // stub call mode
        let loop_ts_call_descriptor = TSCallDescriptor::Create(
            loop_call_descriptor,
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_81c9::graph_zone(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let limit = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_d60fb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IsolateField_IsolateFieldId_83810(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kNoHeapWriteInterruptRequest), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::Uint8(), 0));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_002e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5013a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_4a7f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d1d1d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(limit), ConstOrV_Word32_u32::new(0)), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let target = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_RelocatableWasmBuiltinCallTarget_Builtin_f0793(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, builtin::WasmStackGuardLoop);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_25eca(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(target), initializer_list::<OpIndex>::new(), loop_ts_call_descriptor, OpEffects::new().CanCallAnything());
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_1d6f5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V::<None_>::Invalid()
    }
}

impl StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_5bcfa(this: *mut Self) {
        StoreStoreEliminationReducer::<WasmJSLoweringReducer_a4ab>::turboshaft_ctor_25479(
            this as *mut StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_fc304(this: *mut Self) {
        StoreStoreEliminationReducer::<WasmJSLoweringReducer_a4ab>::turboshaft_dtor_969d9(
            this as *mut StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceJSStackCheck_V_Context_OptionalV_LazyFrameState_Kind_58598(
        this: *mut Self,
        context: V<Context>,
        frame_state: OptionalV<LazyFrameState>,
        kind: JSStackCheckOp_Kind,
    ) -> V<None_> {
        if FlagValues::verify_write_barriers.to_bool() {
            // The stack check/safepoint might trigger GC, so write barriers cannot be
            // eliminated across it.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_6ff65(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_IsolateField_IsolateFieldId_363cf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kLastYoungAllocation), AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_IntPtrConstant_isize_80c64(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, 0).base, MemoryRepresentation::UintPtr(), 0);
        }
        match kind {
            js_stack_check_op_kind::kFunctionEntry => {
                // Loads of the stack limit should not be load-eliminated as it can be
                // modified by another thread.
                let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_dc0b8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_IsolateField_IsolateFieldId_363cf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kJsLimit), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::UintPtr(), 0));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2ebf>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_87b5b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_a84ee(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_StackPointerGreaterThan_V_Word64_StackCheckKind_dbb0d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, limit, stack_check_kind::kJSFunctionEntry), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_CallRuntime_StackGuardWithGap_OptionalV_LazyFrameState_V_Context_Arguments_re_f3681(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state.value()), context, &runtime_StackGuardWithGap_Arguments { gap: AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_StackCheckOffset_0bae3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base) }, StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6dce8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
            js_stack_check_op_kind::kBuiltinEntry => {
                let stack_limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_15c1f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_IsolateField_IsolateFieldId_363cf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kJsLimit), MemoryRepresentation::UintPtr()));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2ebf>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_87b5b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_a84ee(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_StackPointerGreaterThan_V_Word64_StackCheckKind_dbb0d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, stack_limit, stack_check_kind::kCodeStubAssembler), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_CallRuntime_StackGuard_V_Context_NoArguments_ref_4065_dc460(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, context, &CallDescriptorBuilder_NoArguments { _empty: 0 });
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6dce8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
            js_stack_check_op_kind::kLoop => {
                let limit = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_dc0b8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_IsolateField_IsolateFieldId_363cf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kNoHeapWriteInterruptRequest), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::Uint8(), 0));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2ebf>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_87b5b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_a84ee(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a15a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(limit), ConstOrV_Word32_u32::new(0)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_CallRuntime_HandleNoHeapWritesInterrupts_OptionalV_LazyFrameState_V_Context_NoArguments__0f29b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state.value()), context, &CallDescriptorBuilder_NoArguments { _empty: 0 }, StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6dce8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
            _ => {}
        }
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWasmStackCheck_Kind_4e3fd(this: *mut Self, kind: JSStackCheckOp_Kind) -> V<None_> {
        if kind == js_stack_check_op_kind::kFunctionEntry {
            // As an optimization, skip stack checks in leaf functions. Rely on
            // their callers checking the stack height instead.
            // However, if the function contains Liftoff deoptimization targets
            // (indicated by kLiftoffFunction frame states), it may deoptimize into
            // unoptimized Liftoff frames. Materializing these larger Liftoff frames
            // during deoptimization requires extra stack space (the stack check gap).
            // We must not eliminate the stack check in this case, even if it is a
            // leaf function, to ensure enough stack space is reserved for deopt.
            let mut has_liftoff_frame = false;
            let range_1 = Graph::AllOperations_const(Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<
                Assembler_GraphVisitor_46d9,
            >(this)));
            let mut begin_1 =
                iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
            let end_1 =
                iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
            while begin_1.op_ne(end_1) {
                let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
                let frame_state = Operation::turboshaft_TryCast_const_1024_c504d::<
                    FrameStateOp,
                    { OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 },
                >(op);
                if !frame_state.is_null() {
                    if FrameStateInfo::type_((*(*frame_state).data).frame_state_info)
                        == frame_state_type::kLiftoffFunction
                    {
                        has_liftoff_frame = true;
                        break;
                    }
                }
                Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
            }
            if DeadCodeEliminationReducer_ca24::IsLeafFunction(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_46d9>(this))
                    .base_GraphVisitor_d752
                    .base
                    .base
                    .base
                    .base
                    .base,
            ) && !has_liftoff_frame
            {
                return V::<None_>::Invalid();
            }
            if (*v8_flags.p()).wasm_growable_stacks.to_bool() {
                // WasmStackCheck should be lowered by GrowableStacksReducer
                // in a special way.
                return V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_5f26>::turboshaft_ReduceWasmStackCheck_Kind_Kind_147_95f22(this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>, kind));
            }
            let entry_call_descriptor = Linkage::GetStubCallDescriptor(
                /* zone */
                Assembler_GraphVisitor_46d9::graph_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
                /* descriptor */ &WasmStackGuardDescriptor::new().base.base,
                /* stack parameter count */ 0,
                Flags::<u32, u32>::base_new_T_a7beb(/* flags */ CallDescriptor::kNoFlags),
                Flags::<u8, u8>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
                stub_call_mode::kCallWasmRuntimeStub,
            ) as *const CallDescriptor; // stub call mode
            let entry_ts_call_descriptor = TSCallDescriptor::Create(
                entry_call_descriptor,
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
                StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
                Assembler_GraphVisitor_46d9::graph_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_dc0b8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_IsolateField_IsolateFieldId_363cf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kJsLimit), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::UintPtr(), 0));
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2ebf>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_87b5b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_a84ee(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_StackPointerGreaterThan_V_Word64_StackCheckKind_dbb0d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, limit, stack_check_kind::kWasm), branch_hint::kTrue), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        let gap = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_d787c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_UntagSmi_V_Smi_a0223(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_StackCheckOffset_0bae3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base))));
                        let target = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_RelocatableWasmBuiltinCallTarget_Builtin_b2d8c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, builtin::WasmStackGuard);
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_95d32(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(target), initializer_list::<OpIndex> { __begin_: &[gap.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, entry_ts_call_descriptor, OpEffects::new().CanCallAnything());
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6dce8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
            return V::<None_>::Invalid();
        }
        // TODO(14108): Cache descriptor.
        let loop_call_descriptor = Linkage::GetStubCallDescriptor(
            /* zone */ Assembler_GraphVisitor_46d9::graph_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
            /* descriptor */ &NoContextDescriptor::new().base.base,
            /* stack parameter count */ 0,
            Flags::<u32, u32>::base_new_T_a7beb(/* flags */ CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
            stub_call_mode::kCallWasmRuntimeStub,
        ) as *const CallDescriptor; // stub call mode
        let loop_ts_call_descriptor = TSCallDescriptor::Create(
            loop_call_descriptor,
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let limit = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_dc0b8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_IsolateField_IsolateFieldId_363cf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kNoHeapWriteInterruptRequest), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::Uint8(), 0));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2ebf>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_87b5b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_a84ee(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1a15a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(limit), ConstOrV_Word32_u32::new(0)), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let target = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_RelocatableWasmBuiltinCallTarget_Builtin_b2d8c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, builtin::WasmStackGuardLoop);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_95d32(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(target), initializer_list::<OpIndex>::new(), loop_ts_call_descriptor, OpEffects::new().CanCallAnything());
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_6dce8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V::<None_>::Invalid()
    }
}

impl<Next: Copy> StackCheckLoweringReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }
}
