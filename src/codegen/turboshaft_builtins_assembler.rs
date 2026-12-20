// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/turboshaft-builtins-assembler-inl.h

use crate::instance_types;
use crate::include::v8_internal::Is64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_f9fd1;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::source_location;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_bool_LoopLabel_Label};
use crate::opaque::{IsKnownTaggedPointerTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_033b6, __Cr_source_location___impl_value_69770,
    __Cr_source_location___impl_value_b88b1, __Cr_source_location___impl_value_bab62,
    __Cr_source_location___impl_value_c6325, __Cr_source_location___impl_value_f005f,
};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::Assembler_e670;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{BinaryOperationFeedback, branch_hint};
use crate::src::compiler::code_assembler::CodeAssembler_MessageWithSourceLocation;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, ConditionWithHint,
    EmitProjectionReducer_5904, GraphEmitter_b11c, ReducerBase, ScopedVar, Var, kUnknown, turboshaft_Label_12b82,
    turboshaft_Label_6dde7,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::builtin_NonNumberToNumeric_Arguments;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, LazyFrameState, OptionalOpIndex,
    OptionalV, V, V_Union_FeedbackVector_Undefined, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::LoadOp_Kind;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_BigIntUnaryOp_Arguments, runtime_ReThrow_Arguments,
};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::lib::tuple::{get_0_bool_LoopLabel_Label, get_1_bool_LoopLabel_Label, get_2_bool_LoopLabel_Label};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{ElementsKind, ElementsKindToShiftSize, HOLEY_ELEMENTS};
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode, update_feedback_mode};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{
    Object, SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC, SKIP_WRITE_BARRIER_SCOPE, UNSAFE_SKIP_WRITE_BARRIER,
    UPDATE_EPHEMERON_KEY_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode, object_conversion,
};
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::objects::union::{JSAnyNotNumber, MaybeObject, Numeric, internal_Union_e13b5};
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCollectorReducer_35d3 {
    pub base: VariableReducer<EmitProjectionReducer_5904>,
    pub isolate_: *mut Isolate,
    pub factory_: *mut Factory,
    pub broker_: *mut JSHeapBroker,
    pub undetectable_objects_protector_: __Cr_optional_15d95<bool>,
    pub maybe_feedback_vector_: V_Union_FeedbackVector_Undefined,
    pub slot_id_: V<WordWithBits<64>>,
    pub bytecode_array_: V<BytecodeArray>,
    pub embedded_feedback_offset_: V<WordWithBits<64>>,
    pub feedback_mode_: FeedbackCollectorReducer_35d3_FeedbackMode,
    pub feedback_: Var<Smi, Assembler_e670>,
    pub feedback_on_exception_: Var<Smi, Assembler_e670>,
    pub mode_: UpdateFeedbackMode,
}

