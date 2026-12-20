// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/turboshaft-builtins-assembler-inl.h

use crate::include::v8_internal::Is64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::lib::tuple::tuple;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_033b6, __Cr_source_location___impl_value_69770,
    __Cr_source_location___impl_value_b88b1, __Cr_source_location___impl_value_bab62,
    __Cr_source_location___impl_value_c6325, __Cr_source_location___impl_value_f005f,
};
use crate::src::builtins::copies::src::base::strong_alias::StrongAlias_IsKnownTaggedPointerTag_bool;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_4a7d, AssemblerOpInterface_4a7d_ControlFlowHelper_IfState, Assembler_e670,
    ScopedVar_HeapObject_8cb4, Var_HeapObject_29b9, Var_Smi_be9d,
};
use crate::src::builtins::copies::src::compiler::turboshaft::index::{
    V_BytecodeArray, V_JSAnyNotNumber, V_Oddball, V_Union_FeedbackVector_Undefined,
};
use crate::src::builtins::copies::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer_43c5;
use crate::src::builtins::copies::src::compiler::turboshaft::variable_reducer::VariableReducer_9797;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{BinaryOperationFeedback, branch_hint};
use crate::src::compiler::code_assembler::CodeAssembler_MessageWithSourceLocation;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    ConditionWithHint, Label, LabelBase_0, Label_BigInt, Label_Word32, LoopLabel,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::builtin_NonNumberToNumeric_Arguments;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float64_f64, ConstOrV_Smi_Tagged_Smi, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OptionalOpIndex,
    OptionalV_LazyFrameState, V_Any, V_BigInt, V_Context, V_FeedbackVector, V_HeapNumber, V_HeapObject, V_MaybeObject,
    V_Numeric, V_Object, V_Smi, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::LoadOp_Kind;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_BigIntUnaryOp_Arguments, runtime_ReThrow_Arguments,
};
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_f9fd1;
use crate::src::copies::lib::__optional::optional::{optional_bool, optional_isize};
use crate::src::copies::lib::tuple::{
    get_0_bool_1102, get_0_bool_LoopLabel_Label, get_1_bool_LoopLabel_Label, get_2_bool_LoopLabel_Label,
    tuple_ConstOrV_Word32_u32, tuple_V_BigInt, tuple_bool_LoopLabel_Label,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::{ElementsKind, ElementsKindToShiftSize, HOLEY_ELEMENTS};
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode, update_feedback_mode};
use crate::src::objects::instance_type::{BIGINT_TYPE, ODDBALL_TYPE};
use crate::src::objects::objects::{
    SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC, SKIP_WRITE_BARRIER_SCOPE, UNSAFE_SKIP_WRITE_BARRIER,
    UPDATE_EPHEMERON_KEY_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode, object_conversion,
};
use crate::src::objects::smi::Smi;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCollectorReducer_35d3 {
    pub base: VariableReducer_9797,
    pub isolate_: *mut Isolate,
    pub factory_: *mut Factory,
    pub broker_: *mut JSHeapBroker,
    pub undetectable_objects_protector_: optional_bool,
    pub maybe_feedback_vector_: V_Union_FeedbackVector_Undefined,
    pub slot_id_: V_Word64,
    pub bytecode_array_: V_BytecodeArray,
    pub embedded_feedback_offset_: V_Word64,
    pub feedback_mode_: FeedbackCollectorReducer_35d3_FeedbackMode,
    pub feedback_: Var_Smi_be9d,
    pub feedback_on_exception_: Var_Smi_be9d,
    pub mode_: UpdateFeedbackMode,
}

impl FeedbackCollectorReducer_35d3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineLoweringReducer_43c5::ctor(this as *mut MachineLoweringReducer_43c5);
        (*this).maybe_feedback_vector_ = V_Union_FeedbackVector_Undefined::new();
        (*this).slot_id_ = V_Word64::new();
        (*this).bytecode_array_ = V_BytecodeArray::new();
        (*this).embedded_feedback_offset_ = V_Word64::new();
        (*this).feedback_mode_ = feedback_collector_reducer_35d3_feedback_mode::kVectorSlot;
        (*this).feedback_ = Var_Smi_be9d::new_843e(this);
        (*this).feedback_on_exception_ = Var_Smi_be9d::new_843e(this);
        (*this).mode_ = Self::DefaultUpdateFeedbackMode();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineLoweringReducer_43c5::dtor(this as *mut MachineLoweringReducer_43c5); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn HasFeedbackCollector() -> bool { true }
}

