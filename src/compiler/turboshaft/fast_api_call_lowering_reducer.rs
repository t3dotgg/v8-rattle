// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-api-call-lowering-reducer.h

use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CFunctionInfo_Int64Representation, CTypeInfo, CTypeInfo_Type, FastApiCallbackOptions,
    FastOneByteString, c_function_info_int64_representation, c_type_info_flags, c_type_info_type,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::tuple;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_OpIndex_16;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{
    VectorOf_SmallVector_OpIndex_16_ref, Vector_const_OpIndex, Vector_const_RegisterRepresentation,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::SignatureBuilder_MachineSignature_MachineType;
use crate::src::common::globals::{
    allocation_type, branch_hint, kMaxSafeInteger, kMinSafeInteger, kTaggedAligned, stub_call_mode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_3260, AssemblerOpInterface_5af8, Assembler_3cdf, Assembler_GraphVisitor_bef9,
    ConditionWithHint, Label, LabelBase_0, LabelBase_0_Float64, LabelBase_0_HeapObject, LabelBase_0_Word32,
    LabelBase_0_Word64, Label_Float64, Label_HeapObject, Label_Word32, Label_Word64, SuppressUnusedWarning,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinCallDescriptor_Descriptor_WasmPropagateException, BuiltinCallDescriptor_WasmPropagateException,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalV_LazyFrameState, V_Any,
    V_CallTarget, V_Context, V_Float32, V_Float64, V_HeapObject, V_LazyFrameState, V_MaybeObject, V_Object,
    V_Tuple_Word64_Word32, V_Word32, V_Word32Pair, V_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    FastApiCallOp, FastApiCallParameters, LoadOp_Kind, OpEffects, Operation, TSCallDescriptor, TryChangeOp,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer_32cb, VariableReducer_3786, VariableReducer_7ccb};
use crate::src::compiler::write_barrier_kind::kMapWriteBarrier;
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_e813d};
use crate::src::copies::lib::initializer_list::initializer_list_OpIndex;
use crate::src::copies::lib::tuple::{
    get_0_bool_1102, get_0_bool_V_Float64, get_0_bool_V_HeapObject, get_0_bool_V_Word32, get_0_bool_V_Word64_1102,
    get_1_bool_V_Float64, get_1_bool_V_HeapObject, get_1_bool_V_Word32, get_1_bool_V_Word64_1102,
    tuple_ConstOrV_Float64_f64, tuple_ConstOrV_Word32_u32, tuple_ConstOrV_Word64_usize, tuple_V_HeapObject,
};
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::objects::instance_type::{kIsNotStringMask, kSeqOneByteStringTag, kStringRepresentationAndEncodingMask};
use crate::src::objects::js_objects::JSExternalObject;
use crate::src::objects::smi::Smi;
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallLoweringReducer_e5ed {
    pub base: VariableReducer_3786,
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { VariableReducer_3786::ctor(this as *mut VariableReducer_3786); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VariableReducer_3786::dtor(this as *mut VariableReducer_3786); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallLoweringReducer_1201 {
    pub base: VariableReducer_32cb,
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { VariableReducer_32cb::ctor(this as *mut VariableReducer_32cb); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VariableReducer_32cb::dtor(this as *mut VariableReducer_32cb); }
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_3cdf { (this as *mut u8).sub(32) as *mut Assembler_3cdf }
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_bef9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_bef9
    }
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn ReduceFastApiCall(
        this: *mut Self,
        frame_state: V_LazyFrameState,
        data_argument: V_Object,
        context: V_Context,
        arguments: Vector_const_OpIndex,
        parameters: *const FastApiCallParameters,
        out_reps: Vector_const_RegisterRepresentation,
    ) -> OpIndex {
        PipelineData::set_graph_has_lowered_fast_api_calls(Assembler_3cdf::data(Self::Asm(this)));
        let c_function = (*parameters).c_function;
        let c_signature: *const CFunctionInfo = (*parameters).c_signature();
        let c_arg_count = (*c_signature).ArgumentCount() as i32;
        rt::large!(handle_error, Label);
        Label::ctor_de0e(handle_error, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _handle_error = rt::guard(handle_error);
        rt::large!(done, Label_Word32);
        Label_Word32::ctor_4165(done, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        let result = VariableReducer_3786::NewVariable(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base,
            RegisterRepresentation::FromCTypeInfo(
                *CFunctionInfo::ReturnInfo(c_signature),
                (*c_signature).GetInt64Representation(),
            )
            .base,
        );
        let callee = AssemblerOpInterface_5af8::ExternalConstant(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ExternalReference::Create_usize(c_function.address, ExternalReference::FAST_C_CALL),
        );
        rt::large!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor(args);
        let _args = rt::guard(args);
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::ArgumentInfo(c_signature, i as u32);
            SmallVector_OpIndex_16::push_back(
                args,
                Self::AdaptFastCallArgument(this, *arguments.op_index(i as usize), type_, handle_error),
            );
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !Assembler_3cdf::generating_unreachable_operations(Self::Asm(this)) {
            let mut builder = SignatureBuilder_MachineSignature_MachineType::new_Zone(
                Assembler_3cdf::graph_zone(Self::Asm(this)),
                1,
                c_arg_count.wrapping_add(if (*c_signature).HasOptions() { 1 } else { 0 }) as usize,
            );
            SignatureBuilder_MachineSignature_MachineType::AddReturn(
                &raw mut builder,
                MachineType::TypeForCType(*CFunctionInfo::ReturnInfo(c_signature)),
            );
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::ArgumentInfo(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).HasOptions() {
                let kAlign = align_of::<FastApiCallbackOptions>() as i32;
                let kSize = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot = AssemblerOpInterface_5af8::StackSlot(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    kSize,
                    kAlign,
                    false,
                )
                .base;
                AssemblerOpInterface_5af8::StoreOffHeap(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    stack_slot,
                    AssemblerOpInterface_5af8::ExternalConstant(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        ExternalReference::isolate_address(),
                    ),
                    MemoryRepresentation::UintPtr(),
                    offset_of!(FastApiCallbackOptions, isolate) as i32,
                );
                // data = data_argument
                let data_argument_to_pass = AssemblerOpInterface_5af8::AdaptLocalArgument(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    data_argument,
                )
                .base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data_);
                AssemblerOpInterface_5af8::StoreOffHeap(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    stack_slot,
                    data_argument_to_pass,
                    MemoryRepresentation::UintPtr(),
                    data_offset as i32,
                );
                SmallVector_OpIndex_16::push_back(args, stack_slot);
                SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::Create(
                Linkage::GetSimplifiedCDescriptor(
                    Assembler_3cdf::graph_zone(Self::Asm(this)),
                    SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
                    base_Flags_Flag_u32_e813d::new_Flag(if frame_state.base.valid() {
                        CallDescriptor::kNeedsFrameState
                    } else {
                        CallDescriptor::kNoFlags
                    }),
                    Flags_Property_u8::new_Property(Operator::kNoThrow),
                ),
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                Assembler_3cdf::graph_zone(Self::Asm(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            let c_call_result = Self::WrapFastCall(
                this,
                call_descriptor,
                callee,
                frame_state,
                context,
                VectorOf_SmallVector_OpIndex_16_ref(args).to_Vector_const_OpIndex_OpIndex(),
            );
            rt::large!(trigger_exception, Label);
            Label::ctor_de0e(trigger_exception, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
            let _trigger_exception = rt::guard(trigger_exception);
            let exception = V_Object::new_OpIndex(AssemblerOpInterface_5af8::Load(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                AssemblerOpInterface_5af8::IsolateField(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    isolate_field_id::kException,
                ),
                LoadOp_Kind::RawAligned(),
                MemoryRepresentation::AnyUncompressedTagged(),
                0,
            ));
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                ConditionWithHint::new(
                    AssemblerOpInterface_5af8::TaggedEqual(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        V_MaybeObject::new_Object(exception),
                        V_MaybeObject::new_TheHole(AssemblerOpInterface_5af8::LoadRoot_1(
                            &raw mut (*Self::Asm(this))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        )),
                    ),
                    branch_hint::kTrue,
                ),
                trigger_exception,
                rt::zeroed!(tuple),
            );
            let fast_call_result = Self::ConvertReturnValue(this, c_signature, c_call_result);
            VariableReducer_3786::SetVariable(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                result,
                fast_call_result.base,
            );
            AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Word32(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                done,
                &tuple_ConstOrV_Word32_u32::new_u32_ref_0(FastApiCallOp::kSuccessValue),
            );
            let mut parts = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                trigger_exception,
                SourceLocation::CurrentIfDebug(),
            );
            let is_bound_126: *mut bool = get_0_bool_1102(&raw mut parts);
            if frame_state.base.valid() {
                AssemblerOpInterface_5af8::CallRuntime_PropagateException(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &CallDescriptorBuilder_NoArguments { _empty: 0 },
                    LazyDeoptOnThrow::new(false),
                );
            } else {
                let propagate_exception_builtin = AssemblerOpInterface_5af8::SmiConstant(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    Smi::FromInt(BuiltinCallDescriptor_WasmPropagateException::kFunction),
                )
                .base;
                AssemblerOpInterface_5af8::Call_AnyOrNone_OptionalV_LazyFrameState(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    V_CallTarget::new_OpIndex(propagate_exception_builtin),
                    OptionalV_LazyFrameState::new_OpIndex(OpIndex::Invalid()),
                    Vector_const_OpIndex::new(),
                    BuiltinCallDescriptor_Descriptor_WasmPropagateException::Create(
                        stub_call_mode::kCallBuiltinPointer,
                        Assembler_3cdf::graph_zone(Self::Asm(this)),
                        LazyDeoptOnThrow::new(false),
                        false,
                    ),
                    BuiltinCallDescriptor_WasmPropagateException::kEffects,
                );
            }
            AssemblerOpInterface_5af8::Unreachable(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            );
        }
        let mut parts_2 = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            handle_error,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_147: *mut bool = get_0_bool_1102(&raw mut parts_2);
        if SuppressUnusedWarning(*is_bound_147) {
            VariableReducer_3786::SetVariable(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                result,
                Self::DefaultReturnValue(this, c_signature).base,
            );
            AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Word32(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                done,
                &tuple_ConstOrV_Word32_u32::new_u32_ref_0(FastApiCallOp::kFailureValue),
            );
        }
        let mut parts_3 = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label_Word32(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_154: *mut bool = get_0_bool_V_Word32(&raw mut parts_3);
        let state: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts_3);
        AssemblerOpInterface_5af8::MakeTuple_OpIndex(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            (*state).base,
            VariableReducer_3786::GetVariable(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                result,
            ),
        )
        .base
    }
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn ReduceFastApiCall(
        this: *mut Self,
        frame_state: V_LazyFrameState,
        data_argument: V_Object,
        context: V_Context,
        arguments: Vector_const_OpIndex,
        parameters: *const FastApiCallParameters,
        out_reps: Vector_const_RegisterRepresentation,
    ) -> OpIndex {
        PipelineData::set_graph_has_lowered_fast_api_calls(Assembler_GraphVisitor_bef9::data(Self::Asm(this)));
        let c_function = (*parameters).c_function;
        let c_signature: *const CFunctionInfo = (*parameters).c_signature();
        let c_arg_count = (*c_signature).ArgumentCount() as i32;
        rt::large!(handle_error, Label);
        Label::ctor_9d49(handle_error, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _handle_error = rt::guard(handle_error);
        rt::large!(done, Label_Word32);
        Label_Word32::ctor_08d1(done, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        let result = VariableReducer_7ccb::NewVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
            RegisterRepresentation::FromCTypeInfo(
                *CFunctionInfo::ReturnInfo(c_signature),
                (*c_signature).GetInt64Representation(),
            )
            .base,
        );
        let callee = AssemblerOpInterface_3260::ExternalConstant(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            ExternalReference::Create_usize(c_function.address, ExternalReference::FAST_C_CALL),
        );
        rt::large!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor(args);
        let _args = rt::guard(args);
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::ArgumentInfo(c_signature, i as u32);
            SmallVector_OpIndex_16::push_back(
                args,
                Self::AdaptFastCallArgument(this, *arguments.op_index(i as usize), type_, handle_error),
            );
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !Assembler_GraphVisitor_bef9::generating_unreachable_operations(Self::Asm(this)) {
            let mut builder = SignatureBuilder_MachineSignature_MachineType::new_Zone(
                Assembler_GraphVisitor_bef9::graph_zone(Self::Asm(this)),
                1,
                c_arg_count.wrapping_add(if (*c_signature).HasOptions() { 1 } else { 0 }) as usize,
            );
            SignatureBuilder_MachineSignature_MachineType::AddReturn(
                &raw mut builder,
                MachineType::TypeForCType(*CFunctionInfo::ReturnInfo(c_signature)),
            );
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::ArgumentInfo(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).HasOptions() {
                let kAlign = align_of::<FastApiCallbackOptions>() as i32;
                let kSize = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot = AssemblerOpInterface_3260::StackSlot(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    kSize,
                    kAlign,
                    false,
                )
                .base;
                AssemblerOpInterface_3260::StoreOffHeap(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    stack_slot,
                    AssemblerOpInterface_3260::ExternalConstant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        ExternalReference::isolate_address(),
                    ),
                    MemoryRepresentation::UintPtr(),
                    offset_of!(FastApiCallbackOptions, isolate) as i32,
                );
                // data = data_argument
                let data_argument_to_pass = AssemblerOpInterface_3260::AdaptLocalArgument(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    data_argument,
                )
                .base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data_);
                AssemblerOpInterface_3260::StoreOffHeap(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    stack_slot,
                    data_argument_to_pass,
                    MemoryRepresentation::UintPtr(),
                    data_offset as i32,
                );
                SmallVector_OpIndex_16::push_back(args, stack_slot);
                SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::Create(
                Linkage::GetSimplifiedCDescriptor(
                    Assembler_GraphVisitor_bef9::graph_zone(Self::Asm(this)),
                    SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
                    base_Flags_Flag_u32_e813d::new_Flag(if frame_state.base.valid() {
                        CallDescriptor::kNeedsFrameState
                    } else {
                        CallDescriptor::kNoFlags
                    }),
                    Flags_Property_u8::new_Property(Operator::kNoThrow),
                ),
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                Assembler_GraphVisitor_bef9::graph_zone(Self::Asm(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            let c_call_result = Self::WrapFastCall(
                this,
                call_descriptor,
                callee,
                frame_state,
                context,
                VectorOf_SmallVector_OpIndex_16_ref(args).to_Vector_const_OpIndex_OpIndex(),
            );
            rt::large!(trigger_exception, Label);
            Label::ctor_9d49(trigger_exception, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
            let _trigger_exception = rt::guard(trigger_exception);
            let exception = V_Object::new_OpIndex(AssemblerOpInterface_3260::Load(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                AssemblerOpInterface_3260::IsolateField(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    isolate_field_id::kException,
                ),
                LoadOp_Kind::RawAligned(),
                MemoryRepresentation::AnyUncompressedTagged(),
                0,
            ));
            AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                    AssemblerOpInterface_3260::TaggedEqual(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        V_MaybeObject::new_Object(exception),
                        V_MaybeObject::new_TheHole(AssemblerOpInterface_3260::LoadRoot_1(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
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
                        )),
                    ),
                    branch_hint::kTrue,
                ),
                trigger_exception,
                rt::zeroed!(tuple),
            );
            let fast_call_result = Self::ConvertReturnValue(this, c_signature, c_call_result);
            VariableReducer_7ccb::SetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
                result,
                fast_call_result.base,
            );
            AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Word32(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                done,
                &tuple_ConstOrV_Word32_u32::new_u32_ref_0(FastApiCallOp::kSuccessValue),
            );
            let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                trigger_exception,
                SourceLocation::CurrentIfDebug(),
            );
            let is_bound_126: *mut bool = get_0_bool_1102(&raw mut parts);
            if frame_state.base.valid() {
                AssemblerOpInterface_3260::CallRuntime_PropagateException(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    context,
                    &CallDescriptorBuilder_NoArguments { _empty: 0 },
                    LazyDeoptOnThrow::new(false),
                );
            } else {
                let propagate_exception_builtin = AssemblerOpInterface_3260::SmiConstant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    Smi::FromInt(BuiltinCallDescriptor_WasmPropagateException::kFunction),
                )
                .base;
                AssemblerOpInterface_3260::Call_AnyOrNone_OptionalV_LazyFrameState(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    V_CallTarget::new_OpIndex(propagate_exception_builtin),
                    OptionalV_LazyFrameState::new_OpIndex(OpIndex::Invalid()),
                    Vector_const_OpIndex::new(),
                    BuiltinCallDescriptor_Descriptor_WasmPropagateException::Create(
                        stub_call_mode::kCallBuiltinPointer,
                        Assembler_GraphVisitor_bef9::graph_zone(Self::Asm(this)),
                        LazyDeoptOnThrow::new(false),
                        false,
                    ),
                    BuiltinCallDescriptor_WasmPropagateException::kEffects,
                );
            }
            AssemblerOpInterface_3260::Unreachable(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
            );
        }
        let mut parts_2 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            handle_error,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_147: *mut bool = get_0_bool_1102(&raw mut parts_2);
        if SuppressUnusedWarning(*is_bound_147) {
            VariableReducer_7ccb::SetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base,
                result,
                Self::DefaultReturnValue(this, c_signature).base,
            );
            AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Word32(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                done,
                &tuple_ConstOrV_Word32_u32::new_u32_ref_0(FastApiCallOp::kFailureValue),
            );
        }
        let mut parts_3 = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_154: *mut bool = get_0_bool_V_Word32(&raw mut parts_3);
        let state: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts_3);
        AssemblerOpInterface_3260::MakeTuple_OpIndex(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            (*state).base,
            VariableReducer_7ccb::GetVariable(&raw mut (*Self::Asm(this)).base_GraphVisitor_cc5f.base.base, result),
        )
        .base
    }
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn Checked_Word32(this: *mut Self, result: V_Word32Pair, otherwise: *mut Label) -> V_Word32 {
        let result_state = AssemblerOpInterface_5af8::Projection_1_Word32_Word32(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            result,
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(result_state),
                    ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue),
                ),
                branch_hint::kNone,
            ),
            otherwise,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_5af8::Projection_0_Word32_Word32(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            result,
        )
    }

    #[inline]
    pub unsafe fn Checked_Word64(this: *mut Self, result: V_Tuple_Word64_Word32, otherwise: *mut Label) -> V_Word64 {
        let result_state = AssemblerOpInterface_5af8::Projection_1_Word64_Word32(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            result,
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(result_state),
                    ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue),
                ),
                branch_hint::kNone,
            ),
            otherwise,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_5af8::Projection_0_Word64_Word32(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            result,
        )
    }
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn Checked_Word32(this: *mut Self, result: V_Word32Pair, otherwise: *mut Label) -> V_Word32 {
        let result_state = AssemblerOpInterface_3260::Projection_1_Word32_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            result,
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
                AssemblerOpInterface_3260::Word32Equal(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Word32_u32::new_Word32(result_state),
                    ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue),
                ),
                branch_hint::kNone,
            ),
            otherwise,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_3260::Projection_0_Word32_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            result,
        )
    }

    #[inline]
    pub unsafe fn Checked_Word64(this: *mut Self, result: V_Tuple_Word64_Word32, otherwise: *mut Label) -> V_Word64 {
        let result_state = AssemblerOpInterface_3260::Projection_1_Word64_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            result,
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
                AssemblerOpInterface_3260::Word32Equal(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Word32_u32::new_Word32(result_state),
                    ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue),
                ),
                branch_hint::kNone,
            ),
            otherwise,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_3260::Projection_0_Word64_Word32(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            result,
        )
    }
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn AdaptFastCallArgument(
        this: *mut Self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: *mut Label,
    ) -> OpIndex {
        let flags: u8 = arg_type.GetFlags();
        if (flags & c_type_info_flags::kEnforceRangeBit) != 0 {
            match arg_type.GetType() {
                c_type_info_type::kInt32 => {
                    let result = AssemblerOpInterface_5af8::TryTruncateFloat64ToInt32(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        V_Float64::new_OpIndex(argument),
                    );
                    Self::Checked_Word32(this, result, handle_error).base
                }
                c_type_info_type::kUint32 => {
                    let result = AssemblerOpInterface_5af8::TryTruncateFloat64ToUint32(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        V_Float64::new_OpIndex(argument),
                    );
                    Self::Checked_Word32(this, result, handle_error).base
                }
                c_type_info_type::kInt64 => {
                    let result = AssemblerOpInterface_5af8::TryTruncateFloat64ToInt64(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        V_Float64::new_OpIndex(argument),
                    );
                    Self::Checked_Word64(this, result, handle_error).base
                }
                c_type_info_type::kUint64 => {
                    let result = AssemblerOpInterface_5af8::TryTruncateFloat64ToUint64(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        V_Float64::new_OpIndex(argument),
                    );
                    Self::Checked_Word64(this, result, handle_error).base
                }
                _ => {
                    AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    argument
                }
            }
        } else if (flags & c_type_info_flags::kClampBit) != 0 {
            Self::ClampFastCallArgument(this, V_Float64::new_OpIndex(argument), arg_type.GetType())
        } else {
            match arg_type.GetType() {
                c_type_info_type::kV8Value => {
                    AssemblerOpInterface_5af8::AdaptLocalArgument(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        V_Object::new_OpIndex(argument),
                    )
                    .base
                }
                c_type_info_type::kFloat32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if op_eq_MaybeRegisterRepresentation(
                        (*Operation::outputs_rep(Assembler_3cdf::Get(Self::Asm(this), argument)).op_index(0)).base,
                        RegisterRepresentation::Float32().base,
                    ) {
                        if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                                &raw mut (*Self::Asm(this))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_5af8::Float32IsFinite(
                                        &raw mut (*Self::Asm(this))
                                            .base_SelectLoweringReducer_a2e4
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        V_Float32::new_OpIndex(argument),
                                    ),
                                    branch_hint::kNone,
                                ),
                                handle_error,
                                rt::zeroed!(tuple),
                            );
                        }
                        return argument;
                    }
                    let result = AssemblerOpInterface_5af8::TruncateFloat64ToFloat32(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        ConstOrV_Float64_f64::new_OpIndex(argument),
                    );
                    if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                            &raw mut (*Self::Asm(this))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_5af8::Float32IsFinite(
                                    &raw mut (*Self::Asm(this))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    result,
                                ),
                                branch_hint::kNone,
                            ),
                            handle_error,
                            rt::zeroed!(tuple),
                        );
                    }
                    result.base
                }
                c_type_info_type::kFloat64 => {
                    if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                            &raw mut (*Self::Asm(this))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_5af8::Float64IsFinite(
                                    &raw mut (*Self::Asm(this))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    V_Float64::new_OpIndex(argument),
                                ),
                                branch_hint::kNone,
                            ),
                            handle_error,
                            rt::zeroed!(tuple),
                        );
                    }
                    argument
                }
                c_type_info_type::kPointer => {
                    AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::ObjectIsSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Object::new_OpIndex(argument),
                            ),
                            branch_hint::kNone,
                        ),
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    rt::large!(done, Label_Word64);
                    Label_Word64::ctor_ec08(done, this, LabelBase_0_Word64::kUnknown, SourceLocation::CurrentIfDebug());
                    let _done = rt::guard(done);
                    AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_Word64(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::TaggedEqual(
                                &raw mut (*Self::Asm(this))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_MaybeObject::new_OpIndex(argument),
                                V_MaybeObject::new_Null(AssemblerOpInterface_5af8::LoadRoot_2(
                                    &raw mut (*Self::Asm(this))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                )),
                            ),
                            branch_hint::kFalse,
                        ),
                        done,
                        &tuple_ConstOrV_Word64_usize::new_i32_0(0),
                    );
                    AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::TaggedEqual(
                                &raw mut (*Self::Asm(this))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_MaybeObject::new_Map(AssemblerOpInterface_5af8::LoadMapField(
                                    &raw mut (*Self::Asm(this))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    V_Object::new_OpIndex(argument),
                                    SharedFlag::base_new_bool_ref_758fd(false),
                                )),
                                V_MaybeObject::new_Map(AssemblerOpInterface_5af8::LoadRoot_1028(
                                    &raw mut (*Self::Asm(this))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                )),
                            ),
                            branch_hint::kNone,
                        ),
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Word64(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        done,
                        &tuple_ConstOrV_Word64_usize::new_V_Word64_0(AssemblerOpInterface_5af8::LoadField_Word64(
                            &raw mut (*Self::Asm(this))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            V_Object::new_HeapObject(V_HeapObject::Cast(argument)),
                            &AccessBuilder::ForJSExternalObjectValue(),
                        )),
                    );
                    let mut parts = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label_Word64(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        done,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let is_bound_245: *mut bool = get_0_bool_V_Word64_1102(&raw mut parts);
                    let result: *mut V_Word64 = get_1_bool_V_Word64_1102(&raw mut parts);
                    (*result).base
                }
                c_type_info_type::kSeqOneByteString => {
                    AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::ObjectIsSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Object::new_OpIndex(argument),
                            ),
                            branch_hint::kNone,
                        ),
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    let argument_obj = V_HeapObject::Cast(argument);
                    let map = AssemblerOpInterface_5af8::LoadMapField(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        V_Object::new_HeapObject(argument_obj),
                        SharedFlag::base_new_bool_ref_758fd(false),
                    );
                    let instance_type = AssemblerOpInterface_5af8::LoadInstanceTypeField(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        map,
                    );
                    let encoding = AssemblerOpInterface_5af8::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(instance_type),
                        ConstOrV_Word32_u32::new(kIsNotStringMask | kStringRepresentationAndEncodingMask),
                    );
                    AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(encoding),
                                ConstOrV_Word32_u32::new(kSeqOneByteStringTag),
                            ),
                            branch_hint::kNone,
                        ),
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    let length_in_bytes = AssemblerOpInterface_5af8::LoadField_Word64(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        V_Object::new_HeapObject(argument_obj),
                        &AccessBuilder::ForStringLength(),
                    );
                    let data_ptr = AssemblerOpInterface_5af8::GetElementStartPointer_HeapObject(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        argument_obj,
                        &AccessBuilder::ForSeqOneByteStringCharacter(),
                    );
                    let kAlign = align_of::<FastOneByteString>() as i32;
                    let kSize = size_of::<FastOneByteString>() as i32;
                    let stack_slot = AssemblerOpInterface_5af8::StackSlot(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        kSize,
                        kAlign,
                        false,
                    )
                    .base;
                    AssemblerOpInterface_5af8::StoreOffHeap(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        stack_slot,
                        data_ptr.base,
                        MemoryRepresentation::UintPtr(),
                        0,
                    );
                    AssemblerOpInterface_5af8::StoreOffHeap(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        stack_slot,
                        length_in_bytes.base,
                        MemoryRepresentation::Uint32(),
                        size_of::<usize>() as i32,
                    );
                    stack_slot
                }
                _ => argument,
            }
        }
    }
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn AdaptFastCallArgument(
        this: *mut Self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: *mut Label,
    ) -> OpIndex {
        let flags: u8 = arg_type.GetFlags();
        if (flags & c_type_info_flags::kEnforceRangeBit) != 0 {
            match arg_type.GetType() {
                c_type_info_type::kInt32 => {
                    let result = AssemblerOpInterface_3260::TryTruncateFloat64ToInt32(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        V_Float64::new_OpIndex(argument),
                    );
                    Self::Checked_Word32(this, result, handle_error).base
                }
                c_type_info_type::kUint32 => {
                    let result = AssemblerOpInterface_3260::TryTruncateFloat64ToUint32(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        V_Float64::new_OpIndex(argument),
                    );
                    Self::Checked_Word32(this, result, handle_error).base
                }
                c_type_info_type::kInt64 => {
                    let result = AssemblerOpInterface_3260::TryTruncateFloat64ToInt64(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        V_Float64::new_OpIndex(argument),
                    );
                    Self::Checked_Word64(this, result, handle_error).base
                }
                c_type_info_type::kUint64 => {
                    let result = AssemblerOpInterface_3260::TryTruncateFloat64ToUint64(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        V_Float64::new_OpIndex(argument),
                    );
                    Self::Checked_Word64(this, result, handle_error).base
                }
                _ => {
                    AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    argument
                }
            }
        } else if (flags & c_type_info_flags::kClampBit) != 0 {
            Self::ClampFastCallArgument(this, V_Float64::new_OpIndex(argument), arg_type.GetType())
        } else {
            match arg_type.GetType() {
                c_type_info_type::kV8Value => {
                    AssemblerOpInterface_3260::AdaptLocalArgument(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        V_Object::new_OpIndex(argument),
                    )
                    .base
                }
                c_type_info_type::kFloat32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if op_eq_MaybeRegisterRepresentation(
                        (*Operation::outputs_rep(Assembler_GraphVisitor_bef9::Get(Self::Asm(this), argument))
                            .op_index(0))
                        .base,
                        RegisterRepresentation::Float32().base,
                    ) {
                        if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                            AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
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
                                    AssemblerOpInterface_3260::Float32IsFinite(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_cc5f
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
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
                                        V_Float32::new_OpIndex(argument),
                                    ),
                                    branch_hint::kNone,
                                ),
                                handle_error,
                                rt::zeroed!(tuple),
                            );
                        }
                        return argument;
                    }
                    let result = AssemblerOpInterface_3260::TruncateFloat64ToFloat32(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        ConstOrV_Float64_f64::new_OpIndex(argument),
                    );
                    if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                        AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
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
                                AssemblerOpInterface_3260::Float32IsFinite(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_cc5f
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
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
                                    result,
                                ),
                                branch_hint::kNone,
                            ),
                            handle_error,
                            rt::zeroed!(tuple),
                        );
                    }
                    result.base
                }
                c_type_info_type::kFloat64 => {
                    if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                        AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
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
                                AssemblerOpInterface_3260::Float64IsFinite(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_cc5f
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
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
                                    V_Float64::new_OpIndex(argument),
                                ),
                                branch_hint::kNone,
                            ),
                            handle_error,
                            rt::zeroed!(tuple),
                        );
                    }
                    argument
                }
                c_type_info_type::kPointer => {
                    AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                            AssemblerOpInterface_3260::ObjectIsSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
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
                                V_Object::new_OpIndex(argument),
                            ),
                            branch_hint::kNone,
                        ),
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    rt::large!(done, Label_Word64);
                    Label_Word64::ctor_f118(done, this, LabelBase_0_Word64::kUnknown, SourceLocation::CurrentIfDebug());
                    let _done = rt::guard(done);
                    AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Word64(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                            AssemblerOpInterface_3260::TaggedEqual(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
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
                                V_MaybeObject::new_OpIndex(argument),
                                V_MaybeObject::new_Null(AssemblerOpInterface_3260::LoadRoot_2(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_cc5f
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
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
                                )),
                            ),
                            branch_hint::kFalse,
                        ),
                        done,
                        &tuple_ConstOrV_Word64_usize::new_i32_0(0),
                    );
                    AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                            AssemblerOpInterface_3260::TaggedEqual(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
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
                                V_MaybeObject::new_Map(AssemblerOpInterface_3260::LoadMapField(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_cc5f
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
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
                                    V_Object::new_OpIndex(argument),
                                    SharedFlag::base_new_bool_ref_758fd(false),
                                )),
                                V_MaybeObject::new_Map(AssemblerOpInterface_3260::LoadRoot_1028(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_cc5f
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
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
                                )),
                            ),
                            branch_hint::kNone,
                        ),
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Word64(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        done,
                        &tuple_ConstOrV_Word64_usize::new_V_Word64_0(AssemblerOpInterface_3260::LoadField_Word64(
                            &raw mut (*Self::Asm(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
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
                            V_Object::new_HeapObject(V_HeapObject::Cast(argument)),
                            &AccessBuilder::ForJSExternalObjectValue(),
                        )),
                    );
                    let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Word64(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        done,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let is_bound_245: *mut bool = get_0_bool_V_Word64_1102(&raw mut parts);
                    let result: *mut V_Word64 = get_1_bool_V_Word64_1102(&raw mut parts);
                    (*result).base
                }
                c_type_info_type::kSeqOneByteString => {
                    AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                            AssemblerOpInterface_3260::ObjectIsSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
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
                                V_Object::new_OpIndex(argument),
                            ),
                            branch_hint::kNone,
                        ),
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    let argument_obj = V_HeapObject::Cast(argument);
                    let map = AssemblerOpInterface_3260::LoadMapField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        V_Object::new_HeapObject(argument_obj),
                        SharedFlag::base_new_bool_ref_758fd(false),
                    );
                    let instance_type = AssemblerOpInterface_3260::LoadInstanceTypeField(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        map,
                    );
                    let encoding = AssemblerOpInterface_3260::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        ConstOrV_Word32_u32::new_Word32(instance_type),
                        ConstOrV_Word32_u32::new(kIsNotStringMask | kStringRepresentationAndEncodingMask),
                    );
                    AssemblerOpInterface_3260::ControlFlowHelper_GotoIfNot_Label(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                            AssemblerOpInterface_3260::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_cc5f
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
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
                                ConstOrV_Word32_u32::new_Word32(encoding),
                                ConstOrV_Word32_u32::new(kSeqOneByteStringTag),
                            ),
                            branch_hint::kNone,
                        ),
                        handle_error,
                        rt::zeroed!(tuple),
                    );
                    let length_in_bytes = AssemblerOpInterface_3260::LoadField_Word64(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        V_Object::new_HeapObject(argument_obj),
                        &AccessBuilder::ForStringLength(),
                    );
                    let data_ptr = AssemblerOpInterface_3260::GetElementStartPointer_HeapObject(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        argument_obj,
                        &AccessBuilder::ForSeqOneByteStringCharacter(),
                    );
                    let kAlign = align_of::<FastOneByteString>() as i32;
                    let kSize = size_of::<FastOneByteString>() as i32;
                    let stack_slot = AssemblerOpInterface_3260::StackSlot(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        kSize,
                        kAlign,
                        false,
                    )
                    .base;
                    AssemblerOpInterface_3260::StoreOffHeap(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        stack_slot,
                        data_ptr.base,
                        MemoryRepresentation::UintPtr(),
                        0,
                    );
                    AssemblerOpInterface_3260::StoreOffHeap(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                        stack_slot,
                        length_in_bytes.base,
                        MemoryRepresentation::Uint32(),
                        size_of::<usize>() as i32,
                    );
                    stack_slot
                }
                _ => argument,
            }
        }
    }
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn ClampFastCallArgument(this: *mut Self, argument: V_Float64, scalar_type: CTypeInfo_Type) -> OpIndex {
        let mut min = 0.0f64;
        let mut max = 0.0f64;
        match scalar_type {
            c_type_info_type::kInt32 => {
                min = i32::MIN as f64;
                max = i32::MAX as f64;
            }
            c_type_info_type::kUint32 => {
                min = 0.0;
                max = u32::MAX as f64;
            }
            c_type_info_type::kInt64 => {
                min = kMinSafeInteger;
                max = kMaxSafeInteger;
            }
            c_type_info_type::kUint64 => {
                min = 0.0;
                max = kMaxSafeInteger;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let clamped = AssemblerOpInterface_5af8::Conditional_Float64_Float64(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_5af8::Float64LessThan(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                ConstOrV_Float64_f64::new(min),
                ConstOrV_Float64_f64::new_Float64(argument),
            )),
            AssemblerOpInterface_5af8::Conditional_Float64_Float64(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_5af8::Float64LessThan(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(argument),
                    ConstOrV_Float64_f64::new(max),
                )),
                argument,
                AssemblerOpInterface_5af8::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    max,
                ),
                branch_hint::kNone,
            ),
            AssemblerOpInterface_5af8::Float64Constant(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                min,
            ),
            branch_hint::kNone,
        );
        rt::large!(done, Label_Float64);
        Label_Float64::ctor_de52(done, this, LabelBase_0_Float64::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        let rounded = AssemblerOpInterface_5af8::Float64RoundTiesEven(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ConstOrV_Float64_f64::new_Float64(clamped),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_Float64(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::Float64IsNaN(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    rounded,
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_ConstOrV_Float64_f64::new_f64_0(0.0),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Float64(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            done,
            &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(rounded),
        );
        let mut parts = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label_Float64(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_325: *mut bool = get_0_bool_V_Float64(&raw mut parts);
        let rounded_result: *mut V_Float64 = get_1_bool_V_Float64(&raw mut parts);
        match scalar_type {
            c_type_info_type::kInt32 => {
                AssemblerOpInterface_5af8::ReversibleFloat64ToInt32(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(*rounded_result),
                )
                .base
            }
            c_type_info_type::kUint32 => {
                AssemblerOpInterface_5af8::ReversibleFloat64ToUint32(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(*rounded_result),
                )
                .base
            }
            c_type_info_type::kInt64 => {
                AssemblerOpInterface_5af8::ReversibleFloat64ToInt64(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(*rounded_result),
                )
                .base
            }
            c_type_info_type::kUint64 => {
                AssemblerOpInterface_5af8::ReversibleFloat64ToUint64(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(*rounded_result),
                )
                .base
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn ClampFastCallArgument(this: *mut Self, argument: V_Float64, scalar_type: CTypeInfo_Type) -> OpIndex {
        let mut min = 0.0f64;
        let mut max = 0.0f64;
        match scalar_type {
            c_type_info_type::kInt32 => {
                min = i32::MIN as f64;
                max = i32::MAX as f64;
            }
            c_type_info_type::kUint32 => {
                min = 0.0;
                max = u32::MAX as f64;
            }
            c_type_info_type::kInt64 => {
                min = kMinSafeInteger;
                max = kMaxSafeInteger;
            }
            c_type_info_type::kUint64 => {
                min = 0.0;
                max = kMaxSafeInteger;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let clamped = AssemblerOpInterface_3260::Conditional_Float64_Float64(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Float64LessThan(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                ConstOrV_Float64_f64::new(min),
                ConstOrV_Float64_f64::new_Float64(argument),
            )),
            AssemblerOpInterface_3260::Conditional_Float64_Float64(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_3260::Float64LessThan(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Float64_f64::new_Float64(argument),
                    ConstOrV_Float64_f64::new(max),
                )),
                argument,
                AssemblerOpInterface_3260::Float64Constant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    max,
                ),
                branch_hint::kNone,
            ),
            AssemblerOpInterface_3260::Float64Constant(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                min,
            ),
            branch_hint::kNone,
        );
        rt::large!(done, Label_Float64);
        Label_Float64::ctor_4024(done, this, LabelBase_0_Float64::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        let rounded = AssemblerOpInterface_3260::Float64RoundTiesEven(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            ConstOrV_Float64_f64::new_Float64(clamped),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_Float64(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
                AssemblerOpInterface_3260::Float64IsNaN(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    rounded,
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_ConstOrV_Float64_f64::new_f64_0(0.0),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_Float64(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            done,
            &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(rounded),
        );
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_Float64(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_325: *mut bool = get_0_bool_V_Float64(&raw mut parts);
        let rounded_result: *mut V_Float64 = get_1_bool_V_Float64(&raw mut parts);
        match scalar_type {
            c_type_info_type::kInt32 => {
                AssemblerOpInterface_3260::ReversibleFloat64ToInt32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Float64_f64::new_Float64(*rounded_result),
                )
                .base
            }
            c_type_info_type::kUint32 => {
                AssemblerOpInterface_3260::ReversibleFloat64ToUint32(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Float64_f64::new_Float64(*rounded_result),
                )
                .base
            }
            c_type_info_type::kInt64 => {
                AssemblerOpInterface_3260::ReversibleFloat64ToInt64(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Float64_f64::new_Float64(*rounded_result),
                )
                .base
            }
            c_type_info_type::kUint64 => {
                AssemblerOpInterface_3260::ReversibleFloat64ToUint64(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Float64_f64::new_Float64(*rounded_result),
                )
                .base
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn DefaultReturnValue(this: *mut Self, c_signature: *const CFunctionInfo) -> V_Any {
        match (*CFunctionInfo::ReturnInfo(c_signature)).GetType() {
            c_type_info_type::kVoid => {
                return V_Any::new_Undefined(AssemblerOpInterface_5af8::LoadRoot_0(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                ));
            }
            c_type_info_type::kBool | c_type_info_type::kInt32 | c_type_info_type::kUint32 => {
                return V_Any::new_Word32(AssemblerOpInterface_5af8::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    0,
                ));
            }
            c_type_info_type::kInt64 | c_type_info_type::kUint64 => {
                let repr: CFunctionInfo_Int64Representation = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V_Any::new_Word64(AssemblerOpInterface_5af8::Word64Constant(
                        &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                        0,
                    ));
                }
                return V_Any::new_Float64(AssemblerOpInterface_5af8::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    0.0,
                ));
            }
            c_type_info_type::kFloat32 => {
                return V_Any::new_Float32(AssemblerOpInterface_5af8::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    0.0,
                ));
            }
            c_type_info_type::kFloat64 => {
                return V_Any::new_Float64(AssemblerOpInterface_5af8::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    0.0,
                ));
            }
            c_type_info_type::kPointer => {
                return V_Any::new_Undefined(AssemblerOpInterface_5af8::LoadRoot_0(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                ));
            }
            c_type_info_type::kAny
            | c_type_info_type::kSeqOneByteString
            | c_type_info_type::kV8Value
            | c_type_info_type::kApiObject
            | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn DefaultReturnValue(this: *mut Self, c_signature: *const CFunctionInfo) -> V_Any {
        match (*CFunctionInfo::ReturnInfo(c_signature)).GetType() {
            c_type_info_type::kVoid => {
                return V_Any::new_Undefined(AssemblerOpInterface_3260::LoadRoot_0(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                ));
            }
            c_type_info_type::kBool | c_type_info_type::kInt32 | c_type_info_type::kUint32 => {
                return V_Any::new_Word32(AssemblerOpInterface_3260::Word32Constant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                ));
            }
            c_type_info_type::kInt64 | c_type_info_type::kUint64 => {
                let repr: CFunctionInfo_Int64Representation = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V_Any::new_Word64(AssemblerOpInterface_3260::Word64Constant(
                        &raw mut (*Self::Asm(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
                    ));
                }
                return V_Any::new_Float64(AssemblerOpInterface_3260::Float64Constant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    0.0,
                ));
            }
            c_type_info_type::kFloat32 => {
                return V_Any::new_Float32(AssemblerOpInterface_3260::Float32Constant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    0.0,
                ));
            }
            c_type_info_type::kFloat64 => {
                return V_Any::new_Float64(AssemblerOpInterface_3260::Float64Constant(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    0.0,
                ));
            }
            c_type_info_type::kPointer => {
                return V_Any::new_Undefined(AssemblerOpInterface_3260::LoadRoot_0(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                ));
            }
            c_type_info_type::kAny
            | c_type_info_type::kSeqOneByteString
            | c_type_info_type::kV8Value
            | c_type_info_type::kApiObject
            | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn ConvertReturnValue(this: *mut Self, c_signature: *const CFunctionInfo, result: OpIndex) -> V_Any {
        match (*CFunctionInfo::ReturnInfo(c_signature)).GetType() {
            c_type_info_type::kVoid => {
                return V_Any::new_Undefined(AssemblerOpInterface_5af8::LoadRoot_0(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                ));
            }
            c_type_info_type::kBool => {
                return V_Any::new_Word32(AssemblerOpInterface_5af8::Word32BitwiseAnd(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(result),
                    ConstOrV_Word32_u32::new(0xFF),
                ));
            }
            c_type_info_type::kInt32
            | c_type_info_type::kUint32
            | c_type_info_type::kFloat32
            | c_type_info_type::kFloat64 => return V_Any::new_OpIndex(result),
            c_type_info_type::kInt64 => {
                let repr: CFunctionInfo_Int64Representation = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V_Any::new_OpIndex(result);
                }
                return V_Any::new_Float64(AssemblerOpInterface_5af8::ChangeInt64ToFloat64(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_OpIndex(result),
                ));
            }
            c_type_info_type::kUint64 => {
                let repr: CFunctionInfo_Int64Representation = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V_Any::new_OpIndex(result);
                }
                return V_Any::new_Float64(AssemblerOpInterface_5af8::ChangeUint64ToFloat64(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_OpIndex(result),
                ));
            }
            c_type_info_type::kPointer => {
                return V_Any::new_HeapObject(Self::BuildAllocateJSExternalObject(this, V_Word64::new_OpIndex(result)));
            }
            c_type_info_type::kAny
            | c_type_info_type::kSeqOneByteString
            | c_type_info_type::kV8Value
            | c_type_info_type::kApiObject
            | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn ConvertReturnValue(this: *mut Self, c_signature: *const CFunctionInfo, result: OpIndex) -> V_Any {
        match (*CFunctionInfo::ReturnInfo(c_signature)).GetType() {
            c_type_info_type::kVoid => {
                return V_Any::new_Undefined(AssemblerOpInterface_3260::LoadRoot_0(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                ));
            }
            c_type_info_type::kBool => {
                return V_Any::new_Word32(AssemblerOpInterface_3260::Word32BitwiseAnd(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Word32_u32::new_OpIndex(result),
                    ConstOrV_Word32_u32::new(0xFF),
                ));
            }
            c_type_info_type::kInt32
            | c_type_info_type::kUint32
            | c_type_info_type::kFloat32
            | c_type_info_type::kFloat64 => return V_Any::new_OpIndex(result),
            c_type_info_type::kInt64 => {
                let repr: CFunctionInfo_Int64Representation = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V_Any::new_OpIndex(result);
                }
                return V_Any::new_Float64(AssemblerOpInterface_3260::ChangeInt64ToFloat64(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Word64_usize::new_OpIndex(result),
                ));
            }
            c_type_info_type::kUint64 => {
                let repr: CFunctionInfo_Int64Representation = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V_Any::new_OpIndex(result);
                }
                return V_Any::new_Float64(AssemblerOpInterface_3260::ChangeUint64ToFloat64(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Word64_usize::new_OpIndex(result),
                ));
            }
            c_type_info_type::kPointer => {
                return V_Any::new_HeapObject(Self::BuildAllocateJSExternalObject(this, V_Word64::new_OpIndex(result)));
            }
            c_type_info_type::kAny
            | c_type_info_type::kSeqOneByteString
            | c_type_info_type::kV8Value
            | c_type_info_type::kApiObject
            | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn BuildAllocateJSExternalObject(this: *mut Self, pointer: V_Word64) -> V_HeapObject {
        rt::large!(done, Label_HeapObject);
        Label_HeapObject::ctor_e779(done, this, LabelBase_0_HeapObject::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_HeapObject(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::WordPtrEqual(
                    &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_Word64(pointer),
                    ConstOrV_Word64_usize::new(0),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_HeapObject::new_V_Null_0(AssemblerOpInterface_5af8::LoadRoot_2(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            )),
        );
        let mut external = AssemblerOpInterface_5af8::Allocate_HeapObject(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new(size_of::<JSExternalObject>()),
            allocation_type::kYoung,
            kTaggedAligned,
        );
        AssemblerOpInterface_5af8::InitializeField_HeapObject(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            &raw mut external,
            &AccessBuilder::ForMap(kMapWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
            V_Any::new_Map(AssemblerOpInterface_5af8::LoadRoot_1028(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            )),
        );
        let empty_fixed_array = AssemblerOpInterface_5af8::LoadRoot_27(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
        );
        AssemblerOpInterface_5af8::InitializeField_HeapObject(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            &raw mut external,
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            V_Any::new_FixedArray(empty_fixed_array),
        );
        AssemblerOpInterface_5af8::InitializeField_HeapObject(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            &raw mut external,
            &AccessBuilder::ForJSObjectElements(),
            V_Any::new_FixedArray(empty_fixed_array),
        );
        let isolate_ptr = AssemblerOpInterface_5af8::ExternalConstant(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ExternalReference::isolate_address(),
        );
        let mut builder =
            SignatureBuilder_MachineSignature_MachineType::new_Zone(Assembler_3cdf::graph_zone(Self::Asm(this)), 1, 2);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Uint32());
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry = AssemblerOpInterface_5af8::ExternalConstant(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            ExternalReference::allocate_and_initialize_young_external_pointer_table_entry(),
        );
        let call_descriptor = Linkage::GetSimplifiedCDescriptor(
            Assembler_3cdf::graph_zone(Self::Asm(this)),
            SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoThrow),
        );
        let handle = AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            V_CallTarget::new_OpIndex(allocate_and_initialize_young_external_pointer_table_entry),
            initializer_list_OpIndex {
                __begin_: &[isolate_ptr, pointer.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            TSCallDescriptor::Create(
                call_descriptor,
                CanThrow::new(false),
                LazyDeoptOnThrow::new(false),
                Assembler_3cdf::graph_zone(Self::Asm(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            ),
            OpEffects::new().CanCallAnything(),
        )
        .base;
        AssemblerOpInterface_5af8::InitializeField_HeapObject(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            &raw mut external,
            &AccessBuilder::ForJSExternalObjectPointerHandle(),
            V_Any::new_OpIndex(handle),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_HeapObject(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            done,
            &tuple_V_HeapObject::new_V_HeapObject_0(AssemblerOpInterface_5af8::FinishInitialization_HeapObject(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                &raw mut external,
            )),
        );
        let mut parts = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label_HeapObject(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_461: *mut bool = get_0_bool_V_HeapObject(&raw mut parts);
        let result: *mut V_HeapObject = get_1_bool_V_HeapObject(&raw mut parts);
        *result
    }
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn BuildAllocateJSExternalObject(this: *mut Self, pointer: V_Word64) -> V_HeapObject {
        rt::large!(done, Label_HeapObject);
        Label_HeapObject::ctor_022c(done, this, LabelBase_0_HeapObject::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        AssemblerOpInterface_3260::ControlFlowHelper_GotoIf_Label_HeapObject(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
                AssemblerOpInterface_3260::WordPtrEqual(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_cc5f
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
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
                    ConstOrV_Word64_usize::new_Word64(pointer),
                    ConstOrV_Word64_usize::new(0),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_HeapObject::new_V_Null_0(AssemblerOpInterface_3260::LoadRoot_2(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
            )),
        );
        let mut external = AssemblerOpInterface_3260::Allocate_HeapObject(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            ConstOrV_Word64_usize::new(size_of::<JSExternalObject>()),
            allocation_type::kYoung,
            kTaggedAligned,
        );
        AssemblerOpInterface_3260::InitializeField_HeapObject(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &raw mut external,
            &AccessBuilder::ForMap(kMapWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
            V_Any::new_Map(AssemblerOpInterface_3260::LoadRoot_1028(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
            )),
        );
        let empty_fixed_array = AssemblerOpInterface_3260::LoadRoot_27(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
        );
        AssemblerOpInterface_3260::InitializeField_HeapObject(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &raw mut external,
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            V_Any::new_FixedArray(empty_fixed_array),
        );
        AssemblerOpInterface_3260::InitializeField_HeapObject(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &raw mut external,
            &AccessBuilder::ForJSObjectElements(),
            V_Any::new_FixedArray(empty_fixed_array),
        );
        let isolate_ptr = AssemblerOpInterface_3260::ExternalConstant(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            ExternalReference::isolate_address(),
        );
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new_Zone(
            Assembler_GraphVisitor_bef9::graph_zone(Self::Asm(this)),
            1,
            2,
        );
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Uint32());
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry = AssemblerOpInterface_3260::ExternalConstant(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            ExternalReference::allocate_and_initialize_young_external_pointer_table_entry(),
        );
        let call_descriptor = Linkage::GetSimplifiedCDescriptor(
            Assembler_GraphVisitor_bef9::graph_zone(Self::Asm(this)),
            SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoThrow),
        );
        let handle = AssemblerOpInterface_3260::Call_AnyOrNone(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            V_CallTarget::new_OpIndex(allocate_and_initialize_young_external_pointer_table_entry),
            initializer_list_OpIndex {
                __begin_: &[isolate_ptr, pointer.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            TSCallDescriptor::Create(
                call_descriptor,
                CanThrow::new(false),
                LazyDeoptOnThrow::new(false),
                Assembler_GraphVisitor_bef9::graph_zone(Self::Asm(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            ),
            OpEffects::new().CanCallAnything(),
        )
        .base;
        AssemblerOpInterface_3260::InitializeField_HeapObject(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &raw mut external,
            &AccessBuilder::ForJSExternalObjectPointerHandle(),
            V_Any::new_OpIndex(handle),
        );
        AssemblerOpInterface_3260::ControlFlowHelper_Goto_Label_HeapObject(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            done,
            &tuple_V_HeapObject::new_V_HeapObject_0(AssemblerOpInterface_3260::FinishInitialization_HeapObject(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                &raw mut external,
            )),
        );
        let mut parts = AssemblerOpInterface_3260::ControlFlowHelper_Bind_Label_HeapObject(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_461: *mut bool = get_0_bool_V_HeapObject(&raw mut parts);
        let result: *mut V_HeapObject = get_1_bool_V_HeapObject(&raw mut parts);
        *result
    }
}

impl FastApiCallLoweringReducer_e5ed {
    #[inline]
    pub unsafe fn WrapFastCall(
        this: *mut Self,
        descriptor: *const TSCallDescriptor,
        callee: OpIndex,
        frame_state: V_LazyFrameState,
        context: V_Context,
        arguments: Vector_const_OpIndex,
    ) -> OpIndex {
        // CPU profiler support.
        let target_address = AssemblerOpInterface_5af8::IsolateField(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            isolate_field_id::kFastApiCallTarget,
        );
        AssemblerOpInterface_5af8::StoreOffHeap(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            target_address,
            callee,
            MemoryRepresentation::UintPtr(),
            0,
        );
        let context_address = AssemblerOpInterface_5af8::IsolateField(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            isolate_field_id::kContext,
        );
        AssemblerOpInterface_5af8::StoreOffHeap(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            context_address,
            AssemblerOpInterface_5af8::BitcastHeapObjectToWordPtr(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                V_HeapObject::new_Context(context),
            )
            .base,
            MemoryRepresentation::UintPtr(),
            0,
        );
        // Create the fast call.
        let result = AssemblerOpInterface_5af8::Call_AnyOrNone_OptionalV_LazyFrameState(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            V_CallTarget::new_OpIndex(callee),
            OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
            arguments,
            descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base;
        AssemblerOpInterface_5af8::StoreOffHeap(
            &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
            target_address,
            AssemblerOpInterface_5af8::IntPtrConstant(
                &raw mut (*Self::Asm(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base,
                0,
            )
            .base,
            MemoryRepresentation::UintPtr(),
            0,
        );
        result
    }
}

impl FastApiCallLoweringReducer_1201 {
    #[inline]
    pub unsafe fn WrapFastCall(
        this: *mut Self,
        descriptor: *const TSCallDescriptor,
        callee: OpIndex,
        frame_state: V_LazyFrameState,
        context: V_Context,
        arguments: Vector_const_OpIndex,
    ) -> OpIndex {
        // CPU profiler support.
        let target_address = AssemblerOpInterface_3260::IsolateField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            isolate_field_id::kFastApiCallTarget,
        );
        AssemblerOpInterface_3260::StoreOffHeap(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            target_address,
            callee,
            MemoryRepresentation::UintPtr(),
            0,
        );
        let context_address = AssemblerOpInterface_3260::IsolateField(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            isolate_field_id::kContext,
        );
        AssemblerOpInterface_3260::StoreOffHeap(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            context_address,
            AssemblerOpInterface_3260::BitcastHeapObjectToWordPtr(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
                V_HeapObject::new_Context(context),
            )
            .base,
            MemoryRepresentation::UintPtr(),
            0,
        );
        // Create the fast call.
        let result = AssemblerOpInterface_3260::Call_AnyOrNone_OptionalV_LazyFrameState(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            V_CallTarget::new_OpIndex(callee),
            OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
            arguments,
            descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base;
        AssemblerOpInterface_3260::StoreOffHeap(
            &raw mut (*Self::Asm(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            target_address,
            AssemblerOpInterface_3260::IntPtrConstant(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        result
    }
}