impl FeedbackCollectorReducer_35d3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer_5904>>::turboshaft_ctor_87a94(
            this as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducer_5904>>,
        );
        (*this).maybe_feedback_vector_ = V_Union_FeedbackVector_Undefined::new();
        (*this).slot_id_ = V::<WordWithBits<64>>::new();
        (*this).bytecode_array_ = V::<BytecodeArray>::new();
        (*this).embedded_feedback_offset_ = V::<WordWithBits<64>>::new();
        (*this).feedback_mode_ = feedback_collector_reducer_35d3_feedback_mode::kVectorSlot;
        (*this).feedback_ = Var::<Smi, Assembler_e670>::new_843e(this);
        (*this).feedback_on_exception_ = Var::<Smi, Assembler_e670>::new_843e(this);
        (*this).mode_ = Self::DefaultUpdateFeedbackMode();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer_5904>>::turboshaft_dtor_6dd4f(
            this as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducer_5904>>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn HasFeedbackCollector() -> bool { true }

    #[inline]
    pub unsafe fn CombineFeedback(this: *mut Self, additional_feedback: i32) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CodeComment_MessageWithSourceLocation_4759_8b060(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, CodeAssembler_MessageWithSourceLocation::new(c"CombineFeedback".as_ptr(), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_033b6.p() })));
        Var::<Smi, Assembler_e670>::op_assign_ConstOrV_Smi_Tagged_Smi(
            &raw mut (*this).feedback_,
            ConstOrV::<Smi, Tagged_Smi>::new_Smi(Self::SmiBitwiseOr(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                Var::<Smi, Assembler_e670>::to_V_Smi_Smi(&raw const (*this).feedback_),
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_SmiConstant_Tagged_Smi_f3045(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    Smi::FromInt(additional_feedback),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn OverwriteFeedback(this: *mut Self, new_feedback: i32) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CodeComment_MessageWithSourceLocation_4759_8b060(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, CodeAssembler_MessageWithSourceLocation::new(c"OverwriteFeedback".as_ptr(), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bab62.p() })));
        Var::<Smi, Assembler_e670>::op_assign_ConstOrV_Smi_Tagged_Smi(
            &raw mut (*this).feedback_,
            ConstOrV::<Smi, Tagged_Smi>::new_Smi(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_SmiConstant_Tagged_Smi_f3045(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    Smi::FromInt(new_feedback),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn CombineExceptionFeedback(this: *mut Self) {
        Var::<Smi, Assembler_e670>::op_assign_ConstOrV_Smi_Tagged_Smi(
            &raw mut (*this).feedback_,
            ConstOrV::<Smi, Tagged_Smi>::new_Smi(Self::SmiBitwiseOr(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                Var::<Smi, Assembler_e670>::to_V_Smi_Smi(&raw const (*this).feedback_),
                Var::<Smi, Assembler_e670>::to_V_Smi_Smi(&raw const (*this).feedback_on_exception_),
            )),
        );
    }

    #[inline]
    pub unsafe fn LoadFeedbackVectorSlot(
        this: *mut Self,
        feedback_vector: V<FeedbackVector>,
        slot: V<WordWithBits<64>>,
        additional_offset: i32,
    ) -> V<MaybeObject> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CodeComment_MessageWithSourceLocation_4759_8b060(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, CodeAssembler_MessageWithSourceLocation::new(c"LoadFeedbackVectorSlot".as_ptr(), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f005f.p() })));
        let header_size = FeedbackVector::kRawFeedbackSlotsOffset.wrapping_add(additional_offset);
        let offset = BuiltinsReducer_3ab1::ElementOffsetFromIndex(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
            ConstOrV_Word64_usize::new_Word64(slot),
            HOLEY_ELEMENTS,
            header_size as isize,
        );
        V::<MaybeObject>::Cast(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, feedback_vector.base, OptionalOpIndex::new_OpIndex(offset.base), LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), 0, 0))
    }

    #[inline]
    pub unsafe fn StoreFeedbackVectorSlot(
        this: *mut Self,
        feedback_vector: V<FeedbackVector>,
        slot: V<WordWithBits<64>>,
        value: V<Object>,
        barrier_mode: WriteBarrierMode,
        additional_offset: i32,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CodeComment_MessageWithSourceLocation_4759_8b060(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, CodeAssembler_MessageWithSourceLocation::new(c"StoreFeedbackVectorSlot".as_ptr(), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b88b1.p() })));
        let header_size = FeedbackVector::kRawFeedbackSlotsOffset.wrapping_add(additional_offset);
        let offset = BuiltinsReducer_3ab1::ElementOffsetFromIndex(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
            ConstOrV_Word64_usize::new_Word64(slot),
            HOLEY_ELEMENTS,
            header_size as isize,
        );
        match barrier_mode {
            SKIP_WRITE_BARRIER => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_16b22(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, feedback_vector.base, OptionalOpIndex::new_OpIndex(offset.base), value.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), kNoWriteBarrier, 0, 0, false, kTrustedPointerNullTag);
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
    pub unsafe fn SetEmbeddedFeedback(
        this: *mut Self,
        bytecode_array: V<BytecodeArray>,
        feedback_offset: V<WordWithBits<64>>,
    ) {
        (*this).bytecode_array_ = bytecode_array;
        (*this).embedded_feedback_offset_ = feedback_offset;
        Var::<Smi, Assembler_e670>::op_assign_ConstOrV_Smi_Tagged_Smi(
            &raw mut (*this).feedback_,
            ConstOrV::<Smi, Tagged_Smi>::new_Smi(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_SmiConstant_Tagged_Smi_f3045(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    Smi::FromInt(0),
                ),
            ),
        );
        Var::<Smi, Assembler_e670>::op_assign_ConstOrV_Smi_Tagged_Smi(
            &raw mut (*this).feedback_on_exception_,
            ConstOrV::<Smi, Tagged_Smi>::new_Smi(Var::<Smi, Assembler_e670>::turboshaft_Get_const_5ddd3(
                &raw const (*this).feedback_,
            )),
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
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CodeComment_MessageWithSourceLocation_4759_8b060(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, CodeAssembler_MessageWithSourceLocation::new(c"UpdateFeedback".as_ptr(), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6325.p() })));
        if (*this).mode_ == update_feedback_mode::kNoFeedback {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        rt::local!(done, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_622b(done, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        if (*this).mode_ == update_feedback_mode::kOptionalFeedback {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e4eac(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::IsUndefined(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<Object>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>((*this).maybe_feedback_vector_)), branch_hint::kNone), done, rt::zeroed!(__Cr_tuple_ae173));
        }
        let feedback_vector = V::<FeedbackVector>::Cast_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            (*this).maybe_feedback_vector_,
        );
        let feedback_element = Self::LoadFeedbackVectorSlot(this, feedback_vector, (*this).slot_id_, 0);
        let previous_feedback = V::<Smi>::Cast_T::<MaybeObject>(feedback_element);
        let combined_feedback = Self::SmiBitwiseOr(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
            previous_feedback,
            Var::<Smi, Assembler_e670>::to_V_Smi_Smi(&raw const (*this).feedback_),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_fe813(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_SmiEqual_ConstOrV_Smi_Tagged_Smi_ConstOrV_Smi_Tagged_Smi_639f2(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV::<Smi, Tagged_Smi>::new_Smi(previous_feedback), ConstOrV::<Smi, Tagged_Smi>::new_Smi(combined_feedback)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Self::StoreFeedbackVectorSlot(
                        this,
                        feedback_vector,
                        (*this).slot_id_,
                        V::<Object>::new_T::<Smi>(combined_feedback),
                        SKIP_WRITE_BARRIER,
                        0,
                    );
                    // TODO(nicohartmann):
                    // ReportFeedbackUpdate(maybe_feedback_vector_, slot_id_,
                    // "UpdateFeedback");
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_34e0f(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_54730(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
    }

    #[inline]
    pub unsafe fn SmiBitwiseOr(this: *mut Self, a: V<Smi>, b: V<Smi>) -> V<Smi> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_BitcastWordPtrToSmi_V_Word64_cabed(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_WordPtrBitwiseOr_ConstOrV_Word64_usize_ConstOrV_Word64_usize_bf798(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::BitcastSmiToWordPtr(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, a)), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::BitcastSmiToWordPtr(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, b))))
    }

    #[inline]
    pub unsafe fn UpdateEmbeddedFeedback(this: *mut Self) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CodeComment_MessageWithSourceLocation_4759_8b060(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, CodeAssembler_MessageWithSourceLocation::new(c"UpdateEmbeddedFeedback".as_ptr(), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_69770.p() })));
        rt::local!(done, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_622b(done, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        // Load old encoded feedback byte from BytecodeArray.
        let old_feedback = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, (*this).bytecode_array_.base, OptionalOpIndex::new_OpIndex((*this).embedded_feedback_offset_.base), LoadOp_Kind::TaggedBase(), MemoryRepresentation::Uint8(), 0, 0));
        // Encode current feedback (Smi bits → type index via encode table).
        let encode_table = V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ExternalConstant_ExternalReference_767bf(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                ExternalReference::binary_operation_feedback_encode_table(),
            ),
        );
        let feedback_word =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_82d7e(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_UntagSmi_V_Smi_7481d(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    Var::<Smi, Assembler_e670>::to_V_Smi_Smi(&raw const (*this).feedback_),
                ),
            );
        let current_index = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, encode_table.base, OptionalOpIndex::new_OpIndex(feedback_word.base), LoadOp_Kind::RawAligned(), MemoryRepresentation::Uint8(), 0, 0));
        // Combine via transition table: table[old << kShift | current].
        let kShift: i32 = 4;
        let transition_table = V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ExternalConstant_ExternalReference_767bf(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                ExternalReference::binary_operation_feedback_transition_table(),
            ),
        );
        let table_index = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b5f07(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_073fe(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(old_feedback), ConstOrV_Word32_u32::new(kShift as u32))), ConstOrV_Word32_u32::new_Word32(current_index));
        let new_feedback = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_67247(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, transition_table.base, OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_82d7e(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, table_index).base), LoadOp_Kind::RawAligned(), MemoryRepresentation::Uint8(), 0, 0));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e4eac(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(old_feedback), ConstOrV_Word32_u32::new_Word32(new_feedback)), branch_hint::kNone), done, rt::zeroed!(__Cr_tuple_ae173));
        // Store updated feedback byte back to BytecodeArray.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_16b22(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, (*this).bytecode_array_.base, OptionalOpIndex::new_OpIndex((*this).embedded_feedback_offset_.base), new_feedback.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::Uint8(), kNoWriteBarrier, 0, 0, false, kTrustedPointerNullTag);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_34e0f(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_54730(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
    }
}