pub type FeedbackCollectorReducer_35d3_FeedbackMode = i32;
pub mod feedback_collector_reducer_35d3_feedback_mode {
    pub const kVectorSlot: i32 = 0;
    pub const kEmbedded: i32 = 1;
}

impl FeedbackCollectorReducer_35d3 {
    #[inline]
    pub unsafe fn CombineFeedback(this: *mut Self, additional_feedback: i32) {
        AssemblerOpInterface_4a7d::CodeComment(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            CodeAssembler_MessageWithSourceLocation::new(
                c"CombineFeedback".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_033b6.p() }),
            ),
        );
        Var_Smi_be9d::op_assign(
            &raw mut (*this).feedback_,
            ConstOrV_Smi_Tagged_Smi::new_Smi(Self::SmiBitwiseOr(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                Var_Smi_be9d::to_V_Smi_Smi(&raw const (*this).feedback_),
                AssemblerOpInterface_4a7d::SmiConstant(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    Smi::FromInt(additional_feedback),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn OverwriteFeedback(this: *mut Self, new_feedback: i32) {
        AssemblerOpInterface_4a7d::CodeComment(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            CodeAssembler_MessageWithSourceLocation::new(
                c"OverwriteFeedback".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bab62.p() }),
            ),
        );
        Var_Smi_be9d::op_assign(
            &raw mut (*this).feedback_,
            ConstOrV_Smi_Tagged_Smi::new_Smi(AssemblerOpInterface_4a7d::SmiConstant(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                Smi::FromInt(new_feedback),
            )),
        );
    }

    #[inline]
    pub unsafe fn CombineExceptionFeedback(this: *mut Self) {
        Var_Smi_be9d::op_assign(
            &raw mut (*this).feedback_,
            ConstOrV_Smi_Tagged_Smi::new_Smi(Self::SmiBitwiseOr(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                Var_Smi_be9d::to_V_Smi_Smi(&raw const (*this).feedback_),
                Var_Smi_be9d::to_V_Smi_Smi(&raw const (*this).feedback_on_exception_),
            )),
        );
    }

    #[inline]
    pub unsafe fn LoadFeedbackVectorSlot(
        this: *mut Self,
        feedback_vector: V_FeedbackVector,
        slot: V_Word64,
        additional_offset: i32,
    ) -> V_MaybeObject {
        AssemblerOpInterface_4a7d::CodeComment(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            CodeAssembler_MessageWithSourceLocation::new(
                c"LoadFeedbackVectorSlot".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f005f.p() }),
            ),
        );
        let header_size: i32 = FeedbackVector::kRawFeedbackSlotsOffset.wrapping_add(additional_offset);
        let offset = BuiltinsReducer_3ab1::ElementOffsetFromIndex(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
            ConstOrV_Word64_usize::new_Word64(slot),
            HOLEY_ELEMENTS,
            header_size as isize,
        );
        V_MaybeObject::Cast(
            AssemblerOpInterface_4a7d::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                feedback_vector.base,
                OptionalOpIndex::new_OpIndex(offset.base),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                0,
                0,
            ),
        )
    }

    #[inline]
    pub unsafe fn StoreFeedbackVectorSlot(
        this: *mut Self,
        feedback_vector: V_FeedbackVector,
        slot: V_Word64,
        value: V_Object,
        barrier_mode: WriteBarrierMode,
        additional_offset: i32,
    ) {
        AssemblerOpInterface_4a7d::CodeComment(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            CodeAssembler_MessageWithSourceLocation::new(
                c"StoreFeedbackVectorSlot".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b88b1.p() }),
            ),
        );
        let header_size: i32 = FeedbackVector::kRawFeedbackSlotsOffset.wrapping_add(additional_offset);
        let offset = BuiltinsReducer_3ab1::ElementOffsetFromIndex(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
            ConstOrV_Word64_usize::new_Word64(slot),
            HOLEY_ELEMENTS,
            header_size as isize,
        );
        match barrier_mode {
            SKIP_WRITE_BARRIER => {
                AssemblerOpInterface_4a7d::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_16b22(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    feedback_vector.base,
                    OptionalOpIndex::new_OpIndex(offset.base),
                    value.base,
                    LoadOp_Kind::TaggedBase(),
                    MemoryRepresentation::AnyTagged(),
                    kNoWriteBarrier,
                    0,
                    0,
                    false,
                    kTrustedPointerNullTag,
                );
            }
            SKIP_WRITE_BARRIER_SCOPE | SKIP_WRITE_BARRIER_FOR_GC | UNSAFE_SKIP_WRITE_BARRIER | UPDATE_WRITE_BARRIER => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            UPDATE_EPHEMERON_KEY_WRITE_BARRIER => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn SetEmbeddedFeedback(this: *mut Self, bytecode_array: V_BytecodeArray, feedback_offset: V_Word64) {
        (*this).bytecode_array_ = bytecode_array;
        (*this).embedded_feedback_offset_ = feedback_offset;
        Var_Smi_be9d::op_assign(
            &raw mut (*this).feedback_,
            ConstOrV_Smi_Tagged_Smi::new_Smi(AssemblerOpInterface_4a7d::SmiConstant(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                Smi::FromInt(0),
            )),
        );
        Var_Smi_be9d::op_assign(
            &raw mut (*this).feedback_on_exception_,
            ConstOrV_Smi_Tagged_Smi::new_Smi(Var_Smi_be9d::Get(&raw const (*this).feedback_)),
        );
        (*this).feedback_mode_ = feedback_collector_reducer_35d3_feedback_mode::kEmbedded;
    }

    #[inline]
    pub unsafe fn DefaultUpdateFeedbackMode() -> UpdateFeedbackMode { update_feedback_mode::kOptionalFeedback }

    #[inline]
    pub unsafe fn UpdateFeedback(this: *mut Self) {
        if (*this).feedback_mode_ == feedback_collector_reducer_35d3_feedback_mode::kEmbedded {
            Self::UpdateEmbeddedFeedback(this);
            return;
        }
        AssemblerOpInterface_4a7d::CodeComment(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            CodeAssembler_MessageWithSourceLocation::new(
                c"UpdateFeedback".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6325.p() }),
            ),
        );
        if (*this).mode_ == update_feedback_mode::kNoFeedback {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        rt::local!(done, Label);
        Label::ctor_622b(done, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        if (*this).mode_ == update_feedback_mode::kOptionalFeedback {
            AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                ConditionWithHint::new(
                    AssemblerOpInterface_4a7d::IsUndefined(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_Union_FeedbackVector_Undefined((*this).maybe_feedback_vector_),
                    ),
                    branch_hint::kNone,
                ),
                done,
                rt::zeroed!(tuple),
            );
        }
        let feedback_vector = V_FeedbackVector::Cast_Union_FeedbackVector_Undefined((*this).maybe_feedback_vector_);
        let feedback_element = Self::LoadFeedbackVectorSlot(this, feedback_vector, (*this).slot_id_, 0);
        let previous_feedback = V_Smi::Cast_MaybeObject(feedback_element);
        let combined_feedback = Self::SmiBitwiseOr(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
            previous_feedback,
            Var_Smi_be9d::to_V_Smi_Smi(&raw const (*this).feedback_),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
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
                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIfNot(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_4a7d::SmiEqual(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Smi_Tagged_Smi::new_Smi(previous_feedback),
                                ConstOrV_Smi_Tagged_Smi::new_Smi(combined_feedback),
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Self::StoreFeedbackVectorSlot(
                        this,
                        feedback_vector,
                        (*this).slot_id_,
                        V_Object::new_Smi(combined_feedback),
                        SKIP_WRITE_BARRIER,
                        0,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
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
        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            rt::zeroed!(tuple),
        );
        let mut parts = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_399: *mut bool = get_0_bool_1102(&raw mut parts);
    }

    #[inline]
    pub unsafe fn SmiBitwiseOr(this: *mut Self, a: V_Smi, b: V_Smi) -> V_Smi {
        AssemblerOpInterface_4a7d::BitcastWordPtrToSmi(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_4a7d::WordPtrBitwiseOr(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_4a7d::BitcastSmiToWordPtr(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    a,
                )),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_4a7d::BitcastSmiToWordPtr(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    b,
                )),
            ),
        )
    }

    #[inline]
    pub unsafe fn UpdateEmbeddedFeedback(this: *mut Self) {
        AssemblerOpInterface_4a7d::CodeComment(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            CodeAssembler_MessageWithSourceLocation::new(
                c"UpdateEmbeddedFeedback".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_69770.p() }),
            ),
        );
        rt::local!(done, Label);
        Label::ctor_622b(done, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        // Load old encoded feedback byte from BytecodeArray.
        let old_feedback = V_Word32::new_OpIndex(
            AssemblerOpInterface_4a7d::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                (*this).bytecode_array_.base,
                OptionalOpIndex::new_OpIndex((*this).embedded_feedback_offset_.base),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::Uint8(),
                0,
                0,
            ),
        );
        // Encode current feedback (Smi bits → type index via encode table).
        let encode_table = V_Word64::new_OpIndex(AssemblerOpInterface_4a7d::ExternalConstant(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ExternalReference::binary_operation_feedback_encode_table(),
        ));
        let feedback_word = AssemblerOpInterface_4a7d::ChangeUint32ToUintPtr(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_4a7d::UntagSmi(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                Var_Smi_be9d::to_V_Smi_Smi(&raw const (*this).feedback_),
            ),
        );
        let current_index = V_Word32::new_OpIndex(
            AssemblerOpInterface_4a7d::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                encode_table.base,
                OptionalOpIndex::new_OpIndex(feedback_word.base),
                LoadOp_Kind::RawAligned(),
                MemoryRepresentation::Uint8(),
                0,
                0,
            ),
        );
        // Combine via transition table: table[old << kShift | current].
        let kShift: i32 = 4;
        let transition_table = V_Word64::new_OpIndex(AssemblerOpInterface_4a7d::ExternalConstant(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ExternalReference::binary_operation_feedback_transition_table(),
        ));
        let table_index = AssemblerOpInterface_4a7d::Word32BitwiseOr(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_4a7d::Word32ShiftLeft(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(old_feedback),
                ConstOrV_Word32_u32::new(kShift as u32),
            )),
            ConstOrV_Word32_u32::new_Word32(current_index),
        );
        let new_feedback = V_Word32::new_OpIndex(
            AssemblerOpInterface_4a7d::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                transition_table.base,
                OptionalOpIndex::new_OpIndex(
                    AssemblerOpInterface_4a7d::ChangeUint32ToUintPtr(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        table_index,
                    )
                    .base,
                ),
                LoadOp_Kind::RawAligned(),
                MemoryRepresentation::Uint8(),
                0,
                0,
            ),
        );
        AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_4a7d::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(old_feedback),
                    ConstOrV_Word32_u32::new_Word32(new_feedback),
                ),
                branch_hint::kNone,
            ),
            done,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_4a7d::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_16b22(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            (*this).bytecode_array_.base,
            OptionalOpIndex::new_OpIndex((*this).embedded_feedback_offset_.base),
            new_feedback.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::Uint8(),
            kNoWriteBarrier,
            0,
            0,
            false,
            kTrustedPointerNullTag,
        );
        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            rt::zeroed!(tuple),
        );
        let mut parts = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_491: *mut bool = get_0_bool_1102(&raw mut parts);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsReducer_3ab1 {
    pub base: FeedbackCollectorReducer_35d3,
    pub matcher_: OperationMatcher,
}

