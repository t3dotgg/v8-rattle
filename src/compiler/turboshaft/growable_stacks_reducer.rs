// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/growable-stacks-reducer.h

use crate::builtin_definitions::builtin;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::common::globals::{branch_hint, kSystemPointerSize, stub_call_mode};
use crate::src::compiler::globals::stack_check_kind;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_13d8, AssemblerOpInterface_13d8_ControlFlowHelper_IfState, Assembler_GraphVisitor_81c9,
    ConditionWithHint,
};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, OpIndex, V_CallTarget, V_None_, V_Word64};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer_43e9;
use crate::src::compiler::turboshaft::operations::{
    JSStackCheckOp_Kind, LoadOp_Kind, OpEffects, TSCallDescriptor, js_stack_check_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7866;
use crate::src::compiler::wasm_compiler_definitions::{GetWasmCallDescriptor_ValueType, kWasmFunction};
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_e813d};
use crate::src::copies::base::logging::base_CmpEQImpl_Kind_Kind_Kind_Kind_424_7b285;
use crate::src::copies::lib::initializer_list::initializer_list_OpIndex;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::v8_flags;
use crate::src::gen_::intl_wasm::interface_descriptors::WasmGrowableStackGuardDescriptor;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableStacksReducer_5e3e {
    pub base: LoadStoreSimplificationReducer_43e9,
    pub skip_reducer_: bool,
    pub call_descriptor_: *mut CallDescriptor,
}

impl GrowableStacksReducer_5e3e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoadStoreSimplificationReducer_43e9::dtor(this as *mut LoadStoreSimplificationReducer_43e9);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_81c9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_81c9
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadStoreSimplificationReducer_43e9::ctor(this as *mut LoadStoreSimplificationReducer_43e9);
        (*this).skip_reducer_ = false;
        (*this).call_descriptor_ = std::ptr::null_mut::<CallDescriptor>();
        if PipelineData::wasm_module_sig(Assembler_GraphVisitor_81c9::data(Self::Asm(this))).is_null()
            || !(*v8_flags.p()).wasm_growable_stacks.to_bool()
        {
            // We are not compiling a wasm function if there is no signature.
            (*this).skip_reducer_ = true;
            return;
        }
        (*this).call_descriptor_ = GetWasmCallDescriptor_ValueType(
            Assembler_GraphVisitor_81c9::graph_zone(Self::Asm(this)),
            PipelineData::wasm_module_sig(Assembler_GraphVisitor_81c9::data(Self::Asm(this))),
            kWasmFunction,
            false,
        );
    }

    #[inline]
    pub unsafe fn ReduceWasmStackCheck(this: *mut Self, kind: JSStackCheckOp_Kind) -> V_None_ {
        let _cmp = base_CmpEQImpl_Kind_Kind_Kind_Kind_424_7b285(kind, js_stack_check_op_kind::kFunctionEntry);
        rt::check!(_cmp, V8_Fatal, c"kind == WasmStackCheckOp::Kind::kFunctionEntry");
        if (*this).skip_reducer_ {
            return V_None_::new_OpIndex(UniformReducerAdapter_7866::ReduceWasmStackCheck_Kind(
                this as *mut UniformReducerAdapter_7866,
                kind,
            ));
        }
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
                    let stack_parameter_count: i32 = 0;
                    let stub_call_descriptor = Linkage::GetStubCallDescriptor(
                        Assembler_GraphVisitor_81c9::graph_zone(Self::Asm(this)),
                        &WasmGrowableStackGuardDescriptor::new().base.base,
                        stack_parameter_count,
                        base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
                        Flags_Property_u8::new_Property(Operator::kNoProperties),
                        stub_call_mode::kCallWasmRuntimeStub,
                    ) as *const CallDescriptor;
                    let ts_stub_call_descriptor = TSCallDescriptor::Create(
                        stub_call_descriptor,
                        CanThrow::new(true),
                        LazyDeoptOnThrow::new(false),
                        Assembler_GraphVisitor_81c9::graph_zone(Self::Asm(this)),
                        std::ptr::null::<JSWasmCallParameters>(),
                    );
                    let builtin = AssemblerOpInterface_13d8::RelocatableWasmBuiltinCallTarget(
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
                        builtin::WasmGrowableStackGuard,
                    );
                    let stack_param_and_return_slots_size = AssemblerOpInterface_13d8::IntPtrConstant(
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
                        CallDescriptor::ParameterSlotCount((*this).call_descriptor_)
                            .wrapping_add(CallDescriptor::ReturnSlotCount((*this).call_descriptor_))
                            .wrapping_mul(kSystemPointerSize as usize) as isize,
                    );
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
                    let parameter_slots_size = AssemblerOpInterface_13d8::IntPtrConstant(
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
                        CallDescriptor::ParameterSlotCount((*this).call_descriptor_)
                            .wrapping_mul(kSystemPointerSize as usize) as isize,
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
                        V_CallTarget::new_Word64(builtin),
                        initializer_list_OpIndex {
                            __begin_: &[stack_param_and_return_slots_size.base, gap.base, parameter_slots_size.base]
                                as *const [OpIndex; 3] as *const OpIndex,
                            __size_: 3,
                        },
                        ts_stub_call_descriptor,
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