pub type FeedbackCollectorReducer_35d3_FeedbackMode = i32;
pub mod feedback_collector_reducer_35d3_feedback_mode {
    pub const kVectorSlot: i32 = 0;
    pub const kEmbedded: i32 = 1;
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
                let exception =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CatchBlockBegin_5db25(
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
                    );
                FeedbackCollectorReducer_35d3::CombineExceptionFeedback(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                );
                FeedbackCollectorReducer_35d3::UpdateFeedback(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                );
                Self::CallRuntime_ReThrow(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_NoContextConstant_6eeb9(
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
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Unreachable_8ec43(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn IsBigIntInstanceType(this: *mut Self, instance_type: ConstOrV_Word32_u32) -> V<WordWithBits<32>> {
        Self::InstanceTypeEqual(this, instance_type, ConstOrV_Word32_u32::new(instance_types::BIGINT_TYPE as u32))
    }

    #[inline]
    pub unsafe fn IsSmallBigInt(this: *mut Self, value: V<BigInt>) -> V<WordWithBits<32>> {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    #[inline]
    pub unsafe fn InstanceTypeEqual(
        this: *mut Self,
        instance_type: ConstOrV_Word32_u32,
        other_instance_type: ConstOrV_Word32_u32,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, instance_type, other_instance_type)
    }

    #[inline]
    pub unsafe fn ElementOffsetFromIndex(
        this: *mut Self,
        index: ConstOrV_Word64_usize,
        kind: ElementsKind,
        base_size: isize,
    ) -> V<WordWithBits<64>> {
        let element_size_shift = ElementsKindToShiftSize(kind);
        let mut constant_index = Self::TryToIntPtrConstant(this, index);
        if constant_index.__Cr_to_bool_const_b2e93() {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_WordPtrConstant_usize_dd216(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                base_size.wrapping_add(
                    (1i32.wrapping_shl(element_size_shift as u32) as isize)
                        .wrapping_mul(*__Cr_optional_15d95::<isize>::__Cr_op_deref_67575(&raw mut constant_index)),
                ) as usize,
            );
        }
        if element_size_shift == 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0c751(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(base_size as usize), index)
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0c751(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(base_size as usize), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_b5e56(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, index, ConstOrV_Word32_u32::new(element_size_shift as u32))))
        }
    }

    #[inline]
    pub unsafe fn TryToIntPtrConstant(this: *mut Self, index: ConstOrV_Word64_usize) -> __Cr_optional_15d95<isize> {
        if ConstOrV_Word64_usize::turboshaft_is_constant_const_b83e7(&raw const index) {
            return __Cr_optional_15d95::<isize>::__Cr_new_usize_0_usize_ref_389_192f4(
                ConstOrV_Word64_usize::constant_value(&raw const index),
            );
        }
        let mut value: isize = 0;
        if (*this).matcher_.MatchIntegralWordPtrConstant_isize(
            V::<Any>::new_T::<WordWithBits<64>>(ConstOrV_Word64_usize::turboshaft_value_const_1cb81(&raw const index)),
            &raw mut value,
        ) {
            return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(value);
        }
        __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt)
    }