impl BuiltinsReducer_3ab1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FeedbackCollectorReducer_35d3::ctor(this as *mut FeedbackCollectorReducer_35d3);
        (*this).matcher_ = OperationMatcher::new(PipelineData::graph(Assembler_e670::data(Self::Asm(this))));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FeedbackCollectorReducer_35d3::dtor(this as *mut FeedbackCollectorReducer_35d3);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn EmitEpilog(this: *mut Self, catch_block: *mut Block) {
        if !catch_block.is_null() {
            // If the handler can potentially throw, we catch the exception here and
            // update the feedback vector before we rethrow the exception.
            if Assembler_e670::Bind(Self::Asm(this), catch_block, SourceLocation::CurrentIfDebug()) {
                let exception = AssemblerOpInterface_4a7d::CatchBlockBegin(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                );
                FeedbackCollectorReducer_35d3::CombineExceptionFeedback(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                );
                FeedbackCollectorReducer_35d3::UpdateFeedback(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                );
                Self::CallRuntime_ReThrow(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
                    AssemblerOpInterface_4a7d::NoContextConstant(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    ),
                    &runtime_ReThrow_Arguments { exception },
                );
                AssemblerOpInterface_4a7d::Unreachable(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn IsBigIntInstanceType(this: *mut Self, instance_type: ConstOrV_Word32_u32) -> V_Word32 {
        Self::InstanceTypeEqual(this, instance_type, ConstOrV_Word32_u32::new(BIGINT_TYPE as u32))
    }

    #[inline]
    pub unsafe fn IsSmallBigInt(this: *mut Self, value: V_BigInt) -> V_Word32 {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    #[inline]
    pub unsafe fn InstanceTypeEqual(
        this: *mut Self,
        instance_type: ConstOrV_Word32_u32,
        other_instance_type: ConstOrV_Word32_u32,
    ) -> V_Word32 {
        AssemblerOpInterface_4a7d::Word32Equal(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            instance_type,
            other_instance_type,
        )
    }

    #[inline]
    pub unsafe fn ElementOffsetFromIndex(
        this: *mut Self,
        index: ConstOrV_Word64_usize,
        kind: ElementsKind,
        base_size: isize,
    ) -> V_Word64 {
        let element_size_shift = ElementsKindToShiftSize(kind);
        let mut constant_index = Self::TryToIntPtrConstant(this, index);
        if constant_index.to_bool() {
            return AssemblerOpInterface_4a7d::WordPtrConstant(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                base_size.wrapping_add(
                    (1i32.wrapping_shl(element_size_shift as u32) as isize)
                        .wrapping_mul(*optional_isize::__Cr_op_deref_fbba5(&raw mut constant_index)),
                ) as usize,
            );
        }
        if element_size_shift == 0 {
            AssemblerOpInterface_4a7d::WordPtrAdd(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new(base_size as usize),
                index,
            )
        } else {
            AssemblerOpInterface_4a7d::WordPtrAdd(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new(base_size as usize),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_4a7d::WordPtrShiftLeft(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    index,
                    ConstOrV_Word32_u32::new(element_size_shift as u32),
                )),
            )
        }
    }

    #[inline]
    pub unsafe fn TryToIntPtrConstant(this: *mut Self, index: ConstOrV_Word64_usize) -> optional_isize {
        if ConstOrV_Word64_usize::is_constant(&raw const index) {
            return optional_isize::new_usize_0(ConstOrV_Word64_usize::constant_value(&raw const index));
        }
        let mut value: isize = 0;
        if (*this).matcher_.MatchIntegralWordPtrConstant_isize(
            V_Any::new_Word64(ConstOrV_Word64_usize::value(&raw const index)),
            &raw mut value,
        ) {
            return optional_isize::new_isize_0(value);
        }
        optional_isize::new_nullopt_t(nullopt)
    }

    #[inline]
    pub unsafe fn TaggedToWord32OrBigIntImpl_1(
        this: *mut Self,
        context: V_Context,
        value: V_Object,
        is_known_tagged_pointer: StrongAlias_IsKnownTaggedPointerTag_bool,
        if_number: *mut Label_Word32,
        if_bigint: *mut Label_BigInt,
        if_bigint64: *mut Label_BigInt,
    ) {
        if !*StrongAlias_IsKnownTaggedPointerTag_bool::to_bool_ref(&raw const is_known_tagged_pointer) {
            {
                let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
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
                        bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_4a7d::IsSmi(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    value,
                                ),
                                branch_hint::kNone,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        FeedbackCollectorReducer_35d3::CombineFeedback(
                            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                            BinaryOperationFeedback::kSignedSmall as i32,
                        );
                        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            if_number,
                            &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_4a7d::UntagSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Smi::Cast_Object(value),
                            )),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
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
        rt::local!(value_heap_object, ScopedVar_HeapObject_8cb4);
        ScopedVar_HeapObject_8cb4::ctor(value_heap_object, this, V_HeapObject::Cast_Object(value));
        let _value_heap_object = rt::guard(value_heap_object);
        {
            rt::local!(parts, tuple_bool_LoopLabel_Label);
            {
                rt::temp!(t_1, __Cr_function_fn_f9fd1);
                AssemblerOpInterface_4a7d::ControlFlowHelper_While(
                    parts,
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    {
                        __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_241e1(
                            t_1.p(),
                            BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda { this_: this },
                        );
                        t_1.live()
                    },
                );
            }
            let unused_ = rt::guard(parts);
            let run_loop_667: *mut bool = get_0_bool_LoopLabel_Label(parts);
            let loop_header_xx: *mut LoopLabel = get_1_bool_LoopLabel_Label(parts);
            let loop_exit_xx: *mut Label = get_2_bool_LoopLabel_Label(parts);
            while *run_loop_667 {
                let map = AssemblerOpInterface_4a7d::LoadMapField(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    Var_HeapObject_29b9::to_V_Object_Object(value_heap_object as *const Var_HeapObject_29b9),
                    SharedFlag::base_new_bool_ref_758fd(false),
                );
                {
                    let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                            bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_4a7d::IsHeapNumberMap(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        V_Object::new_Map(map),
                                    ),
                                    branch_hint::kNone,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            FeedbackCollectorReducer_35d3::CombineFeedback(
                                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                                BinaryOperationFeedback::kNumber as i32,
                            );
                            let value_float64 = AssemblerOpInterface_4a7d::LoadHeapNumberValue(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_HeapNumber::Cast(Var_HeapObject_29b9::to_OpIndex(
                                    value_heap_object as *const Var_HeapObject_29b9,
                                )),
                            );
                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                if_number,
                                &tuple_ConstOrV_Word32_u32::new_V_Word32_0(
                                    AssemblerOpInterface_4a7d::JSTruncateFloat64ToWord32(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Float64_f64::new_Float64(value_float64),
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                let instance_type = AssemblerOpInterface_4a7d::LoadInstanceTypeField(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    map,
                );
                if 1 == object_conversion::kToNumeric {
                    {
                        let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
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
                                bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConditionWithHint::new(
                                        Self::IsBigIntInstanceType(
                                            this,
                                            ConstOrV_Word32_u32::new_Word32(instance_type),
                                        ),
                                        branch_hint::kNone,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let value_bigint = V_BigInt::Cast(Var_HeapObject_29b9::to_OpIndex(
                                    value_heap_object as *const Var_HeapObject_29b9,
                                ));
                                if Is64() && !if_bigint64.is_null() {
                                    {
                                        let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                                bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base,
                                                    ConditionWithHint::new(
                                                        Self::IsSmallBigInt(this, value_bigint),
                                                        branch_hint::kNone,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                FeedbackCollectorReducer_35d3::CombineFeedback(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
                                                        .base
                                                        .base
                                                        .base,
                                                    BinaryOperationFeedback::kBigInt64 as i32,
                                                );
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_BigInt(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base,
                                                    if_bigint64,
                                                    &tuple_V_BigInt::new_V_BigInt_ref_0(value_bigint),
                                                );
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                FeedbackCollectorReducer_35d3::CombineFeedback(
                                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                                    BinaryOperationFeedback::kBigInt as i32,
                                );
                                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_BigInt(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    if_bigint,
                                    &tuple_V_BigInt::new_V_BigInt_ref_0(value_bigint),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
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
                // Not HeapNumber (or BigInt if conversion == kToNumeric).
                if FeedbackCollectorReducer_35d3::HasFeedbackCollector() {}
                {
                    let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                            bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    Self::InstanceTypeEqual(
                                        this,
                                        ConstOrV_Word32_u32::new_Word32(instance_type),
                                        ConstOrV_Word32_u32::new(ODDBALL_TYPE as u32),
                                    ),
                                    branch_hint::kNone,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            FeedbackCollectorReducer_35d3::OverwriteFeedback(
                                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                                BinaryOperationFeedback::kNumberOrOddball as i32,
                            );
                            let oddball_value = AssemblerOpInterface_4a7d::LoadField_Oddball_b630(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Oddball::Cast(Var_HeapObject_29b9::to_OpIndex(
                                    value_heap_object as *const Var_HeapObject_29b9,
                                )),
                                &AccessBuilderTS::ForHeapNumberOrOddballValue(),
                            );
                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                if_number,
                                &tuple_ConstOrV_Word32_u32::new_V_Word32_0(
                                    AssemblerOpInterface_4a7d::JSTruncateFloat64ToWord32(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Float64_f64::new_Float64(oddball_value),
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                // Not an oddball either -> convert.
                let mut converted_value = V_Object::new();
                FeedbackCollectorReducer_35d3::OverwriteFeedback(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                    BinaryOperationFeedback::kAny as i32,
                );
                converted_value = V_Object::new_Numeric(Self::CallBuiltin_NonNumberToNumeric(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
                    context,
                    &builtin_NonNumberToNumeric_Arguments {
                        input: V_JSAnyNotNumber::Cast(Var_HeapObject_29b9::to_OpIndex(
                            value_heap_object as *const Var_HeapObject_29b9,
                        )),
                    },
                ));
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_4a7d::IsSmi(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            converted_value,
                        ),
                        branch_hint::kNone,
                    ),
                    if_number,
                    &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_4a7d::UntagSmi(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Smi::Cast_Object(converted_value),
                    )),
                );
                Var_HeapObject_29b9::op_assign(
                    value_heap_object as *mut Var_HeapObject_29b9,
                    V_HeapObject::Cast_Object(converted_value),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_EndWhileLoop_LoopLabel_Label(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_667 = false;
            }
        }
        AssemblerOpInterface_4a7d::Unreachable(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda {
    pub this_: *mut BuiltinsReducer_3ab1,
}

impl BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V_Word32 {
        AssemblerOpInterface_4a7d::resolve(
            &raw mut (*BuiltinsReducer_3ab1::Asm((*this).this_))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &ConstOrV_Word32_u32::new(1),
        )
    }
}

impl BuiltinsReducer_3ab1 {
    #[inline]
    pub unsafe fn CallRuntime_BigIntUnaryOp(
        this: *mut Self,
        context: V_Context,
        args: *const runtime_BigIntUnaryOp_Arguments,
    ) -> V_BigInt {
        AssemblerOpInterface_4a7d::CallRuntime_BigIntUnaryOp(this as *mut AssemblerOpInterface_4a7d, context, args)
    }

    #[inline]
    pub unsafe fn CallRuntime_ReThrow(
        this: *mut Self,
        context: V_Context,
        args: *const runtime_ReThrow_Arguments,
    ) -> V_Any {
        AssemblerOpInterface_4a7d::CallRuntime_ReThrow(this as *mut AssemblerOpInterface_4a7d, context, args)
    }

    #[inline]
    pub unsafe fn CallBuiltin_NonNumberToNumeric(
        this: *mut Self,
        context: V_Context,
        args: *const builtin_NonNumberToNumeric_Arguments,
    ) -> V_Numeric {
        AssemblerOpInterface_4a7d::CallBuiltin_NonNumberToNumeric(
            this as *mut AssemblerOpInterface_4a7d,
            OptionalV_LazyFrameState::Nullopt(),
            context,
            args,
            LazyDeoptOnThrow::new(false),
        )
    }
}
