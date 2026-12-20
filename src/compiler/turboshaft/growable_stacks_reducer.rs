// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/growable-stacks-reducer.h

use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_b1995};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{branch_hint, kSystemPointerSize, stub_call_mode};
use crate::src::compiler::globals::stack_check_kind;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, Assembler_GraphVisitor_81c9,
    ConditionWithHint, GraphEmitter_002e, ReducerBase,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer_926a;
use crate::src::compiler::turboshaft::index::{CallTarget, ConstOrV_Word32_u32, None_, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::operations::{
    JSStackCheckOp_Kind, LoadOp_Kind, OpEffects, TSCallDescriptor, js_stack_check_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_584f;
use crate::src::compiler::wasm_compiler_definitions::{GetWasmCallDescriptor_ValueType, kWasmFunction};
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::v8_flags;
use crate::src::gen_::intl_wasm::interface_descriptors::WasmGrowableStackGuardDescriptor;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableStacksReducer_5e3e {
    pub base: LoadStoreSimplificationReducer<DuplicationOptimizationReducer_926a>,
    pub skip_reducer_: bool,
    pub call_descriptor_: *mut CallDescriptor,
}

impl GrowableStacksReducer_5e3e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducer_926a>::turboshaft_dtor_6fc57(
            this as *mut LoadStoreSimplificationReducer<DuplicationOptimizationReducer_926a>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_81c9 {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_GraphVisitor_81c9
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducer_926a>::turboshaft_ctor_3aa2b(
            this as *mut LoadStoreSimplificationReducer<DuplicationOptimizationReducer_926a>,
        );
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
    pub unsafe fn ReduceWasmStackCheck(this: *mut Self, kind: JSStackCheckOp_Kind) -> V<None_> {
        let _cmp = base_CmpEQImpl_T_T_424_b1995(kind, js_stack_check_op_kind::kFunctionEntry);
        rt::check!(_cmp, V8_Fatal, c"kind == WasmStackCheckOp::Kind::kFunctionEntry");
        if (*this).skip_reducer_ {
            return V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_584f>::turboshaft_ReduceWasmStackCheck_Kind_Kind_147_c615d(this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>, kind));
        }
        // Loads of the stack limit should not be load-eliminated as it can be
        // modified by another thread.
        let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_d60fb(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IsolateField_IsolateFieldId_83810(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kJsLimit), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::UintPtr(), 0));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_002e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5013a(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_4a7f3(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_StackPointerGreaterThan_V_Word64_StackCheckKind_f49f8(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, limit, stack_check_kind::kWasm), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let stack_parameter_count: i32 = 0;
                    let stub_call_descriptor = Linkage::GetStubCallDescriptor(
                        Assembler_GraphVisitor_81c9::graph_zone(Self::Asm(this)),
                        &WasmGrowableStackGuardDescriptor::new().base.base,
                        stack_parameter_count,
                        <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                        stub_call_mode::kCallWasmRuntimeStub,
                    ) as *const CallDescriptor;
                    let ts_stub_call_descriptor = TSCallDescriptor::Create(
                        stub_call_descriptor,
                        StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
                        StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
                        Assembler_GraphVisitor_81c9::graph_zone(Self::Asm(this)),
                        std::ptr::null::<JSWasmCallParameters>(),
                    );
                    let builtin = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_RelocatableWasmBuiltinCallTarget_Builtin_f0793(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, builtin::WasmGrowableStackGuard);
                    let stack_param_and_return_slots_size =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IntPtrConstant_isize_dcd0d(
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
                    let gap = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_072c3(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_UntagSmi_V_Smi_7c264(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_StackCheckOffset_32bdb(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base))));
                    let parameter_slots_size =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IntPtrConstant_isize_dcd0d(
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_25eca(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(builtin), initializer_list::<OpIndex> { __begin_: &[stack_param_and_return_slots_size.base, gap.base, parameter_slots_size.base] as *const [OpIndex; 3] as *const OpIndex, __size_: 3 }, ts_stub_call_descriptor, OpEffects::new().CanCallAnything());
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_1d6f5(&raw mut (*Self::Asm(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::<None_>::Invalid()
    }
}
