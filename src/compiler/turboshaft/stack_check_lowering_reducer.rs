// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/stack-check-lowering-reducer.h

use crate::builtin_definitions::builtin;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::codegen::interface_descriptors::NoContextDescriptor;
use crate::src::common::globals::{branch_hint, stub_call_mode};
use crate::src::compiler::frame_states::{FrameStateInfo, frame_state_type};
use crate::src::compiler::globals::stack_check_kind;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_13d8, AssemblerOpInterface_13d8_ControlFlowHelper_IfState, AssemblerOpInterface_7df2,
    AssemblerOpInterface_7df2_ControlFlowHelper_IfState, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_81c9,
    ConditionWithHint,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::{
    DeadCodeEliminationReducer_0696, DeadCodeEliminationReducer_ca24,
};
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator_const_Operation_const_Graph};
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer_5e3e;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, OpIndex, OptionalV_LazyFrameState, V_CallTarget, V_Context, V_None_, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    JSStackCheckOp_Kind, LoadOp_Kind, OpEffects, Operation, TSCallDescriptor, js_stack_check_op_kind,
};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::runtime_StackGuardWithGap_Arguments;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer_28cc;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7eb0;
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_e813d};
use crate::src::copies::base::iterator::iterator_range_b68d;
use crate::src::copies::lib::initializer_list::initializer_list_OpIndex;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::interface_descriptors::WasmStackGuardDescriptor;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackCheckLoweringReducer_8c24 {
    pub base: GrowableStacksReducer_5e3e,
}

impl StackCheckLoweringReducer_8c24 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { GrowableStacksReducer_5e3e::ctor(this as *mut GrowableStacksReducer_5e3e); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GrowableStacksReducer_5e3e::dtor(this as *mut GrowableStacksReducer_5e3e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackCheckLoweringReducer_7a47 {
    pub base: StoreStoreEliminationReducer_28cc,
}

impl StackCheckLoweringReducer_7a47 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StoreStoreEliminationReducer_28cc::ctor(this as *mut StoreStoreEliminationReducer_28cc);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StoreStoreEliminationReducer_28cc::dtor(this as *mut StoreStoreEliminationReducer_28cc);
    }
}

impl StackCheckLoweringReducer_8c24 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_81c9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_81c9
    }
}

impl StackCheckLoweringReducer_7a47 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_46d9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_46d9
    }
}