    #[inline]
    pub unsafe fn TaggedToWord32OrBigIntImpl_1(
        this: *mut Self,
        context: V<Context>,
        value: V<Object>,
        is_known_tagged_pointer: StrongAlias<IsKnownTaggedPointerTag, bool>,
        if_number: *mut turboshaft_Label_6dde7<WordWithBits<32>>,
        if_bigint: *mut turboshaft_Label_6dde7<BigInt>,
        if_bigint64: *mut turboshaft_Label_6dde7<BigInt>,
    ) {
        if !*StrongAlias::<IsKnownTaggedPointerTag, bool>::to_bool_ref(&raw const is_known_tagged_pointer) {
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_IsSmi_V_Object_824ce(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, value), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        FeedbackCollectorReducer_35d3::CombineFeedback(
                            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                            BinaryOperationFeedback::kSignedSmall as i32,
                        );
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, if_number, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_UntagSmi_V_Smi_7481d(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(value))));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        rt::local!(value_heap_object, ScopedVar<HeapObject, Assembler_e670>);
        ScopedVar::<HeapObject, Assembler_e670>::ctor_BuiltinsReducer_3ab1_ptr(
            value_heap_object,
            this,
            V::<HeapObject>::Cast_T::<Object>(value),
        );
        let _value_heap_object = rt::guard(value_heap_object);
        {
            rt::local!(parts, tuple_bool_LoopLabel_Label);
            {
                rt::temp!(t_1, __Cr_function_fn_f9fd1);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_While_function_fn_63995(parts, &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, {
                    __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_241e1(t_1.p(), BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda { this_: this });
                    t_1.live()
                });
            }
            let _parts = rt::guard(parts);
            let run_loop_667 = get_0_bool_LoopLabel_Label(parts);
            let loop_header_xx = get_1_bool_LoopLabel_Label(parts);
            let loop_exit_xx = get_2_bool_LoopLabel_Label(parts);
            while *run_loop_667 {
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadMapField_V_Object_SharedFlag_264e4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, Var::<HeapObject, Assembler_e670>::turboshaft_to_V_Object_Object_const_1055_dfc3c(value_heap_object as *const Var<HeapObject, Assembler_e670>), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_IsHeapNumberMap_V_Object_5f5ae(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map)), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            FeedbackCollectorReducer_35d3::CombineFeedback(
                                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                                BinaryOperationFeedback::kNumber as i32,
                            );
                            let value_float64 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_0a424(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<HeapNumber>::Cast(Var::<HeapObject, Assembler_e670>::turboshaft_to_OpIndex_const_02f53(value_heap_object as *const Var<HeapObject, Assembler_e670>)));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, if_number, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_eb51a(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_float64))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadInstanceTypeField_V_Map_c47ce(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, map);
                if 1 == object_conversion::kToNumeric {
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(Self::IsBigIntInstanceType(this, ConstOrV_Word32_u32::new_Word32(instance_type)), branch_hint::kNone), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let value_bigint = V::<BigInt>::Cast(
                                    Var::<HeapObject, Assembler_e670>::turboshaft_to_OpIndex_const_02f53(
                                        value_heap_object as *const Var<HeapObject, Assembler_e670>,
                                    ),
                                );
                                if Is64() && !if_bigint64.is_null() {
                                    {
                                        let mut state = rt::room!(
                                            AssemblerOpInterface_ControlFlowHelper_IfState<
                                                ReducerBase<GraphEmitter_b11c>,
                                            >
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(Self::IsSmallBigInt(this, value_bigint), branch_hint::kNone), &raw mut state) as i32;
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
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<BigInt>(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, if_bigint64, &__Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(value_bigint));
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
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
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<BigInt>(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, if_bigint, &__Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(value_bigint));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                // Not HeapNumber (or BigInt if conversion == kToNumeric).
                if FeedbackCollectorReducer_35d3::HasFeedbackCollector() {
                    // We do not require an Or with earlier feedback here because once we
                    // convert the value to a Numeric, we cannot reach this path. We can
                    // only reach this path on the first pass when the feedback is kNone.
                }
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(Self::InstanceTypeEqual(this, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::ODDBALL_TYPE as u32)), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            FeedbackCollectorReducer_35d3::OverwriteFeedback(
                                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                                BinaryOperationFeedback::kNumberOrOddball as i32,
                            );
                            let oddball_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::LoadField::<
                                Oddball,
                                internal_Union_e13b5<HeapNumber, Oddball>,
                            >(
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
                                V::<Oddball>::Cast(
                                    Var::<HeapObject, Assembler_e670>::turboshaft_to_OpIndex_const_02f53(
                                        value_heap_object as *const Var<HeapObject, Assembler_e670>,
                                    ),
                                ),
                                &AccessBuilderTS::ForHeapNumberOrOddballValue(),
                            );
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, if_number, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_eb51a(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(oddball_value))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                // Not an oddball either -> convert.
                // TODO(nicohartmann): We have to make sure that we store the feedback if
                // any of those calls throws an exception.
                FeedbackCollectorReducer_35d3::OverwriteFeedback(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base,
                    BinaryOperationFeedback::kAny as i32,
                );
                let converted_value = V::<Object>::new_T::<Numeric>(Self::CallBuiltin_NonNumberToNumeric(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base,
                    context,
                    &builtin_NonNumberToNumeric_Arguments {
                        input: V::<JSAnyNotNumber>::Cast(
                            Var::<HeapObject, Assembler_e670>::turboshaft_to_OpIndex_const_02f53(
                                value_heap_object as *const Var<HeapObject, Assembler_e670>,
                            ),
                        ),
                    },
                ));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_9f8c8(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_IsSmi_V_Object_824ce(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, converted_value), branch_hint::kNone), if_number, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_UntagSmi_V_Smi_7481d(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(converted_value))));
                Var::<HeapObject, Assembler_e670>::turboshaft_op_assign_T_906ed(
                    value_heap_object as *mut Var<HeapObject, Assembler_e670>,
                    V::<HeapObject>::Cast_T::<Object>(converted_value),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_387d3(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, loop_header_xx, loop_exit_xx);
                *run_loop_667 = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Unreachable_8ec43(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
        );
    }

    #[inline]
    pub unsafe fn CallRuntime_BigIntUnaryOp(
        this: *mut Self,
        context: V<Context>,
        args: *const runtime_BigIntUnaryOp_Arguments,
    ) -> V<BigInt> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::CallRuntime_BigIntUnaryOp(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
            context,
            args,
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_ReThrow(
        this: *mut Self,
        context: V<Context>,
        args: *const runtime_ReThrow_Arguments,
    ) -> V<Any> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::CallRuntime_ReThrow(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
            context,
            args,
        )
    }

    #[inline]
    pub unsafe fn CallBuiltin_NonNumberToNumeric(
        this: *mut Self,
        context: V<Context>,
        args: *const builtin_NonNumberToNumeric_Arguments,
    ) -> V<Numeric> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::CallBuiltin_NonNumberToNumeric(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
            OptionalV::<LazyFrameState>::Nullopt(),
            context,
            args,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda {
    pub this_: *mut BuiltinsReducer_3ab1,
}

impl BuiltinsReducer_3ab1_TaggedToWord32OrBigIntImpl_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_7f7e0(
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