impl StackCheckLoweringReducer_8c24 {
    #[inline]
    pub unsafe fn ReduceJSStackCheck(
        this: *mut Self,
        context: V_Context,
        frame_state: OptionalV_LazyFrameState,
        kind: JSStackCheckOp_Kind,
    ) -> V_None_ {
        if FlagValues::verify_write_barriers.to_bool() {
            AssemblerOpInterface_13d8::StoreOffHeap(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_0735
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
                AssemblerOpInterface_13d8::IsolateField(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_0735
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
                    isolate_field_id::kLastYoungAllocation,
                ),
                AssemblerOpInterface_13d8::IntPtrConstant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_0735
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
                    0,
                )
                .base,
                MemoryRepresentation::UintPtr(),
                0,
            );
        }
        match kind {
            js_stack_check_op_kind::kFunctionEntry => {
                // Loads of the stack limit should not be load-eliminated as it can be
                // modified by another thread.
                let limit = V_Word64::new_OpIndex(AssemblerOpInterface_13d8::Load(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_0735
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
                    AssemblerOpInterface_13d8::IsolateField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_0735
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
                        isolate_field_id::kJsLimit,
                    ),
                    LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
                    MemoryRepresentation::UintPtr(),
                    0,
                ));
                {
                    let mut state = rt::room!(AssemblerOpInterface_13d8_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_13d8::ControlFlowHelper_EndIf(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                            bound = AssemblerOpInterface_13d8::ControlFlowHelper_BindIfNot(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                                ConditionWithHint::new(
                                    AssemblerOpInterface_13d8::StackPointerGreaterThan(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_0735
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
                                        limit,
                                        stack_check_kind::kJSFunctionEntry,
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_13d8::CallRuntime_StackGuardWithGap(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                                OptionalV_LazyFrameState::new_LazyFrameState(frame_state.value()),
                                context,
                                &runtime_StackGuardWithGap_Arguments {
                                    gap: AssemblerOpInterface_13d8::StackCheckOffset(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_0735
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
                                    ),
                                },
                                LazyDeoptOnThrow::new(false),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_13d8::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
            }
            js_stack_check_op_kind::kBuiltinEntry => {
                let stack_limit = V_Word64::new_OpIndex(AssemblerOpInterface_13d8::LoadOffHeap(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_0735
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
                    AssemblerOpInterface_13d8::IsolateField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_0735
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
                        isolate_field_id::kJsLimit,
                    ),
                    MemoryRepresentation::UintPtr(),
                ));
                {
                    let mut state = rt::room!(AssemblerOpInterface_13d8_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_13d8::ControlFlowHelper_EndIf(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                            bound = AssemblerOpInterface_13d8::ControlFlowHelper_BindIfNot(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                                ConditionWithHint::new(
                                    AssemblerOpInterface_13d8::StackPointerGreaterThan(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_0735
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
                                        stack_limit,
                                        stack_check_kind::kCodeStubAssembler,
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_13d8::CallRuntime_StackGuard(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                                context,
                                &CallDescriptorBuilder_NoArguments { _empty: 0 },
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_13d8::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
            }
            js_stack_check_op_kind::kLoop => {
                let limit = V_Word32::new_OpIndex(AssemblerOpInterface_13d8::Load(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_0735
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
                    AssemblerOpInterface_13d8::IsolateField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_0735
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
                        isolate_field_id::kNoHeapWriteInterruptRequest,
                    ),
                    LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
                    MemoryRepresentation::Uint8(),
                    0,
                ));
                {
                    let mut state = rt::room!(AssemblerOpInterface_13d8_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_13d8::ControlFlowHelper_EndIf(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                            bound = AssemblerOpInterface_13d8::ControlFlowHelper_BindIfNot(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                                ConditionWithHint::new(
                                    AssemblerOpInterface_13d8::Word32Equal(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_0735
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
                                        ConstOrV_Word32_u32::new_Word32(limit),
                                        ConstOrV_Word32_u32::new(0),
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_13d8::CallRuntime_HandleNoHeapWritesInterrupts(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                                OptionalV_LazyFrameState::new_LazyFrameState(frame_state.value()),
                                context,
                                &CallDescriptorBuilder_NoArguments { _empty: 0 },
                                LazyDeoptOnThrow::new(false),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_13d8::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
            }
            _ => {}
        }
        V_None_::Invalid()
    }
}

impl StackCheckLoweringReducer_7a47 {
    #[inline]
    pub unsafe fn ReduceJSStackCheck(
        this: *mut Self,
        context: V_Context,
        frame_state: OptionalV_LazyFrameState,
        kind: JSStackCheckOp_Kind,
    ) -> V_None_ {
        if FlagValues::verify_write_barriers.to_bool() {
            AssemblerOpInterface_7df2::StoreOffHeap(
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
                AssemblerOpInterface_7df2::IsolateField(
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
                    isolate_field_id::kLastYoungAllocation,
                ),
                AssemblerOpInterface_7df2::IntPtrConstant(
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
                    0,
                )
                .base,
                MemoryRepresentation::UintPtr(),
                0,
            );
        }
        match kind {
            js_stack_check_op_kind::kFunctionEntry => {
                // Loads of the stack limit should not be load-eliminated as it can be
                // modified by another thread.
                let limit = V_Word64::new_OpIndex(AssemblerOpInterface_7df2::Load(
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
                    AssemblerOpInterface_7df2::IsolateField(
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
                        isolate_field_id::kJsLimit,
                    ),
                    LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
                    MemoryRepresentation::UintPtr(),
                    0,
                ));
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
                            bound = AssemblerOpInterface_7df2::ControlFlowHelper_BindIfNot(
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
                                ConditionWithHint::new(
                                    AssemblerOpInterface_7df2::StackPointerGreaterThan(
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
                                        limit,
                                        stack_check_kind::kJSFunctionEntry,
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_7df2::CallRuntime_StackGuardWithGap(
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
                                OptionalV_LazyFrameState::new_LazyFrameState(frame_state.value()),
                                context,
                                &runtime_StackGuardWithGap_Arguments {
                                    gap: AssemblerOpInterface_7df2::StackCheckOffset(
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
                                    ),
                                },
                                LazyDeoptOnThrow::new(false),
                            );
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
            }
            js_stack_check_op_kind::kBuiltinEntry => {
                let stack_limit = V_Word64::new_OpIndex(AssemblerOpInterface_7df2::LoadOffHeap(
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
                    AssemblerOpInterface_7df2::IsolateField(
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
                        isolate_field_id::kJsLimit,
                    ),
                    MemoryRepresentation::UintPtr(),
                ));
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
                            bound = AssemblerOpInterface_7df2::ControlFlowHelper_BindIfNot(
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
                                ConditionWithHint::new(
                                    AssemblerOpInterface_7df2::StackPointerGreaterThan(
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
                                        stack_limit,
                                        stack_check_kind::kCodeStubAssembler,
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_7df2::CallRuntime_StackGuard(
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
                                context,
                                &CallDescriptorBuilder_NoArguments { _empty: 0 },
                            );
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
            }
            js_stack_check_op_kind::kLoop => {
                let limit = V_Word32::new_OpIndex(AssemblerOpInterface_7df2::Load(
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
                    AssemblerOpInterface_7df2::IsolateField(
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
                        isolate_field_id::kNoHeapWriteInterruptRequest,
                    ),
                    LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
                    MemoryRepresentation::Uint8(),
                    0,
                ));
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
                            bound = AssemblerOpInterface_7df2::ControlFlowHelper_BindIfNot(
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
                                ConditionWithHint::new(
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
                                        ConstOrV_Word32_u32::new_Word32(limit),
                                        ConstOrV_Word32_u32::new(0),
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_7df2::CallRuntime_HandleNoHeapWritesInterrupts(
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
                                OptionalV_LazyFrameState::new_LazyFrameState(frame_state.value()),
                                context,
                                &CallDescriptorBuilder_NoArguments { _empty: 0 },
                                LazyDeoptOnThrow::new(false),
                            );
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
            }
            _ => {}
        }
        V_None_::Invalid()
    }
}

impl StackCheckLoweringReducer_8c24 {
    #[inline]
    pub unsafe fn ReduceWasmStackCheck(this: *mut Self, kind: JSStackCheckOp_Kind) -> V_None_ {
        if kind == js_stack_check_op_kind::kFunctionEntry {
            // As an optimization, skip stack checks in leaf functions. Rely on
            // their callers checking the stack height instead.
            // However, if the function contains Liftoff deoptimization targets
            // (indicated by kLiftoffFunction frame states), it may deoptimize into
            // unoptimized Liftoff frames. Materializing these larger Liftoff frames
            // during deoptimization requires extra stack space (the stack check gap).
            // We must not eliminate the stack check in this case, even if it is a
            // leaf function, to ensure enough stack space is reserved for deopt.
            let mut has_liftoff_frame: bool = false;
            let range_1 = Graph::AllOperations_const(Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)));
            let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
            let end_1 = iterator_range_b68d::end(&raw const range_1);
            while begin_1.op_ne(end_1) {
                let op: *const Operation =
                    Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
                let frame_state = Operation::TryCast_FrameStateOp_const(op);
                if !frame_state.is_null() {
                    if FrameStateInfo::type_((*(*frame_state).data).frame_state_info)
                        == frame_state_type::kLiftoffFunction
                    {
                        has_liftoff_frame = true;
                        break;
                    }
                }
                Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
            }
            if DeadCodeEliminationReducer_0696::IsLeafFunction(
                &raw const (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base,
            ) && !has_liftoff_frame
            {
                return V_None_::Invalid();
            }
            if (*v8_flags.p()).wasm_growable_stacks.to_bool() {
                // WasmStackCheck should be lowered by GrowableStacksReducer
                // in a special way.
                return GrowableStacksReducer_5e3e::ReduceWasmStackCheck(this as *mut GrowableStacksReducer_5e3e, kind);
            }
            let entry_call_descriptor = Linkage::GetStubCallDescriptor(
                Assembler_GraphVisitor_81c9::graph_zone(Self::Asm(this)),
                &WasmStackGuardDescriptor::new().base.base,
                0,
                base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
                Flags_Property_u8::new_Property(Operator::kNoProperties),
                stub_call_mode::kCallWasmRuntimeStub,
            ) as *const CallDescriptor;
            let entry_ts_call_descriptor = TSCallDescriptor::Create(
                entry_call_descriptor,
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                Assembler_GraphVisitor_81c9::graph_zone(Self::Asm(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V_Word64::new_OpIndex(AssemblerOpInterface_13d8::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_0735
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
                AssemblerOpInterface_13d8::IsolateField(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_0735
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
                    isolate_field_id::kJsLimit,
                ),
                LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
                MemoryRepresentation::UintPtr(),
                0,
            ));
            {
                let mut state = rt::room!(AssemblerOpInterface_13d8_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_13d8::ControlFlowHelper_EndIf(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_0735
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
                        bound = AssemblerOpInterface_13d8::ControlFlowHelper_BindIfNot(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_0735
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
                            ConditionWithHint::new(
                                AssemblerOpInterface_13d8::StackPointerGreaterThan(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_0735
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
                                    limit,
                                    stack_check_kind::kWasm,
                                ),
                                branch_hint::kTrue,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        let gap = AssemblerOpInterface_13d8::ChangeInt32ToIntPtr(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_0735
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
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_13d8::UntagSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                                AssemblerOpInterface_13d8::StackCheckOffset(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_0735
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
                                ),
                            )),
                        );
                        let target = AssemblerOpInterface_13d8::RelocatableWasmBuiltinCallTarget(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_0735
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
                            builtin::WasmStackGuard,
                        );
                        AssemblerOpInterface_13d8::Call_AnyOrNone(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_0735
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
                            V_CallTarget::new_Word64(target),
                            initializer_list_OpIndex {
                                __begin_: &[gap.base] as *const [OpIndex; 1] as *const OpIndex,
                                __size_: 1,
                            },
                            entry_ts_call_descriptor,
                            OpEffects::new().CanCallAnything(),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_13d8::ControlFlowHelper_FinishIfBlock(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_0735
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
            return V_None_::Invalid();
        }
        // TODO(14108): Cache descriptor.
        let loop_call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_81c9::graph_zone(Self::Asm(this)),
            &NoContextDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            stub_call_mode::kCallWasmRuntimeStub,
        ) as *const CallDescriptor;
        let loop_ts_call_descriptor = TSCallDescriptor::Create(
            loop_call_descriptor,
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_81c9::graph_zone(Self::Asm(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let limit = V_Word32::new_OpIndex(AssemblerOpInterface_13d8::Load(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_0735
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
            AssemblerOpInterface_13d8::IsolateField(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_0735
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
                isolate_field_id::kNoHeapWriteInterruptRequest,
            ),
            LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
            MemoryRepresentation::Uint8(),
            0,
        ));
        {
            let mut state = rt::room!(AssemblerOpInterface_13d8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_13d8::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_0735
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
                    bound = AssemblerOpInterface_13d8::ControlFlowHelper_BindIfNot(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_0735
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
                        ConditionWithHint::new(
                            AssemblerOpInterface_13d8::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_0735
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
                                ConstOrV_Word32_u32::new_Word32(limit),
                                ConstOrV_Word32_u32::new(0),
                            ),
                            branch_hint::kTrue,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let target = AssemblerOpInterface_13d8::RelocatableWasmBuiltinCallTarget(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_0735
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
                        builtin::WasmStackGuardLoop,
                    );
                    AssemblerOpInterface_13d8::Call_AnyOrNone(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_0735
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
                        V_CallTarget::new_Word64(target),
                        initializer_list_OpIndex::new(),
                        loop_ts_call_descriptor,
                        OpEffects::new().CanCallAnything(),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_13d8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_0735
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
}

impl StackCheckLoweringReducer_7a47 {
    #[inline]
    pub unsafe fn ReduceWasmStackCheck(this: *mut Self, kind: JSStackCheckOp_Kind) -> V_None_ {
        if kind == js_stack_check_op_kind::kFunctionEntry {
            // As an optimization, skip stack checks in leaf functions. Rely on
            // their callers checking the stack height instead.
            // However, if the function contains Liftoff deoptimization targets
            // (indicated by kLiftoffFunction frame states), it may deoptimize into
            // unoptimized Liftoff frames. Materializing these larger Liftoff frames
            // during deoptimization requires extra stack space (the stack check gap).
            // We must not eliminate the stack check in this case, even if it is a
            // leaf function, to ensure enough stack space is reserved for deopt.
            let mut has_liftoff_frame: bool = false;
            let range_1 = Graph::AllOperations_const(Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)));
            let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
            let end_1 = iterator_range_b68d::end(&raw const range_1);
            while begin_1.op_ne(end_1) {
                let op: *const Operation =
                    Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
                let frame_state = Operation::TryCast_FrameStateOp_const(op);
                if !frame_state.is_null() {
                    if FrameStateInfo::type_((*(*frame_state).data).frame_state_info)
                        == frame_state_type::kLiftoffFunction
                    {
                        has_liftoff_frame = true;
                        break;
                    }
                }
                Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
            }
            if DeadCodeEliminationReducer_ca24::IsLeafFunction(
                &raw const (*Self::Asm(this)).base_GraphVisitor_d752.base.base.base.base.base,
            ) && !has_liftoff_frame
            {
                return V_None_::Invalid();
            }
            if (*v8_flags.p()).wasm_growable_stacks.to_bool() {
                // WasmStackCheck should be lowered by GrowableStacksReducer
                // in a special way.
                return V_None_::new_OpIndex(UniformReducerAdapter_7eb0::ReduceWasmStackCheck_Kind(
                    this as *mut UniformReducerAdapter_7eb0,
                    kind,
                ));
            }
            let entry_call_descriptor = Linkage::GetStubCallDescriptor(
                Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
                &WasmStackGuardDescriptor::new().base.base,
                0,
                base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
                Flags_Property_u8::new_Property(Operator::kNoProperties),
                stub_call_mode::kCallWasmRuntimeStub,
            ) as *const CallDescriptor;
            let entry_ts_call_descriptor = TSCallDescriptor::Create(
                entry_call_descriptor,
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            // Loads of the stack limit should not be load-eliminated as it can be
            // modified by another thread.
            let limit = V_Word64::new_OpIndex(AssemblerOpInterface_7df2::Load(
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
                AssemblerOpInterface_7df2::IsolateField(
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
                    isolate_field_id::kJsLimit,
                ),
                LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
                MemoryRepresentation::UintPtr(),
                0,
            ));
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
                        bound = AssemblerOpInterface_7df2::ControlFlowHelper_BindIfNot(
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
                            ConditionWithHint::new(
                                AssemblerOpInterface_7df2::StackPointerGreaterThan(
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
                                    limit,
                                    stack_check_kind::kWasm,
                                ),
                                branch_hint::kTrue,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        let gap = AssemblerOpInterface_7df2::ChangeInt32ToIntPtr(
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
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_7df2::UntagSmi(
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
                                AssemblerOpInterface_7df2::StackCheckOffset(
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
                                ),
                            )),
                        );
                        let target = AssemblerOpInterface_7df2::RelocatableWasmBuiltinCallTarget(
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
                            builtin::WasmStackGuard,
                        );
                        AssemblerOpInterface_7df2::Call_AnyOrNone(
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
                            V_CallTarget::new_Word64(target),
                            initializer_list_OpIndex {
                                __begin_: &[gap.base] as *const [OpIndex; 1] as *const OpIndex,
                                __size_: 1,
                            },
                            entry_ts_call_descriptor,
                            OpEffects::new().CanCallAnything(),
                        );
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
            return V_None_::Invalid();
        }
        // TODO(14108): Cache descriptor.
        let loop_call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            &NoContextDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            stub_call_mode::kCallWasmRuntimeStub,
        ) as *const CallDescriptor;
        let loop_ts_call_descriptor = TSCallDescriptor::Create(
            loop_call_descriptor,
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_46d9::graph_zone(Self::Asm(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let limit = V_Word32::new_OpIndex(AssemblerOpInterface_7df2::Load(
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
            AssemblerOpInterface_7df2::IsolateField(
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
                isolate_field_id::kNoHeapWriteInterruptRequest,
            ),
            LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
            MemoryRepresentation::Uint8(),
            0,
        ));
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
                    bound = AssemblerOpInterface_7df2::ControlFlowHelper_BindIfNot(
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
                        ConditionWithHint::new(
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
                                ConstOrV_Word32_u32::new_Word32(limit),
                                ConstOrV_Word32_u32::new(0),
                            ),
                            branch_hint::kTrue,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let target = AssemblerOpInterface_7df2::RelocatableWasmBuiltinCallTarget(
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
                        builtin::WasmStackGuardLoop,
                    );
                    AssemblerOpInterface_7df2::Call_AnyOrNone(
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
                        V_CallTarget::new_Word64(target),
                        initializer_list_OpIndex::new(),
                        loop_ts_call_descriptor,
                        OpEffects::new().CanCallAnything(),
                    );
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
}
