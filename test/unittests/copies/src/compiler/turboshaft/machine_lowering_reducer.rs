// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{Is64, SmiValuesAre32Bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_floor::bit_floor_u32;
use crate::lib::__functional::function::__Cr_function_fn_f9fd1;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::tuple::{
    __Cr_get_T_1102_891b9, __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_ConstOrV_Smi_Tagged_Smi,
    tuple_bool_LoopLabel_Label, tuple_c903,
};
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::bit_field::{
    BitField_Display_5_1, BitField_DisposableStackState_0_1, BitField_ElementsKind_2_6_u8, BitField_bool_0_1,
    BitField_bool_0_1_u8, BitField_bool_17_1, BitField_bool_18_1, BitField_bool_1_1_u8, BitField_bool_24_1,
    BitField_bool_30_1, BitField_bool_5_1_u8, BitField_i32_10_10, BitField_u16_19_11, BitField_u32_19_11,
    BitField_u32_6_11, BitField_u32_6_3, BitField_u32_8_24, base_kMask_65ab0, base_kShift_185f4, base_kShift_1b599,
    base_kShift_20d63, base_kShift_55e82, base_kShift_aba77, base_kShift_e82a8, base_kShift_ef6c2, base_kShift_f0bc7,
};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::hashing::{kRapidhashSecret1, kRapidhashSecret2};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_b1995, kUnimplementedCodeMessage};
use crate::src::base::memory::base_ReadUnalignedValue_u8_ptr_48_e18b9;
use crate::src::base::small_vector::{SmallVector_OpIndex_4, base_kInlineSize_b0ac7};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_5c07f, base_Vector_d161b};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::SignatureBuilder_MachineSignature_MachineType;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationType, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType, UnicodeEncoding, allocation_type,
    branch_hint, convert_receiver_mode, create_arguments_type, kAdditiveSafeIntegerFeedbackBitLength, kDoubleSizeLog2,
    kHoleNanInt64, kHoleNanUpper32, kJSArgcReceiverSlots, kMaxInt, kMaxSafeInteger, kMaxSafeIntegerUint64,
    kMinAdditiveSafeIntegerFeedback, kMinInt, kObjectAlignment, kSmiHashMask, kSystemPointerSize,
    kSystemPointerSizeLog2, kTaggedAligned, kTaggedSize, kTaggedSizeLog2, kUndefinedNanUpper32, kWeakHeapObjectMask,
    stub_call_mode, unicode_encoding,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::code_assembler::CodeAssembler_MessageWithSourceLocation;
use crate::src::compiler::common_operator::DeoptimizeParameters;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{
    CheckForMinusZeroMode, check_for_minus_zero_mode, kMinusZeroBits, kMinusZeroHiBits, kMinusZeroLoBits, kTaggedBase,
    kUntaggedBase,
};
use crate::src::compiler::heap_refs::{
    HeapObjectRef, MapRef, NameRef, NativeContextRef, ObjectData, ObjectRef, OptionalRef_ArrowOperatorHelper,
    StringRef, WeakHomomorphicFixedArrayRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_HeapObject, UnparkedScopeIfNeeded};
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::{Operator, op_or};
use crate::src::compiler::simplified_operator::{
    ElementAccess, ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode, check_maps_flag,
    grow_fast_elements_mode,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, ConditionWithHint,
    EmitProjectionReducer_4497, GraphEmitter_5b2e, Label_2f1a, Label_Number, Label_Union_HeapNumber_Undefined,
    Label_Word32_Word32, ReducerBase, ScopedVar, ScopedVar_Float64_4c0c, ScopedVar_Word32_8461, ScopedVar_Word64_a8e5,
    Uninitialized, Var, Var_Float64_a50e, Var_Word32_3e0d, Var_Word64_acbe, kUnknown, turboshaft_Label_12b82,
    turboshaft_Label_6dde7, turboshaft_LoopLabel_9a313, turboshaft_LoopLabel_cdac9,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    builtin_CopyFastSmiOrObjectElements_Arguments, builtin_FindOrderedHashEntry,
    builtin_FindOrderedHashEntry_Arguments, builtin_GrowFastElements, builtin_GrowFastElements_Arguments,
    builtin_LoadIC_Arguments, builtin_LoadSuperIC_Arguments, builtin_NewArgumentsElements,
    builtin_NewArgumentsElements_Arguments, builtin_NumberToString_Arguments, builtin_PlainPrimitiveToNumber_Arguments,
    builtin_SameValueNumbersOnly_Arguments, builtin_SameValue_Arguments, builtin_StringAdd_NoMapCheck_Arguments,
    builtin_StringComparison, builtin_StringComparison_Arguments, builtin_StringEqual_Arguments,
    builtin_StringFastLocaleCompare_Arguments, builtin_StringFromCodePointAt_Arguments,
    builtin_StringIndexOf_Arguments, builtin_StringSubstring_Arguments, builtin_StringToLowerCaseIntl_Arguments,
    builtin_StringToNumber_Arguments, builtin_ToBoolean_Arguments, builtin_ToObject_Arguments,
    builtin_WeakMapLookupHashIndex_Arguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize,
    EagerFrameState, Float, FloatWithBits, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, UntaggedUnion,
    V, V_4d42, V_AnyOrNone, V_Number, V_Union_HeapNumber_Undefined, V_Union_String__Undefined, V_Untagged, Word,
    WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer, MachineLoweringReducer_AllocateBigInt_zero_bitfield,
    MachineLoweringReducer_CreateSubstring_Lambda_2904, MachineLoweringReducer_CreateSubstring_Lambda_2915,
    MachineLoweringReducer_ReduceDoubleArrayMinMax_Lambda, MachineLoweringReducer_ReduceNewArray_Lambda,
    MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3190,
    MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3207,
    MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3223,
    MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3259, MachineLoweringReducer_StringEncoding,
    MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3101,
    MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3105,
    MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3125, machine_lowering_reducer_string_encoding,
};
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOp_Kind, BigIntBinopOp_Kind, BigIntComparisonOp_Kind, BigIntUnaryOp_Kind, ChangeOrDeoptOp_Kind,
    ConstantOp, ConvertJSPrimitiveToUntaggedOp_InputAssumptions, ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
    ConvertOp_Kind, ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp_InputInterpretation, DoubleArrayMinMaxOp_Kind, FindOrderedHashEntryOp_Kind, FloatUnaryOp,
    FloatUnaryOp_Kind, LoadOp_Kind, NewArrayOp_Kind, NumericKind, ObjectIsOp_InputAssumptions, ObjectIsOp_Kind,
    OpEffects, OpMaskT_ConstantOp_9d80, Operation, OperationT, PhiOp, SameValueOp_Mode, StringAtOp_Kind,
    StringComparisonOp_Kind, StringToCaseIntlOp_Kind, TSCallDescriptor, TransitionAndStoreArrayElementOp_Kind,
    TruncateJSPrimitiveToUntaggedOp_InputAssumptions, TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
    WordBinopDeoptOnOverflowOp_Kind, arguments_length_op_kind, big_int_binop_op_kind, big_int_comparison_op_kind,
    change_or_deopt_op_kind, constant_op_kind, convert_js_primitive_to_untagged_op_input_assumptions,
    convert_js_primitive_to_untagged_op_untagged_kind, convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind,
    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind, convert_op_kind,
    convert_untagged_to_js_primitive_op_input_interpretation, convert_untagged_to_js_primitive_op_js_primitive_kind,
    convert_word_to_smi_or_deopt_op_input_interpretation, double_array_min_max_op_kind,
    find_ordered_hash_entry_op_kind, float_unary_op_kind, new_array_op_kind, numeric_kind,
    object_is_op_input_assumptions, object_is_op_kind, opcode_, same_value_op_mode, string_at_op_kind,
    string_comparison_op_kind, string_to_case_intl_op_kind, transition_and_store_array_element_op_kind,
    truncate_js_primitive_to_untagged_op_input_assumptions, truncate_js_primitive_to_untagged_op_untagged_kind,
    turboshaft_mask_dc9b0, word_binop_deopt_on_overflow_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
    op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_Abort_Arguments, runtime_StringCharCodeAt_Arguments, runtime_StringToUpperCaseIntl_Arguments,
    runtime_TransitionElementsKind_Arguments, runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget_Arguments,
    runtime_TryMigrateInstance_Arguments,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_97a1;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kMapWriteBarrier, kNoWriteBarrier};
use crate::src::copies::base::bits::WhichPowerOfTwo_i32;
use crate::src::copies::lib::tuple::{
    get_0_bool_LoopLabel_Label, get_0_bool_V_Object, get_0_bool_V_Word64_1102, get_1_bool_821b,
    get_1_bool_LoopLabel_Label, get_1_bool_V_BigInt, get_1_bool_V_Boolean, get_1_bool_V_Float64, get_1_bool_V_Map_1102,
    get_1_bool_V_Number, get_1_bool_V_Object, get_1_bool_V_Smi, get_1_bool_V_String_, get_1_bool_V_Word32,
    get_1_bool_V_Word32_V_Word32, get_1_bool_V_Word64_1102, get_1_bool_cc72, get_2_bool_LoopLabel_Label,
    get_2_bool_V_Word32_V_Word32,
};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::{BigInt, FreshlyAllocatedBigInt};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::{
    ElementsKind, ElementsKindToShiftSize, FAST_STRING_WRAPPER_ELEMENTS, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS,
    HOLEY_SMI_ELEMENTS, IsRabGsabTypedArrayElementsKind, IsSimpleMapChangeTransition, PACKED_DOUBLE_ELEMENTS,
    SLOW_STRING_WRAPPER_ELEMENTS,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{EphemeronHashTable, HashTable, kEntryKeyIndex};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{HashTableHole, TheHole};
use crate::src::objects::instance_type::{
    kInternalizedTag, kIsNotInternalizedMask, kIsNotStringMask, kNotInternalizedTag, kOneByteStringMapBit,
    kStringEncodingMask, kStringMapEncodingMask, kStringRepresentationMask, kStringTag, kThinStringTag,
    kTwoByteStringMapBit, kTwoByteStringTag, kUniqueMapRangeOfStringType,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashTable, kNotFound};
use crate::src::objects::property_details::{PropertyDetails, Representation, property_kind, property_location};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, InternalizedString, ObjectTraits_SeqOneByteString, SeqOneByteString, SeqTwoByteString,
    SharedStringAccessGuardIfNeeded, SlicedString, String_, String__FlatContent,
};
use crate::src::objects::union::{
    JSAny, JSPrimitive, MaybeObject, Numeric, Union_Smi_HeapNumber_667a, internal_Union_e13b5,
};
use crate::src::roots::roots::root_index;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::test_::unittests::copies::lib::source_location::__Cr_source_location___impl_value_96eac;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_04bb;

impl MachineLoweringReducer<EmitProjectionReducer_4497> {
    #[inline]
    pub unsafe fn turboshaft_ctor_22789(this: *mut Self) {
        EmitProjectionReducer_4497::turboshaft_ctor_c6dc0(this as *mut EmitProjectionReducer_4497);
        (*this).isolate_ =
            PipelineData::isolate(Assembler_GraphVisitor_04bb::data(Self::Asm::<Assembler_GraphVisitor_04bb>(this)));
        (*this).factory_ = if !(*this).isolate_.is_null() {
            Isolate::factory((*this).isolate_)
        } else {
            std::ptr::null_mut::<Factory>()
        };
        (*this).broker_ =
            PipelineData::broker(Assembler_GraphVisitor_04bb::data(Self::Asm::<Assembler_GraphVisitor_04bb>(this)));
        (*this).undetectable_objects_protector_ = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_df7d6(this: *mut Self) {
        EmitProjectionReducer_4497::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer_4497);
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_acc8a(
        this: *mut Self,
        input: V_Untagged,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOp_Kind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V_Untagged {
        match kind {
            change_or_deopt_op_kind::kUint32ToInt32 => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input)), ConstOrV_Word32_u32::new(0)), frame_state, deoptimize_reason::kLostPrecision, feedback);
                return input;
            }
            change_or_deopt_op_kind::kInt64ToInt32 => {
                let i64_input = V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                let i32_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6098d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_input));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_4d91f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(i32_))), ConstOrV_Word64_usize::new_Word64(i64_input)), frame_state, deoptimize_reason::kLostPrecision, feedback);
                return V_Untagged::new_T::<WordWithBits<32>>(i32_);
            }
            change_or_deopt_op_kind::kInt64ToAdditiveSafeInteger => {
                let i64_input = V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - kMinAdditiveSafeIntegerFeedback) >> 51 == 0.
                let check_is_zero = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64ShiftRightArithmetic_ConstOrV_Word64_usize_ConstOrV_Word32_u32_05fb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Sub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_2dcbc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_input), ConstOrV_Word64_usize::new(kMinAdditiveSafeIntegerFeedback as usize))), ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackBitLength as u32))), ConstOrV_Word64_usize::new(0));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check_is_zero, frame_state, deoptimize_reason::kNotAdditiveSafeInteger, feedback);
                return V_Untagged::new_T::<WordWithBits<64>>(i64_input);
            }
            change_or_deopt_op_kind::kUint64ToInt32 => {
                let i64_input = V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c2c55(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_input), ConstOrV_Word64_usize::new(kMaxInt as usize)), frame_state, deoptimize_reason::kLostPrecision, feedback);
                return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6098d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_input)));
            }
            change_or_deopt_op_kind::kUint64ToInt64 => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c2c55(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input)), ConstOrV_Word64_usize::new(isize::MAX as usize)), frame_state, deoptimize_reason::kLostPrecision, feedback);
                return input;
            }
            change_or_deopt_op_kind::kFloat64ToInt32 => {
                let f64_input = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                let i32_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_822db(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(i32_))), ConstOrV_Float64_f64::new_Float64(f64_input)), frame_state, deoptimize_reason::kLostPrecisionOrNaN, feedback);
                if minus_zero_mode == check_for_minus_zero_mode::kCheckForMinusZero {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(i32_), ConstOrV_Word32_u32::new(0)), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input))), ConstOrV_Word32_u32::new(0));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check_negative, frame_state, deoptimize_reason::kMinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                return V_Untagged::new_T::<WordWithBits<32>>(i32_);
            }
            change_or_deopt_op_kind::kFloat64ToUint32 => {
                let f64_input = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                let ui32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateFloat64ToUint32OverflowUndefined_ConstOrV_Float64_f64_370e7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_bdbdf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(ui32))), ConstOrV_Float64_f64::new_Float64(f64_input)), frame_state, deoptimize_reason::kLostPrecisionOrNaN, feedback);
                if minus_zero_mode == check_for_minus_zero_mode::kCheckForMinusZero {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(ui32), ConstOrV_Word32_u32::new(0)), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input))), ConstOrV_Word32_u32::new(0));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check_negative, frame_state, deoptimize_reason::kMinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                return V_Untagged::new_T::<WordWithBits<32>>(ui32);
            }
            change_or_deopt_op_kind::kFloat64ToAdditiveSafeInteger => {
                let f64_input = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                let i64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateFloat64ToInt64OverflowToMin_ConstOrV_Float64_f64_4888e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_59965(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_))), ConstOrV_Float64_f64::new_Float64(f64_input)), frame_state, deoptimize_reason::kLostPrecisionOrNaN, feedback);
                if minus_zero_mode == check_for_minus_zero_mode::kCheckForMinusZero {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_), ConstOrV_Word64_usize::new(0)), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input))), ConstOrV_Word32_u32::new(0));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check_negative, frame_state, deoptimize_reason::kMinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - kMinAdditiveSafeIntegerFeedback) >> 51 == 0.
                let check_is_zero = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64ShiftRightArithmetic_ConstOrV_Word64_usize_ConstOrV_Word32_u32_05fb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Sub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_2dcbc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_), ConstOrV_Word64_usize::new(kMinAdditiveSafeIntegerFeedback as usize))), ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackBitLength as u32))), ConstOrV_Word64_usize::new(0));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check_is_zero, frame_state, deoptimize_reason::kNotAdditiveSafeInteger, feedback);
                return V_Untagged::new_T::<WordWithBits<64>>(i64_);
            }
            change_or_deopt_op_kind::kFloat64ToInt64 => {
                let f64_input = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                let i64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateFloat64ToInt64OverflowToMin_ConstOrV_Float64_f64_4888e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_59965(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_))), ConstOrV_Float64_f64::new_Float64(f64_input)), frame_state, deoptimize_reason::kLostPrecisionOrNaN, feedback);
                if minus_zero_mode == check_for_minus_zero_mode::kCheckForMinusZero {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_), ConstOrV_Word64_usize::new(0)), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input))), ConstOrV_Word32_u32::new(0));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check_negative, frame_state, deoptimize_reason::kMinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                return V_Untagged::new_T::<WordWithBits<64>>(i64_);
            }
            change_or_deopt_op_kind::kFloat64ToUint64 => {
                let f64_input = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                let ui64 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateFloat64ToUint64OverflowToMin_ConstOrV_Float64_f64_873b9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint64ToFloat64_ConstOrV_Word64_usize_ebe2c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(ui64))), ConstOrV_Float64_f64::new_Float64(f64_input)), frame_state, deoptimize_reason::kLostPrecisionOrNaN, feedback);
                if minus_zero_mode == check_for_minus_zero_mode::kCheckForMinusZero {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(ui64), ConstOrV_Word64_usize::new(0)), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input))), ConstOrV_Word32_u32::new(0));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check_negative, frame_state, deoptimize_reason::kMinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                return V_Untagged::new_T::<WordWithBits<64>>(ui64);
            }
            change_or_deopt_op_kind::kInt32ToUint64 => {
                let v32 = V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32), ConstOrV_Word32_u32::new(0)), frame_state, deoptimize_reason::kOutOfBounds, feedback);
                return V_Untagged::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_29b7a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32)));
            }
            change_or_deopt_op_kind::kInt64ToUint64 => {
                let v64 = V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_1565b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(v64), ConstOrV_Word64_usize::new(0)), frame_state, deoptimize_reason::kOutOfBounds, feedback);
                return V_Untagged::new_T::<WordWithBits<64>>(v64);
            }
            change_or_deopt_op_kind::kFloat64NotHole => {
                let f64_input = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                // First check whether {value} is a NaN at all...
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input), ConstOrV_Float64_f64::new_Float64(f64_input)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // ...and only if {value} is a NaN, perform the expensive bit
                            // check. See http://crbug.com/v8/8264 for details.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input))), ConstOrV_Word32_u32::new(kHoleNanUpper32)), frame_state, deoptimize_reason::kHole, feedback);
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_input))), ConstOrV_Word32_u32::new(kUndefinedNanUpper32)), frame_state, deoptimize_reason::kHole, feedback);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return input;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_fa427(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Block cloning only works for branches, but not for `DeoptimizeIf`. On the
            // other hand, explicit control flow makes the overall pipeline and
            // especially the register allocator slower. So we only switch a
            // `DeoptiomizeIf` to a branch if it has a phi input, which indicates that
            // block cloning could be helpful.
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                Assembler_GraphVisitor_04bb::Get(Self::Asm::<Assembler_GraphVisitor_04bb>(this), condition.base),
            ) {
                if negated {
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(condition, branch_hint::kTrue), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Deoptimize_V_EagerFrameState_DeoptimizeParameters_ptr_30e01(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, frame_state, parameters);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                } else {
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(condition, branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Deoptimize_V_EagerFrameState_DeoptimizeParameters_ptr_30e01(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, frame_state, parameters);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                return V::<None_>::Invalid();
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_97a1::ReduceDeoptimizeIf_V_Word32_cd8c(
            this as *mut UniformReducerAdapter_97a1,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceObjectIs_V_Object_Kind_InputAssumptions_9fb25(
        this: *mut Self,
        input: V<Object>,
        kind: ObjectIsOp_Kind,
        input_assumptions: ObjectIsOp_InputAssumptions,
    ) -> V<WordWithBits<32>> {
        match kind {
            object_is_op_kind::kBigInt | object_is_op_kind::kBigInt64 => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done = rt::guard(done);
                if input_assumptions != object_is_op_input_assumptions::kBigInt {
                    if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                        // Check for Smi.
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                    }
                    // Check for BigInt.
                    let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                    let is_bigint_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_bigint_map_37d76((*this).factory_ as *mut FactoryBase<Factory>))));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(is_bigint_map, branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                }
                if kind == object_is_op_kind::kBigInt {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                } else {
                    // We have to perform check for BigInt64 range.
                    let bitfield = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, &AccessBuilder::ForBigIntBitfield());
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                    // Length must be 1.
                    let length_field = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(base_kMask_65ab0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length_field), ConstOrV_Word32_u32::new(1 << base_kShift_20d63)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                    // Check if it fits in 64 bit signed int.
                    let lsd = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, &AccessBuilder::ForBigIntLeastSignificantDigit64());
                    let magnitude_check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c2c55(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(lsd), ConstOrV_Word64_usize::new(isize::MAX as usize));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(magnitude_check, branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                    // The BigInt probably doesn't fit into signed int64. The only
                    // exception is int64_t::min. We check for this.
                    let sign = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(BitField_bool_0_1::base_kMask_7f9bd));
                    let sign_check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(sign), ConstOrV_Word32_u32::new(BitField_bool_0_1::base_kMask_7f9bd));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(sign_check, branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                    let min_check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(lsd), ConstOrV_Word64_usize::new(isize::MIN as usize));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(min_check, branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                }
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts);
                return *result;
            }
            object_is_op_kind::kUndetectable
            | object_is_op_kind::kCallable
            | object_is_op_kind::kConstructor
            | object_is_op_kind::kDetectableCallable
            | object_is_op_kind::kNonCallable
            | object_is_op_kind::kReceiver
            | object_is_op_kind::kReceiverOrNullOrUndefined => {
                if kind == object_is_op_kind::kUndetectable {
                    if Self::DependOnNoUndetectableObjectsProtector(this) {
                        let is_undefined = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(input), V::<MaybeObject>::new_T::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Undefined>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_value_cd139((*this).factory_ as *mut FactoryBase<Factory>))));
                        let is_null = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(input), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Null>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_null_value_df4cf((*this).factory_ as *mut FactoryBase<Factory>))));
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_55b8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(is_undefined), ConstOrV_Word32_u32::new_Word32(is_null));
                    }
                }
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_2 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                }
                // Fast check for NullOrUndefined before loading the map, if helpful.
                if kind == object_is_op_kind::kReceiverOrNullOrUndefined {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_40ec0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapObject>::Cast_T::<Object>(input))))), ConstOrV_Word32_u32::new(crate::static_roots::NullValue)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                }
                // Load bitfield from map.
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                let bitfield = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map), &AccessBuilder::ForMapBitField());
                let mut check = V::<WordWithBits<32>>::new();
                match kind {
                    object_is_op_kind::kCallable => {
                        check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(BitField_bool_0_1_u8::base_kMask_b9260 as u32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(BitField_bool_0_1_u8::base_kMask_b9260 as u32))));
                    }
                    object_is_op_kind::kConstructor => {
                        check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(BitField_bool_5_1_u8::base_kMask_a00a7 as u32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(BitField_bool_5_1_u8::base_kMask_a00a7 as u32))));
                    }
                    object_is_op_kind::kDetectableCallable => {
                        check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(BitField_bool_0_1_u8::base_kMask_b9260 as u32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(BitField_bool_0_1_u8::base_kMask_b9260 as u32 | BitField_bool_1_1_u8::base_kMask_66d35 as u32))));
                    }
                    object_is_op_kind::kNonCallable | object_is_op_kind::kReceiver => {
                        if kind == object_is_op_kind::kNonCallable {
                            check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(0), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(BitField_bool_0_1_u8::base_kMask_b9260 as u32))));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(check, branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                        }
                        check = Self::turboshaft_JSAnyIsNotPrimitiveHeapObject_V_Object_V_Map_68674(this, input, map);
                    }
                    object_is_op_kind::kReceiverOrNullOrUndefined => {
                        // Null and Undefined have already been checked before loading the
                        // map.
                        check = Self::turboshaft_JSAnyIsNotPrimitiveHeapObject_V_Object_V_Map_68674(this, input, map);
                    }
                    object_is_op_kind::kUndetectable => {
                        check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(BitField_bool_1_1_u8::base_kMask_66d35 as u32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(BitField_bool_1_1_u8::base_kMask_66d35 as u32))));
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(check));
                let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_2);
                return *result;
            }
            object_is_op_kind::kSmi => {
                // If we statically know that this is a heap object, it cannot be a Smi.
                if !Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    );
                }
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    input,
                );
            }
            object_is_op_kind::kNumber => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_3 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                }
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>))))));
                let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_3);
                return *result;
            }
            object_is_op_kind::kNumberOrUndefined => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_4 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                }
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_map_84ac3((*this).factory_ as *mut FactoryBase<Factory>))))));
                let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_4);
                return *result;
            }
            object_is_op_kind::kNumberFitsInt32 => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_5 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                }
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Is_V_Float64_NumericKind_d1698(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<Object>(input)), numeric_kind::kInt32)));
                let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_5);
                return *result;
            }
            object_is_op_kind::kNumberOrBigInt => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_6 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                }
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_bigint_map_37d76((*this).factory_ as *mut FactoryBase<Factory>))))));
                let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_6);
                return *result;
            }
            object_is_op_kind::kStringOrOddball => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_7 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                }
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, map);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::ODDBALL_TYPE as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsStringMap_V_HeapObject_c3158(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Map>(map))));
                let mut parts_7 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_7);
                return *result;
            }
            object_is_op_kind::kString => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_8 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                }
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsStringMap_V_HeapObject_c3158(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Map>(map))));
                let mut parts_8 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_8);
                return *result;
            }
            object_is_op_kind::kSymbol => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_9 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                }
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_40ec0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Map>(map))))), ConstOrV_Word32_u32::new(crate::static_roots::SymbolMap))));
                let mut parts_9 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_9);
                return *result;
            }
            object_is_op_kind::kArrayBufferView => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_10 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                }
                // Load instance type from map.
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, map);
                let mut check: V<WordWithBits<32>> = match kind {
                    object_is_op_kind::kArrayBufferView => AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_937c0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as u32))), ConstOrV_Word32_u32::new((instance_types::LAST_JS_ARRAY_BUFFER_VIEW_TYPE as i32 - instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as i32 + 1) as u32)),
                    _ => rt::fatal!(V8_Fatal, c"unreachable code"),
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(check));
                let mut parts_10 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_10);
                return *result;
            }
            object_is_op_kind::kInternalizedString => {
                // Load instance type from map.
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, map);
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(kIsNotStringMask | kIsNotInternalizedMask))), ConstOrV_Word32_u32::new(kInternalizedTag));
            }
            object_is_op_kind::kStringOrStringWrapper => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_11 = rt::guard(done);
                // Check for Smi if necessary.
                if Self::NeedsHeapObjectCheck(this, input_assumptions) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                }
                // Load instance type from map.
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, map);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_937c0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::JS_PRIMITIVE_WRAPPER_TYPE as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                let bitfield2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map), &AccessBuilder::ForMapBitField2());
                let elements_kind = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield2), ConstOrV_Word32_u32::new(BitField_ElementsKind_2_6_u8::base_kMask_02778 as u32));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(((FAST_STRING_WRAPPER_ELEMENTS as i32) << base_kShift_e82a8) as u32), ConstOrV_Word32_u32::new_Word32(elements_kind)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                let mut check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(((SLOW_STRING_WRAPPER_ELEMENTS as i32) << base_kShift_e82a8) as u32), ConstOrV_Word32_u32::new_Word32(elements_kind));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(check));
                let mut parts_11 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_11);
                return *result;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatIs_V_Float_NumericKind_FloatRepresentation_97f26(
        this: *mut Self,
        value: V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<WordWithBits<32>> {
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
            match kind {
                numeric_kind::kFinite => {
                    let value_f32 = V::<FloatWithBits<32>>::Cast_T::<Float>(value);
                    let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float32Sub_ConstOrV_Float32_f32_ConstOrV_Float32_f32_30743(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float32_f32::new_Float32(value_f32), ConstOrV_Float32_f32::new_Float32(value_f32));
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float32Equal_ConstOrV_Float32_f32_ConstOrV_Float32_f32_64814(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float32_f32::new_Float32(diff), ConstOrV_Float32_f32::new_Float32(diff));
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        let value_f64 = V::<FloatWithBits<64>>::Cast_T::<Float>(value);
        match kind {
            numeric_kind::kFloat64Hole => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done = rt::guard(done);
                // First check whether {value} is a NaN at all...
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64))), ConstOrV_Word32_u32::new(kHoleNanUpper32))));
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts);
                return *result;
            }
            numeric_kind::kFloat64Undefined => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_2 = rt::guard(done);
                // First check whether {value} is a NaN at all...
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64))), ConstOrV_Word32_u32::new(kUndefinedNanUpper32))));
                let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_2);
                return *result;
            }
            numeric_kind::kFloat64UndefinedOrHole => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_3 = rt::guard(done);
                // First check whether {value} is a NaN at all...
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(hi), ConstOrV_Word32_u32::new(kUndefinedNanUpper32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(hi), ConstOrV_Word32_u32::new(kHoleNanUpper32))));
                let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_3);
                return *result;
            }
            numeric_kind::kFinite => {
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(diff), ConstOrV_Float64_f64::new_Float64(diff));
            }
            numeric_kind::kInteger => {
                let trunc = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64RoundToZero_ConstOrV_Float64_f64_a54ab(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(trunc));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(diff), ConstOrV_Float64_f64::new(0.0));
            }
            numeric_kind::kSafeInteger => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_4 = rt::guard(done);
                let trunc = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64RoundToZero_ConstOrV_Float64_f64_a54ab(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(trunc));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(diff), ConstOrV_Float64_f64::new(0.0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                let in_range = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_c611c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Abs_ConstOrV_Float64_f64_5396f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(trunc))), ConstOrV_Float64_f64::new(kMaxSafeInteger));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(in_range));
                let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_4);
                return *result;
            }
            numeric_kind::kInt32 => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_5 = rt::guard(done);
                let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_822db(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Checking -0.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64))), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_5);
                return *result;
            }
            numeric_kind::kSmi => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_6 = rt::guard(done);
                let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_822db(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Checking -0.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64))), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bf423(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32), ConstOrV_Word32_u32::new_Word32(v32));
                let overflow =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<
                        WordWithBits<32>,
                        1,
                    >(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        add,
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(overflow, branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_6);
                return *result;
            }
            numeric_kind::kMinusZero => {
                if Is64() {
                    let value64 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastFloat64ToWord64_ConstOrV_Float64_f64_e0ca7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(value64), ConstOrV_Word64_usize::new(kMinusZeroBits as usize));
                } else {
                    rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                    turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                        done,
                        this,
                        kUnknown,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let _done_7 = rt::guard(done);
                    let value_lo = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractLowWord32_ConstOrV_Float64_f64_e74c8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value_lo), ConstOrV_Word32_u32::new(kMinusZeroLoBits as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                    let value_hi = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value_hi), ConstOrV_Word32_u32::new(kMinusZeroHiBits as u32))));
                    let mut parts_7 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let result = get_1_bool_V_Word32(&raw mut parts_7);
                    return *result;
                }
            }
            numeric_kind::kNaN => {
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(diff), ConstOrV_Word32_u32::new(0));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceObjectIsNumericValue_V_Object_NumericKind_FloatRepresentation_da1d4(
        this: *mut Self,
        input: V<Object>,
        kind: NumericKind,
        input_rep: FloatRepresentation,
    ) -> V<WordWithBits<32>> {
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        match kind {
            numeric_kind::kFinite
            | numeric_kind::kInteger
            | numeric_kind::kSafeInteger
            | numeric_kind::kInt32
            | numeric_kind::kSmi => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
            }
            numeric_kind::kMinusZero | numeric_kind::kNaN => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
            }
            numeric_kind::kFloat64Hole | numeric_kind::kFloat64Undefined | numeric_kind::kFloat64UndefinedOrHole => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                input,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
        let value =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<HeapNumber>::Cast_T::<Object>(input),
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Is_V_Float64_NumericKind_d1698(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, value, kind)));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvert_V_Object_Kind_Kind_274d0(
        this: *mut Self,
        input: V<Object>,
        from: ConvertOp_Kind,
        to: ConvertOp_Kind,
    ) -> V<Object> {
        match to {
            convert_op_kind::kNumber => if from == convert_op_kind::kPlainPrimitive { V::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_PlainPrimitiveToNumber_Arguments_ref_3881_aa5da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_PlainPrimitiveToNumber_Arguments { input: V::<Union_Smi_HeapNumber_667a>::Cast_T::<Object>(input) })) } else { V::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_StringToNumber_Arguments_ref_3881_da865(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_StringToNumber_Arguments { input: V::<String_>::Cast_T::<Object>(input) })) }
            convert_op_kind::kBoolean => V::<Object>::new_T::<Boolean>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_ToBoolean_Arguments_ref_3881_01c2c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_ToBoolean_Arguments { input })),
            convert_op_kind::kString => V::<Object>::new_T::<String_>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_NumberToString_Arguments_ref_3881_48fcb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_NumberToString_Arguments { input: V_Number::Cast_T::<Object>(input) })),
            convert_op_kind::kSmi => {
                rt::local!(done, turboshaft_Label_6dde7<Smi>);
                turboshaft_Label_6dde7::<Smi>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                let _done = rt::guard(done);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Smi_ConditionWithHint_Label_Smi_ref_tuple_ConstOrV__e3d17(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kTrue), done, &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_ref(V::<Smi>::Cast_T::<Object>(input)));
                let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<FloatWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, &AccessBuilder::ForHeapNumberOrOddballValue());
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Smi_Label_Smi_ref_tuple_ConstOrV_Smi_Tagged_Smi_ref_37765(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ReversibleFloat64ToInt32_ConstOrV_Float64_f64_3d6a0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value))))));
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Smi_Label_Smi_ref_SourceLocation_5684_6aa20(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Smi(&raw mut parts);
                V::<Object>::new_T::<Smi>(*result)
            }
            convert_op_kind::kHeapObject => {
                rt::local!(result, ScopedVar<HeapObject, Assembler_GraphVisitor_04bb>);
                ScopedVar::<HeapObject, Assembler_GraphVisitor_04bb>::ctor_MachineLoweringReducer_636c_ptr_V_HeapObject(result, this, V::<HeapObject>::Cast_T::<Object>(input));
                let _result = rt::guard(result);
                {
                    let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input), branch_hint::kFalse), &raw mut state) as i32;
                            bound
                        } != 0 {
                            Var::<HeapObject, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(result as *mut Var<HeapObject, Assembler_GraphVisitor_04bb>, V::<HeapObject>::new_T::<HeapNumber>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ConvertInt32ToHeapNumber_V_Word32_07a31(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(input)))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                Var::<HeapObject, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_const_1055_6e6a1(result as *const Var<HeapObject, Assembler_GraphVisitor_04bb>)
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_50517(
        this: *mut Self,
        input: V_Untagged,
        kind: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<JSPrimitive> {
        match kind {
            convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt => {
                let input_w64 = V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                rt::local!(done, turboshaft_Label_6dde7<BigInt>);
                turboshaft_Label_6dde7::<BigInt>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done = rt::guard(done);
                // BigInts with value 0 must be of size 0 (canonical form).
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<BigInt>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(Self::turboshaft_AllocateBigInt_V_Word32_V_Word64_87e02(this, V::<WordWithBits<32>>::Invalid(), V::<WordWithBits<64>>::Invalid())));
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kSigned {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_55b8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(BitField_u32_8_24::base_encode_u32_83011::<{ BitField_u32_8_24::base_kMax_8e25a }, { base_kShift_20d63 }>(1)), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6098d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64ShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_9e50f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word32_u32::new((63 - base_kShift_185f4) as u32))))));
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64ShiftRightArithmetic_ConstOrV_Word64_usize_ConstOrV_Word32_u32_05fb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word32_u32::new(63));
                    let absolute_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Sub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_2dcbc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64BitwiseXor_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ba49f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word64_usize::new_Word64(sign_mask))), ConstOrV_Word64_usize::new_Word64(sign_mask));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<BigInt>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(Self::turboshaft_AllocateBigInt_V_Word32_V_Word64_87e02(this, bitfield, absolute_value)));
                } else {
                    let bitfield: u32 = 256;
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<BigInt>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(Self::turboshaft_AllocateBigInt_V_Word32_V_Word64_87e02(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_u32_e71d5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, bitfield), input_w64)));
                }
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_BigInt_Label_BigInt_ref_SourceLocation_5684_0a563(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_BigInt(&raw mut parts);
                return V::<JSPrimitive>::new_T::<BigInt>(*result);
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber => {
                if op_eq_MaybeRegisterRepresentation(input_rep.base, RegisterRepresentation::Word32().base) {
                    let input_w32 = V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                    if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kSigned {
                        if SmiValuesAre32Bits() {
                            return V::<JSPrimitive>::new_T::<Smi>(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_5b2e>,
                            >::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                    .base_GraphVisitor_24f2
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(input_w32),
                            ));
                        }
                        rt::local!(done, Label_Number);
                        Label_Number::ctor_MachineLoweringReducer_636c_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_2 = rt::guard(done);
                        rt::local!(overflow, turboshaft_Label_12b82);
                        turboshaft_Label_12b82::ctor_172b(overflow, this, kUnknown, SourceLocation::CurrentIfDebug());
                        let _overflow = rt::guard(overflow);
                        Self::turboshaft_TagSmiOrOverflow_V_Word32_Label_ptr_Label_Number_ptr_a5c1c(
                            this, input_w32, overflow, done,
                        );
                        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, overflow, SourceLocation::CurrentIfDebug());
                        let is_bound_979 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_2);
                        if *is_bound_979 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_3568a(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32)))));
                        }
                        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_20a3d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Number(&raw mut parts_3);
                        return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                    } else {
                        let _cmp = base_CmpEQImpl_T_T_424_b1995(
                            input_interpretation,
                            convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::local!(done, Label_Number);
                        Label_Number::ctor_MachineLoweringReducer_636c_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_3 = rt::guard(done);
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32), ConstOrV_Word32_u32::new(Smi::kMaxValue as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32))));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_3568a(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_bdbdf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32)))));
                        let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_20a3d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Number(&raw mut parts_4);
                        return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                    }
                } else if op_eq_MaybeRegisterRepresentation(input_rep.base, RegisterRepresentation::Word64().base) {
                    let input_w64 = V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                    if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kSigned {
                        rt::local!(done, Label_Number);
                        Label_Number::ctor_MachineLoweringReducer_636c_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_4 = rt::guard(done);
                        rt::local!(outside_smi_range, turboshaft_Label_12b82);
                        turboshaft_Label_12b82::ctor_172b(
                            outside_smi_range,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _outside_smi_range = rt::guard(outside_smi_range);
                        let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6098d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64));
                        let v64 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_4d91f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_117d8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(v64), ConstOrV_Word64_usize::new_Word64(input_w64)), branch_hint::kNone), outside_smi_range, rt::zeroed!(__Cr_tuple_ae173));
                        Self::turboshaft_TagSmiOrOverflow_V_Word32_Label_ptr_Label_Number_ptr_a5c1c(
                            this,
                            v32,
                            outside_smi_range,
                            done,
                        );
                        let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, outside_smi_range, SourceLocation::CurrentIfDebug());
                        let is_bound_1016 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_5);
                        if *is_bound_1016 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_3568a(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_59965(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64)))));
                        }
                        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_20a3d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Number(&raw mut parts_6);
                        return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                    } else {
                        let _cmp = base_CmpEQImpl_T_T_424_b1995(
                            input_interpretation,
                            convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::local!(done, Label_Number);
                        Label_Number::ctor_MachineLoweringReducer_636c_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_5 = rt::guard(done);
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c2c55(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word64_usize::new(Smi::kMaxValue as usize)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6098d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64))))));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_3568a(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_59965(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64)))));
                        let mut parts_7 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_20a3d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Number(&raw mut parts_7);
                        return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                    }
                } else {
                    let input_f64 = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                    rt::local!(done, Label_Number);
                    Label_Number::ctor_MachineLoweringReducer_636c_ptr(
                        done,
                        this,
                        kUnknown,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let _done_6 = rt::guard(done);
                    rt::local!(outside_smi_range, turboshaft_Label_12b82);
                    turboshaft_Label_12b82::ctor_172b(
                        outside_smi_range,
                        this,
                        kUnknown,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let _outside_smi_range_2 = rt::guard(outside_smi_range);
                    let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_822db(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_117d8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32)))), branch_hint::kNone), outside_smi_range, rt::zeroed!(__Cr_tuple_ae173));
                    if minus_zero_mode == check_for_minus_zero_mode::kCheckForMinusZero {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64))), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), outside_smi_range, rt::zeroed!(__Cr_tuple_ae173));
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                    Self::turboshaft_TagSmiOrOverflow_V_Word32_Label_ptr_Label_Number_ptr_a5c1c(
                        this,
                        v32,
                        outside_smi_range,
                        done,
                    );
                    let mut parts_8 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, outside_smi_range, SourceLocation::CurrentIfDebug());
                    let is_bound_1062 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_8);
                    if *is_bound_1062 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_3568a(this, input_f64)));
                    }
                    let mut parts_9 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_20a3d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let result = get_1_bool_V_Number(&raw mut parts_9);
                    return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                }
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber => {
                let f64_input: V<FloatWithBits<64>> = if op_eq_MaybeRegisterRepresentation(
                    input_rep.base,
                    RegisterRepresentation::Word32().base,
                ) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input)))
                } else {
                    V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input)
                };
                return V::<JSPrimitive>::new_T::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_3568a(
                    this, f64_input,
                ));
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined => {
                let input_f64 = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                rt::local!(done, Label_Union_HeapNumber_Undefined);
                Label_Union_HeapNumber_Undefined::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_7 = rt::guard(done);
                rt::local!(allocate_heap_number, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_172b(
                    allocate_heap_number,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _allocate_heap_number = rt::guard(allocate_heap_number);
                // First check whether {input} is a NaN at all...
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64IsNaN_V_Float64_7e083(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input_f64), branch_hint::kFalse), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // ...and only if {input} is a NaN, perform the expensive signaling
                            // NaN bit check. See http://crbug.com/v8/8264 for details.
                            let mut need_hole_check = false;
                            let mut need_undefined_check = false;
                            match input_interpretation {
                                convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrHole => {
                                    need_hole_check = true;
                                }
                                convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefinedOrHole
                                | convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefined => {
                                    if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefinedOrHole {
                                        need_hole_check = true;
                                    }
                                    need_undefined_check = true;
                                }
                                _ => {
                                    rt::fatal!(V8_Fatal, c"unreachable code");
                                }
                            }
                            let mut high_word = OptionalV::<WordWithBits<32>>::new();
                            if need_hole_check {
                                high_word = OptionalV::<WordWithBits<32>>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64)));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<internal_Union_e13b5<HeapNumber, Undefined>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(high_word.value()), ConstOrV_Word32_u32::new(kHoleNanUpper32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V_Union_HeapNumber_Undefined>::__Cr_new_T_617_128eb::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Undefined>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_value_cd139((*this).factory_ as *mut FactoryBase<Factory>))));
                            }
                            if need_undefined_check {
                                if !high_word.base.has_value() {
                                    high_word = OptionalV::<WordWithBits<32>>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64)));
                                }
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<internal_Union_e13b5<HeapNumber, Undefined>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(high_word.value()), ConstOrV_Word32_u32::new(kUndefinedNanUpper32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V_Union_HeapNumber_Undefined>::__Cr_new_T_617_128eb::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Undefined>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_value_cd139((*this).factory_ as *mut FactoryBase<Factory>))));
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<internal_Union_e13b5<HeapNumber, Undefined>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Union_HeapNumber_Undefined>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_3568a(this, input_f64)));
                let mut parts_10 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Union_HeapNumber_Undefined_Label_Union_HeapNumber_Undefined_ref_SourceLoca_92ce5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_821b(&raw mut parts_10);
                return V::<JSPrimitive>::new_T::<internal_Union_e13b5<HeapNumber, Undefined>>(*result);
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi => {
                return V::<JSPrimitive>::new_T::<Smi>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(
                            input,
                        )),
                    ),
                );
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean => {
                rt::local!(done, turboshaft_Label_6dde7<Boolean>);
                turboshaft_Label_6dde7::<Boolean>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_8 = rt::guard(done);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<True>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<True>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_true_value_175bd((*this).factory_ as *mut FactoryBase<Factory>))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<False>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<False>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_false_value_4ebcb((*this).factory_ as *mut FactoryBase<Factory>))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_11 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Boolean_Label_Boolean_ref_SourceLocation_5684_85839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Boolean(&raw mut parts_11);
                return V::<JSPrimitive>::new_T::<Boolean>(*result);
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kString => {
                let input_w32 = V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                match input_interpretation {
                    convert_untagged_to_js_primitive_op_input_interpretation::kCharCode => return V::<JSPrimitive>::new_T::<String_>(Self::turboshaft_StringFromSingleCharCode_V_Word32_414e6(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32), ConstOrV_Word32_u32::new(0xFFFF)))),
                    convert_untagged_to_js_primitive_op_input_interpretation::kCodePoint => return V::<JSPrimitive>::new_T::<String_>(Self::turboshaft_StringFromSingleCodePoint_V_Word32_UnicodeEncoding_88869(this, input_w32, unicode_encoding::UTF32)),
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvertWordToSmiOrDeopt_V_Untagged_V_EagerFrameState_RegisterRepresenta_9efbd(
        this: *mut Self,
        input: V_Untagged,
        frame_state: V<EagerFrameState>,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertWordToSmiOrDeoptOp_InputInterpretation,
        feedback: *const FeedbackSource,
    ) -> V<JSPrimitive> {
        if op_eq_MaybeRegisterRepresentation(input_rep.base, RegisterRepresentation::Word32().base) {
            let input_w32 = V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
            if input_interpretation == convert_word_to_smi_or_deopt_op_input_interpretation::kSigned {
                let test = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bf423(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32), ConstOrV_Word32_u32::new_Word32(input_w32));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<WordWithBits<32>, 1>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, test), frame_state, deoptimize_reason::kLostPrecision, feedback);
                V::<JSPrimitive>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastWord32ToSmi_V_Word32_a1c6f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<WordWithBits<32>, 0>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, test)))
            } else {
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32), ConstOrV_Word32_u32::new(Smi::kMaxValue as u32));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check, frame_state, deoptimize_reason::kLostPrecision, feedback);
                V::<JSPrimitive>::new_T::<Smi>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(input_w32),
                    ),
                )
            }
        } else {
            let input_w64 = V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
            if input_interpretation == convert_word_to_smi_or_deopt_op_input_interpretation::kSigned {
                let i32_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6098d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_4d91f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(i32_))), ConstOrV_Word64_usize::new_Word64(input_w64));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check, frame_state, deoptimize_reason::kLostPrecision, feedback);
                let test = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bf423(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(i32_), ConstOrV_Word32_u32::new_Word32(i32_));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<WordWithBits<32>, 1>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, test), frame_state, deoptimize_reason::kLostPrecision, feedback);
                V::<JSPrimitive>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastWord32ToSmi_V_Word32_a1c6f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<WordWithBits<32>, 0>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, test)))
            } else {
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c2c55(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word64_usize::new(Smi::kMaxValue as usize));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check, frame_state, deoptimize_reason::kLostPrecision, feedback);
                V::<JSPrimitive>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6098d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64)))))
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_bdab5(
        this: *mut Self,
        object: V<JSPrimitive>,
        kind: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        input_assumptions: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> V_Untagged {
        match kind {
            convert_js_primitive_to_untagged_op_untagged_kind::kInt32 => {
                if input_assumptions == convert_js_primitive_to_untagged_op_input_assumptions::kSmi {
                    return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object)));
                } else if input_assumptions == convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball {
                    rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                    turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                    let _done = rt::guard(done);
                    {
                        let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))));
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0 {
                                let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<FloatWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForHeapNumberOrOddballValue());
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ReversibleFloat64ToInt32_ConstOrV_Float64_f64_3d6a0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value))));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let mut result = get_1_bool_V_Word32(&raw mut parts);
                    return V_Untagged::new_T::<WordWithBits<32>>(*result);
                } else {
                    rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                    turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                    let _done_2 = rt::guard(done);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))));
                    let number = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ConvertPlainPrimitiveToNumber_V_91dc_2633b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Union_Smi_HeapNumber_667a>::Cast_T::<JSPrimitive>(object));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(number)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<internal_Union_e13b5<Smi, HeapNumber>>(number))));
                    let f64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<internal_Union_e13b5<Smi, HeapNumber>>(number));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_c4649(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f64_))));
                    let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let mut result = get_1_bool_V_Word32(&raw mut parts_2);
                    return V_Untagged::new_T::<WordWithBits<32>>(*result);
                }
            }
            convert_js_primitive_to_untagged_op_untagged_kind::kInt64 => {
                if input_assumptions == convert_js_primitive_to_untagged_op_input_assumptions::kSmi {
                    return V_Untagged::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_4d91f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object)))));
                } else {
                    rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
                    turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                    let _done_3 = rt::guard(done);
                    {
                        let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_4d91f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))))));
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0 {
                                let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<FloatWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForHeapNumberOrOddballValue());
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ReversibleFloat64ToInt64_ConstOrV_Float64_f64_fe223(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value))));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_8409d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let mut result = get_1_bool_V_Word64_1102(&raw mut parts_3);
                    return V_Untagged::new_T::<WordWithBits<64>>(*result);
                }
            }
            convert_js_primitive_to_untagged_op_untagged_kind::kUint32 => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                let _done_4 = rt::guard(done);
                {
                    let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), &raw mut state) as i32;
                            bound
                        } != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))));
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                            bound
                        } != 0 {
                            let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<FloatWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForHeapNumberOrOddballValue());
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ReversibleFloat64ToUint32_ConstOrV_Float64_f64_37e31(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let mut result = get_1_bool_V_Word32(&raw mut parts_4);
                return V_Untagged::new_T::<WordWithBits<32>>(*result);
            }
            convert_js_primitive_to_untagged_op_untagged_kind::kBit => return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<JSPrimitive>(object), V::<MaybeObject>::new_T::<True>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<True>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_true_value_175bd((*this).factory_ as *mut FactoryBase<Factory>))))),
            convert_js_primitive_to_untagged_op_untagged_kind::kFloat64 => {
                if input_assumptions == convert_js_primitive_to_untagged_op_input_assumptions::kSmi {
                    return V_Untagged::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object)))));
                } else if input_assumptions == convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball {
                    rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                    turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                    let _done_5 = rt::guard(done);
                    {
                        let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))))));
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0 {
                                let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<FloatWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForHeapNumberOrOddballValue());
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(value));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let mut result = get_1_bool_V_Float64(&raw mut parts_5);
                    return V_Untagged::new_T::<FloatWithBits<64>>(*result);
                } else if input_assumptions == convert_js_primitive_to_untagged_op_input_assumptions::kSmiOrHole {
                    let mut result = ScopedVar_Float64_4c0c::turboshaft_new_MachineLoweringReducer_636c_ptr_8a0e1(this);
                    let _result = rt::guard(&raw mut result);
                    {
                        let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0 {
                                Var_Float64_a50e::turboshaft_op_assign_ConstOrV_Float64_f64_10f6f(&raw mut result.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))))));
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0 {
                                Var_Float64_a50e::turboshaft_op_assign_ConstOrV_Float64_f64_10f6f(&raw mut result.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Constant_Float64_67e45(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Float64::FromBits(kHoleNanInt64))));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    return Var_Float64_a50e::turboshaft_to_V_Untagged_Untagged_const_1055_f7bbd(&raw const result.base);
                } else if input_assumptions == convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrHole {
                    rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                    turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                    let _done_6 = rt::guard(done);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))))));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<JSPrimitive>(object), V::<MaybeObject>::new_T::<TheHole>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<TheHole>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_the_hole_value_53af7((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Constant_Float64_67e45(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Float64::FromBits(kHoleNanInt64))));
                    let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<FloatWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForHeapNumberValue());
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(value));
                    let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let mut result = get_1_bool_V_Float64(&raw mut parts_6);
                    return V_Untagged::new_T::<FloatWithBits<64>>(*result);
                } else {
                    rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                    turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                    let _done_7 = rt::guard(done);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))))));
                    let number = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ConvertPlainPrimitiveToNumber_V_91dc_2633b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Union_Smi_HeapNumber_667a>::Cast_T::<JSPrimitive>(object));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(number)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<internal_Union_e13b5<Smi, HeapNumber>>(number))))));
                    let f64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<internal_Union_e13b5<Smi, HeapNumber>>(number));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(f64_));
                    let mut parts_7 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let mut result = get_1_bool_V_Float64(&raw mut parts_7);
                    return V_Untagged::new_T::<FloatWithBits<64>>(*result);
                }
            }
            convert_js_primitive_to_untagged_op_untagged_kind::kHoleyFloat64 => {
                rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                let _done_8 = rt::guard(done);
                {
                    let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), &raw mut state) as i32;
                            bound
                        } != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))))));
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                            bound
                        } != 0 {
                            let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(V::<HeapObject>::Cast_T::<JSPrimitive>(object)), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_map_84ac3((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Constant_Float64_67e45(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Float64::undefined_nan())));
                            {
                                let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    } else if iteration == 0 && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_hole_map_787b3((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kFalse), &raw mut state) as i32;
                                        bound
                                    } != 0 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Unreachable_96796(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base);
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration = iteration.wrapping_add(1);
                                }
                            }
                            let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<FloatWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForHeapNumberOrOddballValue());
                            let silenced_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64SilenceNaN_ConstOrV_Float64_f64_3a6bc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(silenced_value));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_8 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let mut result = get_1_bool_V_Float64(&raw mut parts_8);
                return V_Untagged::new_T::<FloatWithBits<64>>(*result);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvertJSPrimitiveToUntaggedOrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Unta_86a45(
        this: *mut Self,
        object: V<Object>,
        frame_state: V<EagerFrameState>,
        mut from_kind: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        to_kind: ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V_Untagged {
        match to_kind {
            convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kInt32 => {
                if from_kind == convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object), frame_state, deoptimize_reason::kNotASmi, feedback);
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                .base_GraphVisitor_24f2
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            V::<Smi>::Cast_T::<Object>(object),
                        ),
                    );
                } else {
                    rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                    turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                        done,
                        this,
                        kUnknown,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let _done = rt::guard(done);
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object), branch_hint::kTrue), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(object))));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), frame_state, deoptimize_reason::kNotAHeapNumber, feedback);
                                let heap_number_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<Object>(object));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeFloat64ToInt32OrDeopt_V_Float64_V_EagerFrameState_CheckForMinusZeroMo_ff84d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_number_value, frame_state, minus_zero_mode, *feedback)));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let result = get_1_bool_V_Word32(&raw mut parts);
                    return V_Untagged::new_T::<WordWithBits<32>>(*result);
                }
            }
            convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kAdditiveSafeInteger => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
                turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_2 = rt::guard(done);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_4d91f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), frame_state, deoptimize_reason::kNotAHeapNumber, feedback);
                            let heap_number_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<Object>(object));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeFloat64ToAdditiveSafeIntegerOrDeopt_V_Float64_V_EagerFrameState_CheckForMinusZeroMo_532ff(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_8409d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word64_1102(&raw mut parts_2);
                return V_Untagged::new_T::<WordWithBits<64>>(*result);
            }
            convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kInt64 => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
                turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_3 = rt::guard(done);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_4d91f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), frame_state, deoptimize_reason::kNotAHeapNumber, feedback);
                            let heap_number_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<Object>(object));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeFloat64ToInt64OrDeopt_V_Float64_V_EagerFrameState_CheckForMinusZeroMo_27f38(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_8409d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word64_1102(&raw mut parts_3);
                return V_Untagged::new_T::<WordWithBits<64>>(*result);
            }
            convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kUint64 => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
                turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_4 = rt::guard(done);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let untagged =
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(
                                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                        .base_GraphVisitor_24f2
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    V::<Smi>::Cast_T::<Object>(object),
                                );
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(untagged), ConstOrV_Word32_u32::new(0)), frame_state, deoptimize_reason::kLostPrecision, feedback);
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_29b7a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(untagged))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), frame_state, deoptimize_reason::kNotAHeapNumber, feedback);
                            let heap_number_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<Object>(object));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeFloat64ToUint64OrDeopt_V_Float64_V_EagerFrameState_CheckForMinusZeroMo_75069(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_8409d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word64_1102(&raw mut parts_4);
                return V_Untagged::new_T::<WordWithBits<64>>(*result);
            }
            convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kFloat64 => {
                rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_5 = rt::guard(done);
                // In the Smi case, just convert to int32 and then float64.
                // Otherwise, check heap numberness and load the number.
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(Self::turboshaft_ConvertHeapObjectToFloat64OrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Feed_2593d(this, object, frame_state, from_kind, feedback, OptionalV::<Map>::Nullopt())));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Float64(&raw mut parts_5);
                return V_Untagged::new_T::<FloatWithBits<64>>(*result);
            }
            // TODO(nicohartmann): Consider merging this into
            // ConvertHeapObjectToFloat64OrDeopt.
            convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kHoleyFloat64 => {
                rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_6 = rt::guard(done);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(V::<HeapObject>::Cast_T::<Object>(object)), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_map_84ac3((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Constant_Float64_67e45(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Float64::undefined_nan())));
                            {
                                let mut state = rt::room!(
                                    AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                                );
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_hole_map_787b3((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kFalse), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Unreachable_96796(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base);
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration = iteration.wrapping_add(1);
                                }
                            }
                            if from_kind
                                == convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrUndefined
                            {
                                from_kind = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber;
                            }
                            let value = Self::turboshaft_ConvertHeapObjectToFloat64OrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Feed_2593d(this, object, frame_state, from_kind, feedback, OptionalV::<Map>::new_T::<Map>(map));
                            let silenced_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64SilenceNaN_ConstOrV_Float64_f64_3a6bc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(silenced_value));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Float64(&raw mut parts_6);
                return V_Untagged::new_T::<FloatWithBits<64>>(*result);
            }
            convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kArrayIndex => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
                turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_7 = rt::guard(done);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // In the Smi case, just convert to intptr_t.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                            {
                                let mut state = rt::room!(
                                    AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                                );
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kTrue), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let heap_number_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<Object>(object));
                                        // Perform Turbofan's "CheckedFloat64ToIndex"
                                        let i64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateFloat64ToInt64OverflowUndefined_ConstOrV_Float64_f64_2891d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(heap_number_value));
                                        // The TruncateKind above means there will be a precision loss
                                        // in case INT64_MAX input is passed, but that precision loss
                                        // would not be detected and would not lead to a deoptimization
                                        // from the first check. But in this case, we'll deopt anyway
                                        // because of the following checks.
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_59965(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_))), ConstOrV_Float64_f64::new_Float64(heap_number_value)), frame_state, deoptimize_reason::kLostPrecisionOrNaN, feedback);
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f15d2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(i64_), ConstOrV_Word64_usize::new(kMaxSafeIntegerUint64)), frame_state, deoptimize_reason::kNotAnArrayIndex, feedback);
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f15d2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(kMaxSafeIntegerUint64.wrapping_neg()), ConstOrV_Word64_usize::new_Word64(i64_)), frame_state, deoptimize_reason::kNotAnArrayIndex, feedback);
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(i64_));
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let is_string_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsStringMap_V_HeapObject_c3158(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Map>(map));
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, is_string_map, frame_state, deoptimize_reason::kNotAString, feedback);
                                        // TODO(nicohartmann@): We might introduce a Turboshaft way for
                                        // constructing call descriptors.
                                        let mut builder = SignatureBuilder_MachineSignature_MachineType::new(
                                            Assembler_GraphVisitor_04bb::graph_zone(Self::Asm::<
                                                Assembler_GraphVisitor_04bb,
                                            >(
                                                this
                                            )),
                                            1,
                                            1,
                                        );
                                        SignatureBuilder_MachineSignature_MachineType::AddReturn(
                                            &raw mut builder,
                                            MachineType::Int32(),
                                        );
                                        SignatureBuilder_MachineSignature_MachineType::AddParam(
                                            &raw mut builder,
                                            MachineType::TaggedPointer(),
                                        );
                                        let desc = Linkage::GetSimplifiedCDescriptor(
                                            Assembler_GraphVisitor_04bb::graph_zone(Self::Asm::<
                                                Assembler_GraphVisitor_04bb,
                                            >(
                                                this
                                            )),
                                            SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
                                            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                                            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                                        );
                                        let ts_desc = TSCallDescriptor::Create(
                                            desc,
                                            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false),
                                            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
                                            Assembler_GraphVisitor_04bb::graph_zone(Self::Asm::<
                                                Assembler_GraphVisitor_04bb,
                                            >(
                                                this
                                            )),
                                            std::ptr::null::<JSWasmCallParameters>(),
                                        );
                                        let callee = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ExternalConstant_ExternalReference_caa71(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ExternalReference::string_to_array_index_function());
                                        // NOTE: String::ToArrayIndex() currently returns int32_t.
                                        let index = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Any, None_>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_a3fdd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(callee), initializer_list::<OpIndex> { __begin_: &[object.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, ts_desc, OpEffects::new().CanCallAnything()))));
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4060e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index), ConstOrV_Word64_usize::new(usize::MAX)), frame_state, deoptimize_reason::kNotAnArrayIndex, feedback);
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(index));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration = iteration.wrapping_add(1);
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_7 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_8409d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word64_1102(&raw mut parts_7);
                return V_Untagged::new_T::<WordWithBits<64>>(*result);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_f3b9b(
        this: *mut Self,
        object: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> V<Word> {
        match kind {
            truncate_js_primitive_to_untagged_op_untagged_kind::kInt32 => {
                if input_assumptions == truncate_js_primitive_to_untagged_op_input_assumptions::kSmiOrHole {
                    // Merge in the tagged domain and untag once at the end. This keeps
                    // the UntagSmi out of the Smi-branch so consumers see a single
                    // ShiftRightArithmeticShiftOutZeros (untag) feeding their own shift
                    // or mask, enabling the consecutive-shift fold and the Ubfx pattern
                    // in arm64 instruction selection.
                    // Hole -> undefined -> NaN -> truncates to zero, which equals
                    // UntagSmi(Smi::zero()).
                    let mut tagged = ScopedVar::<Object, Assembler_GraphVisitor_04bb>::turboshaft_new_MachineLoweringReducer_636c_ptr_3ed9c(this);
                    let _tagged = rt::guard(&raw mut tagged);
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                Var::<Object, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(
                                    &raw mut tagged.base,
                                    V::<Object>::new_T::<JSPrimitive>(object),
                                );
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                Var::<Object, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(&raw mut tagged.base, V::<Object>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_SmiZeroConstant_497a4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base)));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(Var::<Object, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_Object_const_1055_f77a9(&raw const tagged.base))));
                }
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done = rt::guard(done);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(object))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            if input_assumptions
                                == truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddballOrHole
                            {
                                {
                                    let mut state = rt::room!(
                                        AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                                    );
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsTheHole_V_Object_ace4f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kTrue), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            // Hole -> undefined -> NaN -> truncates to zero.
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration = iteration.wrapping_add(1);
                                    }
                                }
                            }
                            let number_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<FloatWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForHeapNumberOrOddballValue());
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_c4649(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(number_value))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts);
                return V::<Word>::new_T::<WordWithBits<32>>(*result);
            }
            truncate_js_primitive_to_untagged_op_untagged_kind::kInt64 => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
                turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_2 = rt::guard(done);
                let bitfield = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForBigIntBitfield());
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::__Cr_new_i32_0_i32_ref_617_be645(0));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let lsd = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForBigIntLeastSignificantDigit64());
                            let sign = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(BitField_bool_0_1::base_kMask_7f9bd));
                            {
                                let mut state = rt::room!(
                                    AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                                );
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(sign), ConstOrV_Word32_u32::new(1)), branch_hint::kNone), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Sub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_2dcbc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(0), ConstOrV_Word64_usize::new_Word64(lsd))));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration = iteration.wrapping_add(1);
                                }
                            }
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(lsd));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_8409d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word64_1102(&raw mut parts_2);
                return V::<Word>::new_T::<WordWithBits<64>>(*result);
            }
            truncate_js_primitive_to_untagged_op_untagged_kind::kBit => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_3 = rt::guard(done);
                if input_assumptions == truncate_js_primitive_to_untagged_op_input_assumptions::kObject {
                    // Perform Smi check.
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object)), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<JSPrimitive>(object), V::<MaybeObject>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(0))))), ConstOrV_Word32_u32::new(0))));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    // Otherwise fall through into HeapObject case.
                }
                // Check if {object} is a falsey root or the true value.
                // Undefined is the first root, so it's the smallest possible pointer
                // value, which means we don't have to subtract it for the range check.
                let object_as_word32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_40ec0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapObject>::Cast_T::<JSPrimitive>(object))));
                let true_as_word32 =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_u32_e71d5(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        crate::static_roots::TrueValue,
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_937c0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(object_as_word32), ConstOrV_Word32_u32::new_Word32(true_as_word32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(object_as_word32), ConstOrV_Word32_u32::new_Word32(true_as_word32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                // Load the map of {object}.
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                if !Self::DependOnNoUndetectableObjectsProtector(this) {
                    // Check if the {object} is undetectable and immediately return false.
                    let bitfield = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map), &AccessBuilder::ForMapBitField());
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(BitField_bool_1_1_u8::base_kMask_66d35 as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                }
                // Check if {object} is a HeapNumber.
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kFalse), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // For HeapNumber {object}, just check that its value is not 0.0, -0.0
                            // or NaN.
                            let number_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<JSPrimitive>(object));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(0.0), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Abs_ConstOrV_Float64_f64_5396f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(number_value))))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                // Check if {object} is a BigInt.
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_bigint_map_37d76((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kFalse), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let bitfield = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(object), &AccessBuilder::ForBigIntBitfield());
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(Self::turboshaft_IsNonZero_V_Word32_af6ca(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(base_kMask_65ab0)))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                // All other values that reach here are true.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_3);
                return V::<Word>::new_T::<WordWithBits<32>>(*result);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_V_EagerFrameState_JSPrimitiveKind_060c3(
        this: *mut Self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<Word> {
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // In the Smi case, just convert to int32.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(input)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<JSPrimitive>(input))));
        // Otherwise, check that it's a heap number or oddball and truncate the
        // value to int32.
        let number_value =
            Self::turboshaft_ConvertHeapObjectToFloat64OrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Feed_2593d(
                this,
                V::<Object>::new_T::<JSPrimitive>(input),
                frame_state,
                input_requirement,
                feedback,
                OptionalV::<Map>::Nullopt(),
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_c4649(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(number_value))));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        V::<Word>::new_T::<WordWithBits<32>>(*result)
    }

    #[inline]
    pub unsafe fn turboshaft_JSAnyIsNotPrimitiveHeapObject_V_Object_V_Map_68674(
        this: *mut Self,
        value: V<Object>,
        mut value_map: V<Map>,
    ) -> V<WordWithBits<32>> {
        if !value_map.base.valid() {
            value_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, value, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
        }
        // Assumes only primitive objects and JS_RECEIVER's are passed here. All
        // primitive object's maps are in RO space and are allocated before all
        // JS_RECEIVER maps. Thus primitive object maps have smaller (compressed)
        // addresses.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_937c0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(crate::static_roots::NonJsReceiverMapLimit), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_40ec0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Map>(value_map))))))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvertJSPrimitiveToObject_V_JSPrimitive_V_Context_V_JSGlobalProxy_Convert_02cc6(
        this: *mut Self,
        value: V<JSPrimitive>,
        native_context: V<Context>,
        global_proxy: V<JSGlobalProxy>,
        mode: ConvertReceiverMode,
    ) -> V<Object> {
        match mode {
            convert_receiver_mode::kNullOrUndefined => return V::<Object>::new_T::<JSGlobalProxy>(global_proxy),
            convert_receiver_mode::kNotNullOrUndefined | convert_receiver_mode::kAny => {
                rt::local!(done, turboshaft_Label_6dde7<Object>);
                turboshaft_Label_6dde7::<Object>::ctor_MachineLoweringReducer_636c_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done = rt::guard(done);
                // Check if {value} is already a JSReceiver (or null/undefined).
                rt::local!(convert_to_object, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_172b(convert_to_object, this, kUnknown, SourceLocation::CurrentIfDebug());
                let _convert_to_object = rt::guard(convert_to_object);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(value)), branch_hint::kFalse), convert_to_object, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_117d8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(Self::turboshaft_JSAnyIsNotPrimitiveHeapObject_V_Object_V_Map_68674(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base, V::<Object>::new_T::<JSPrimitive>(value), V::<Map>::Invalid()), branch_hint::kTrue), convert_to_object, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<JSPrimitive>(value));
                // Wrap the primitive {value} into a JSPrimitiveWrapper.
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, convert_to_object, SourceLocation::CurrentIfDebug());
                let is_bound_1918 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts);
                if *is_bound_1918 {
                    if mode != convert_receiver_mode::kNotNullOrUndefined {
                        // Replace the {value} with the {global_proxy}.
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<JSPrimitive>(value), V::<MaybeObject>::new_T::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Undefined>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_value_cd139((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<JSGlobalProxy>(global_proxy));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<JSPrimitive>(value), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Null>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_null_value_df4cf((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<JSGlobalProxy>(global_proxy));
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<JSReceiver>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_ToObject_V_Context_Arguments_ref_3900_9fe7b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, native_context, &builtin_ToObject_Arguments { input: V::<Object>::new_T::<JSPrimitive>(value) })));
                }
                let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_c675b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Object(&raw mut parts_2);
                return *result;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_GetStringEncoding_V_String__e4a18(
        this: *mut Self,
        string: V<String_>,
    ) -> MachineLoweringReducer_StringEncoding {
        let constant = Operation::turboshaft_TryCast_const_1024_ea395::<
            ConstantOp,
            { turboshaft_mask_dc9b0 },
            { OpMaskT_ConstantOp_9d80::turboshaft_value_a722d },
        >(Assembler_GraphVisitor_04bb::Get(
            Self::Asm::<Assembler_GraphVisitor_04bb>(this),
            string.base,
        ));
        if constant.is_null() {
            return machine_lowering_reducer_string_encoding::kUnknown;
        }
        rt::local!(unpark, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(unpark, (*this).broker_, true);
        let _unpark = rt::guard(unpark);
        let ref_ = MakeRef_HeapObject((*this).broker_, ConstantOp::handle(constant));
        if !ObjectRef::IsString(&raw const ref_.base) {
            // This can only happen in unreachable code.
            return machine_lowering_reducer_string_encoding::kUnknown;
        }
        if StringRef::IsOneByteRepresentation(&ObjectRef::AsString(&raw const ref_.base)) {
            machine_lowering_reducer_string_encoding::kOneByte
        } else {
            machine_lowering_reducer_string_encoding::kTwoByte
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceNewConsString_V_Word32_V_String__V_String__cb67e(
        this: *mut Self,
        length: V<WordWithBits<32>>,
        first: V<String_>,
        second: V<String_>,
    ) -> V<ConsString> {
        let mut map =
            ScopedVar::<Map, Assembler_GraphVisitor_04bb>::turboshaft_new_MachineLoweringReducer_636c_ptr_e911f(this);
        let _map = rt::guard(&raw mut map);
        // Determine the instance types of {first} and {second}.
        let first_encoding = Self::turboshaft_GetStringEncoding_V_String__e4a18(this, first);
        let second_encoding = Self::turboshaft_GetStringEncoding_V_String__e4a18(this, second);
        // Determine the proper map for the resulting ConsString.
        // If either of {first} or {second} is a 2-byte string, then we create a
        // 2-byte string. If both {first} and {second} are one-byte strings, we
        // create a new 1-byte string.
        if first_encoding == machine_lowering_reducer_string_encoding::kTwoByte
            || second_encoding == machine_lowering_reducer_string_encoding::kTwoByte
        {
            Var::<Map, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(
                &raw mut map.base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    FactoryBase::<Factory>::internal_cons_two_byte_string_map_523e7(
                        (*this).factory_ as *mut FactoryBase<Factory>,
                    ),
                ),
            );
        } else if first_encoding == machine_lowering_reducer_string_encoding::kOneByte
            && second_encoding == machine_lowering_reducer_string_encoding::kOneByte
        {
            Var::<Map, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(
                &raw mut map.base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    FactoryBase::<Factory>::internal_cons_one_byte_string_map_182af(
                        (*this).factory_ as *mut FactoryBase<Factory>,
                    ),
                ),
            );
        } else {
            let kAllOnesMask: i32 = -1;
            let first_type: V<WordWithBits<32>> = if first_encoding
                == machine_lowering_reducer_string_encoding::kUnknown
            {
                let first_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(first), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    first_map,
                )
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    kAllOnesMask,
                )
            };
            let second_type: V<WordWithBits<32>> = if second_encoding
                == machine_lowering_reducer_string_encoding::kUnknown
            {
                let second_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(second), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    second_map,
                )
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    kAllOnesMask,
                )
            };
            let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(first_type), ConstOrV_Word32_u32::new_Word32(second_type));
            let encoding = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(kStringEncodingMask));
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(encoding), ConstOrV_Word32_u32::new(kTwoByteStringTag)), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        Var::<Map, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(&raw mut map.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_cons_two_byte_string_map_523e7((*this).factory_ as *mut FactoryBase<Factory>)));
                    } else if iteration == 1
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        Var::<Map, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(&raw mut map.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_cons_one_byte_string_map_182af((*this).factory_ as *mut FactoryBase<Factory>)));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        // Allocate the resulting ConsString.
        let mut string = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_78a7d::<ConsString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrConstant_isize_7fe73(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, size_of::<ConsString>() as isize)), allocation_type::kYoung, kTaggedAligned);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<ConsString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), Var::<Map, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Any_Any_const_1055_1d8c1(&raw const map.base));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<ConsString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &AccessBuilder::ForNameRawHashField(), V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Name::kEmptyHashField)));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<ConsString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &AccessBuilder::ForStringLength(), V::<Any>::new_T::<WordWithBits<32>>(length));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<ConsString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &AccessBuilder::ForConsStringFirst(), V::<Any>::new_T::<String_>(first));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<ConsString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &AccessBuilder::ForConsStringSecond(), V::<Any>::new_T::<String_>(second));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::FinishInitialization::<ConsString>(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut string,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceNewArray_V_Word64_Kind_AllocationType_35949(
        this: *mut Self,
        mut length: V<WordWithBits<64>>,
        kind: NewArrayOp_Kind,
        allocation_type: AllocationType,
    ) -> V_4d42 {
        rt::local!(done, Label_2f1a);
        Label_2f1a::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<internal_Union_e13b5<FixedArray, FixedDoubleArray>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4060e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(length), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V_4d42>::__Cr_new_T_617_128eb::<FixedArray>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<FixedArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_empty_fixed_array_fccb0((*this).factory_ as *mut FactoryBase<Factory>))));
        // Compute the effective size of the backing store.
        let mut size_log2: isize = 0;
        let mut array_map = Handle::<Map>::new();
        // TODO(nicohartmann@): Replace ElementAccess by a Turboshaft replacement.
        let mut access = ElementAccess::new();
        let mut the_hole_value = V::<Any>::new();
        match kind {
            new_array_op_kind::kDouble => {
                size_log2 = kDoubleSizeLog2 as isize;
                array_map = FactoryBase::<Factory>::internal_fixed_double_array_map_4c8de(
                    (*this).factory_ as *mut FactoryBase<Factory>,
                );
                access = ElementAccess::new_BaseTaggedness(
                    kTaggedBase,
                    FixedDoubleArray::OffsetOfDataStart_FixedDoubleArray(),
                    Type::NumberOrHole(),
                    MachineType::Float64(),
                    kNoWriteBarrier,
                );
                the_hole_value = V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_5b2e>,
                >::turboshaft_Float64Constant_Float64_67e45(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    Float64::FromBits(kHoleNanInt64),
                ));
            }
            new_array_op_kind::kObject => {
                size_log2 = kTaggedSizeLog2 as isize;
                array_map = FactoryBase::<Factory>::internal_fixed_array_map_3c2a8(
                    (*this).factory_ as *mut FactoryBase<Factory>,
                );
                access = ElementAccess::new_BaseTaggedness(
                    kTaggedBase,
                    FixedArray::OffsetOfDataStart_FixedArray(),
                    Type::Any(),
                    MachineType::AnyTagged(),
                    kNoWriteBarrier,
                );
                the_hole_value = V::<Any>::new_T::<TheHole>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<
                        TheHole,
                    >(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        FactoryBase::<Factory>::internal_the_hole_value_53af7(
                            (*this).factory_ as *mut FactoryBase<Factory>,
                        ),
                    ),
                );
            }
            _ => {}
        }
        let size = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_88449(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(length), ConstOrV_Word32_u32::new(size_log2 as u32))), ConstOrV_Word64_usize::new(access.header_size as usize));
        // Allocate the result and initialize the header.
        let mut uninitialized_array = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_78a7d::<internal_Union_e13b5<FixedArray, FixedDoubleArray>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), allocation_type, kTaggedAligned);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<internal_Union_e13b5<FixedArray, FixedDoubleArray>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut uninitialized_array, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), V::<Any>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, array_map)));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<internal_Union_e13b5<FixedArray, FixedDoubleArray>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut uninitialized_array, &AccessBuilder::ForFixedArrayLength(), V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(length))));
        rt::local!(index, ScopedVar_Word64_a8e5);
        ScopedVar_Word64_a8e5::ctor_MachineLoweringReducer_636c_ptr_ConstOrV_Word64(
            index,
            this,
            ConstOrV_Word64_usize::new(0),
        );
        let _index = rt::guard(index);
        {
            rt::local!(parts, tuple_bool_LoopLabel_Label);
            {
                rt::temp!(t_1, __Cr_function_fn_f9fd1);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_While_function_fn_c8d25(parts, &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, {
                    __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_40b3d(t_1.p(), MachineLoweringReducer_ReduceNewArray_Lambda::<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb> { this_: this, index, length: &raw mut length });
                    t_1.live()
                });
            }
            let _parts = rt::guard(parts);
            let run_loop_2071 = get_0_bool_LoopLabel_Label(parts);
            let loop_header_xx = get_1_bool_LoopLabel_Label(parts);
            let loop_exit_xx = get_2_bool_LoopLabel_Label(parts);
            while *run_loop_2071 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::InitializeNonArrayBufferElement_3349(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    &raw mut uninitialized_array,
                    &raw const access,
                    Var_Word64_acbe::turboshaft_to_V_Word64_Word64_const_1055_65315(index as *const Var_Word64_acbe),
                    the_hole_value,
                );
                // Advance the {index}.
                Var_Word64_acbe::turboshaft_op_assign_ConstOrV_Word64_usize_8ae5b(index as *mut Var_Word64_acbe, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(index as *const Var_Word64_acbe), ConstOrV_Word64_usize::new(1))));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_771cb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_header_xx, loop_exit_xx);
                *run_loop_2071 = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<
            internal_Union_e13b5<FixedArray, FixedDoubleArray>,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V_4d42>::__Cr_new_T_617_7c417(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::FinishInitialization::<
                    internal_Union_e13b5<FixedArray, FixedDoubleArray>,
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    &raw mut uninitialized_array,
                ),
            ),
        );
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::ControlFlowHelper_Bind_ab02(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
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
        let result = get_1_bool_cc72(&raw mut parts_2);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDoubleArrayMinMax_V_JSArray_Kind_6f1be(
        this: *mut Self,
        array: V<JSArray>,
        kind: DoubleArrayMinMaxOp_Kind,
    ) -> V_Number {
        let is_max = kind == double_array_min_max_op_kind::kMax;
        // Iterate the elements and find the result.
        let mut array_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Smi>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSArray>(array), &AccessBuilder::ForJSArrayLength_ElementsKind(PACKED_DOUBLE_ELEMENTS)))));
        let elements = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSArray>(array), &AccessBuilder::ForJSObjectElements());
        rt::local!(result, ScopedVar_Float64_4c0c);
        ScopedVar_Float64_4c0c::ctor_MachineLoweringReducer_636c_ptr_ConstOrV_Float6(
            result,
            this,
            ConstOrV_Float64_f64::new(if is_max { -f64::INFINITY } else { f64::INFINITY }),
        );
        let _result = rt::guard(result);
        rt::local!(index, ScopedVar_Word64_a8e5);
        ScopedVar_Word64_a8e5::ctor_MachineLoweringReducer_636c_ptr_ConstOrV_Word64(
            index,
            this,
            ConstOrV_Word64_usize::new(0),
        );
        let _index = rt::guard(index);
        {
            rt::local!(parts, tuple_bool_LoopLabel_Label);
            {
                rt::temp!(t_1, __Cr_function_fn_f9fd1);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_While_function_fn_c8d25(parts, &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, {
                    __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_c2f0b(t_1.p(), MachineLoweringReducer_ReduceDoubleArrayMinMax_Lambda::<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb> { this_: this, index, array_length: &raw mut array_length });
                    t_1.live()
                });
            }
            let _parts = rt::guard(parts);
            let run_loop_2101 = get_0_bool_LoopLabel_Label(parts);
            let loop_header_xx = get_1_bool_LoopLabel_Label(parts);
            let loop_exit_xx = get_2_bool_LoopLabel_Label(parts);
            while *run_loop_2101 {
                let element = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadNonArrayBufferElement_T_ElementAccess_ref_V_Word64_3384_42755::<Object, FloatWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, elements, &AccessBuilder::ForFixedDoubleArrayElement(), Var_Word64_acbe::turboshaft_to_V_Word64_Word64_const_1055_65315(index as *const Var_Word64_acbe));
                Var_Float64_a50e::turboshaft_op_assign_ConstOrV_Float64_f64_10f6f(
                    result as *mut Var_Float64_a50e,
                    ConstOrV_Float64_f64::new_Float64(if is_max {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Max_ConstOrV_Float64_f64_ConstOrV_Float64_f64_275f5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Float64_a50e::turboshaft_to_ConstOrV_Float64_f64_Float64_const_1067_c2b3a(result as *const Var_Float64_a50e), ConstOrV_Float64_f64::new_Float64(element))
                    } else {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Min_ConstOrV_Float64_f64_ConstOrV_Float64_f64_811a9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Float64_a50e::turboshaft_to_ConstOrV_Float64_f64_Float64_const_1067_c2b3a(result as *const Var_Float64_a50e), ConstOrV_Float64_f64::new_Float64(element))
                    }),
                );
                Var_Word64_acbe::turboshaft_op_assign_ConstOrV_Word64_usize_8ae5b(index as *mut Var_Word64_acbe, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(index as *const Var_Word64_acbe), ConstOrV_Word64_usize::new(1))));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_771cb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_header_xx, loop_exit_xx);
                *run_loop_2101 = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ConvertFloat64ToNumber_V_Float64_CheckForMinusZeroMode_652b8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Float64_a50e::turboshaft_to_V_Float64_Float64_const_1055_29e05(result as *const Var_Float64_a50e), check_for_minus_zero_mode::kCheckForMinusZero)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadFieldByIndex_V_Object_V_Word32_088c5(
        this: *mut Self,
        object: V<Object>,
        field_index: V<WordWithBits<32>>,
    ) -> V<Object> {
        // Index encoding (see `src/objects/field-index-inl.h`):
        // For efficiency, the LoadByFieldIndex instruction takes an index that is
        // optimized for quick access. If the property is inline, the index is
        // positive. If it's out-of-line, the encoded index is -raw_index - 1 to
        // disambiguate the zero out-of-line index from the zero inobject case.
        // The index itself is shifted up by one bit, the lower-most bit
        // signifying if the field is a mutable double box (1) or not (0).
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(field_index));
        rt::local!(double_field, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_172b(double_field, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _double_field = rt::guard(double_field);
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Check if field is a mutable double field.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index))), ConstOrV_Word32_u32::new(1))), ConstOrV_Word32_u32::new(1)), branch_hint::kFalse), double_field, rt::zeroed!(__Cr_tuple_ae173));
        // The field is a proper Tagged field on {object}. The {index} is
        // shifted to the left by one in the code below.

        // Check if field is in-object or out-of-object.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f15d2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // The field is located in the properties backing store of {object}.
                    // The {index} is equal to the negated out of property index plus 1.
                    let properties = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer());
                    let out_of_object_index = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrSub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_3bf8d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(0), ConstOrV_Word64_usize::new_Word64(index));
                    let result = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, properties.base, OptionalOpIndex::new_OpIndex(out_of_object_index.base), LoadOp_Kind::Aligned(kTaggedBase), MemoryRepresentation::AnyTagged(), FixedArray::OffsetOfDataStart_FixedArray().wrapping_sub(kTaggedSize), (kTaggedSizeLog2 - 1) as u8));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(result));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // This field is located in the {object} itself.
                    let result = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object.base, OptionalOpIndex::new_OpIndex(index.base), LoadOp_Kind::Aligned(kTaggedBase), MemoryRepresentation::AnyTagged(), JSObject::kHeaderSize, (kTaggedSizeLog2 - 1) as u8));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(result));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, double_field, SourceLocation::CurrentIfDebug());
        let is_bound_2162 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts);
        if *is_bound_2162 {
            // If field is a Double field, either unboxed in the object on 64 bit
            // architectures, or a mutable HeapNumber.
            let double_index = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrShiftRightArithmetic_ConstOrV_Word64_usize_ConstOrV_Word32_u32_7ca71(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index), ConstOrV_Word32_u32::new(1));
            rt::local!(loaded_field, turboshaft_Label_6dde7<Object>);
            turboshaft_Label_6dde7::<Object>::ctor_MachineLoweringReducer_636c_ptr(
                loaded_field,
                this,
                kUnknown,
                SourceLocation::CurrentIfDebug(),
            );
            let _loaded_field = rt::guard(loaded_field);
            // Check if field is in-object or out-of-object.
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f15d2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(double_index), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        let properties = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer());
                        let out_of_object_index = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrSub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_3bf8d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(0), ConstOrV_Word64_usize::new_Word64(double_index));
                        let result = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, properties.base, OptionalOpIndex::new_OpIndex(out_of_object_index.base), LoadOp_Kind::Aligned(kTaggedBase), MemoryRepresentation::AnyTagged(), FixedArray::OffsetOfDataStart_FixedArray().wrapping_sub(kTaggedSize), kTaggedSizeLog2 as u8));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loaded_field, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(result));
                    } else if iteration == 1
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        // The field is located in the {object} itself.
                        let result = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object.base, OptionalOpIndex::new_OpIndex(double_index.base), LoadOp_Kind::Aligned(kTaggedBase), MemoryRepresentation::AnyTagged(), JSObject::kHeaderSize, kTaggedSizeLog2 as u8));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loaded_field, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(result));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
            let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_c675b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loaded_field, SourceLocation::CurrentIfDebug());
            let is_bound_2190 = get_0_bool_V_Object(&raw mut parts_2);
            let field = get_1_bool_V_Object(&raw mut parts_2);
            if *is_bound_2190 {
                // We may have transitioned in-place away from double, so check that
                // this is a HeapNumber -- otherwise the load is fine and we don't need
                // to copy anything anyway.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, *field), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(*field));
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, *field, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Object_ConditionWithHint_Label_Object_ref_tuple_V_Obje_19938(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(*field));
                let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<Object>(*field));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_3568a(this, value)));
            }
        }
        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_c675b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts_3);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadDictionaryField_V_JSReceiver_V_Object_V_Context_V_LazyFrameStat_0723a(
        this: *mut Self,
        object: V<JSReceiver>,
        receiver: V<Object>,
        context: V<Context>,
        frame_state: V<LazyFrameState>,
        raw_index: usize,
        name: NameRef,
        feedback: *const FeedbackSource,
        is_super: bool,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Object> {
        let index = InternalIndex::new(raw_index);
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let properties = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSReceiver>(object), &AccessBuilder::ForJSObjectPropertiesOrHash());
        let entry_index = HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd
            .wrapping_add(
                index
                    .as_int()
                    .wrapping_mul(HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6),
            );
        let max_index = entry_index
            .wrapping_add(HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6)
            .wrapping_sub(1);
        let length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(properties), &AccessBuilder::ForFixedArrayLength());
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_937c0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(max_index as u32), ConstOrV_Word32_u32::new_Word32(length)), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let key_offset = TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(
                        entry_index.wrapping_add(kEntryKeyIndex),
                    );
                    let key = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadTaggedField_V_Object_i32_3274_66f9f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(properties), key_offset);
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(key), V::<MaybeObject>::new_T::<Name>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Name>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, NameRef::object(&raw const name)))), branch_hint::kTrue), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let details_offset =
                                    TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(
                                        entry_index.wrapping_add(NameDictionary::kEntryDetailsIndex),
                                    );
                                let details = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadTaggedField_V_Object_i32_3274_66f9f::<Smi>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(properties), details_offset);
                                let details_int = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, details);
                                let kind = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(details_int), ConstOrV_Word32_u32::new(BitField_DisposableStackState_0_1::base_kMask_b80cf));
                                {
                                    let mut state = rt::room!(
                                        AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                                    );
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(kind), ConstOrV_Word32_u32::new(BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(property_kind::kData))), branch_hint::kTrue), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            let value_offset =
                                                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(
                                                    entry_index.wrapping_add(NameDictionary::kEntryValueIndex),
                                                );
                                            let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadTaggedField_V_Object_i32_3274_66f9f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(properties), value_offset);
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(value));
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration = iteration.wrapping_add(1);
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let fallback_result: V<JSAny> = if is_super {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_LoadSuperIC_OptionalV_LazyFrameState_V_Context_Arguments_re_b0366(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), context, &builtin_LoadSuperIC_Arguments { receiver, lookup_start_object: V::<Object>::new_T::<JSReceiver>(object), name: AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Name>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, NameRef::object(&raw const name)), slot: V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedIndexConstant_i32_2e6bc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FeedbackSource::index(feedback))), vector: V::<HeapObject>::new_T::<FeedbackVector>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<FeedbackVector>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, (*feedback).vector)) }, lazy_deopt_on_throw)
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_LoadIC_OptionalV_LazyFrameState_V_Context_Arguments_re_cae84(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), context, &builtin_LoadIC_Arguments { object: V::<Object>::new_T::<JSReceiver>(object), name: AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Name>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, NameRef::object(&raw const name)), slot: V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedIndexConstant_i32_2e6bc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FeedbackSource::index(feedback))), vector: V::<HeapObject>::new_T::<FeedbackVector>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<FeedbackVector>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, (*feedback).vector)) }, lazy_deopt_on_throw)
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<JSAny>(fallback_result),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_c675b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_03f1c(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOp_Kind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<Word> {
        match kind {
            word_binop_deopt_on_overflow_op_kind::kSignedAdd => {
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntAddCheckOverflow_V_Word_V_Word_WordRepresentation_37928(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, left, right, rep);
                let overflow =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<Word, 1>(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, overflow, frame_state, deoptimize_reason::kOverflow, &raw const feedback);
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_0_Word_Word32_V_Tuple_Word_Word32_RegisterRepresentation_4358_870c1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, result, rep.base);
            }
            word_binop_deopt_on_overflow_op_kind::kSignedSub => {
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntSubCheckOverflow_V_Word_V_Word_WordRepresentation_dd0f4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, left, right, rep);
                let overflow =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<Word, 1>(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, overflow, frame_state, deoptimize_reason::kOverflow, &raw const feedback);
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_0_Word_Word32_V_Tuple_Word_Word32_RegisterRepresentation_4358_870c1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, result, rep.base);
            }
            word_binop_deopt_on_overflow_op_kind::kSignedMul => {
                if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
                    let left_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(left);
                    let right_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(right);
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32MulCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_53359(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new_Word32(right_w32));
                    let overflow =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<
                            WordWithBits<32>,
                            1,
                        >(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                .base_GraphVisitor_24f2
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            result,
                        );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, overflow, frame_state, deoptimize_reason::kOverflow, &raw const feedback);
                    let value =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<
                            WordWithBits<32>,
                            0,
                        >(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                .base_GraphVisitor_24f2
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            result,
                        );
                    if mode == check_for_minus_zero_mode::kCheckForMinusZero {
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_55b8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new_Word32(right_w32))), ConstOrV_Word32_u32::new(0)), frame_state, deoptimize_reason::kMinusZero, &raw const feedback);
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                    return V::<Word>::new_T::<WordWithBits<32>>(value);
                } else {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int64MulCheckOverflow_ConstOrV_Word64_usize_ConstOrV_Word64_usize_90d06(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(V::<WordWithBits<64>>::Cast_T::<Word>(left)), ConstOrV_Word64_usize::new_Word64(V::<WordWithBits<64>>::Cast_T::<Word>(right)));
                    let overflow =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<
                            WordWithBits<64>,
                            1,
                        >(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                .base_GraphVisitor_24f2
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            result,
                        );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, overflow, frame_state, deoptimize_reason::kOverflow, &raw const feedback);
                    return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_0_Word64_Word32_V_Tuple_Word64_Word32_4349_dd40e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, result));
                }
            }
            word_binop_deopt_on_overflow_op_kind::kSignedDiv => {
                if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
                    let left_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(left);
                    let right_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(right);
                    // Check if the {rhs} is a known power of two.
                    let mut divisor: i32 = 0;
                    if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::matcher(
                        &raw const (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    ))
                    .MatchPowerOfTwoWord32Constant(V::<Any>::new_T::<WordWithBits<32>>(right_w32), &raw mut divisor)
                    {
                        // Since we know that {rhs} is a power of two, we can perform a fast
                        // check to see if the relevant least significant bits of the {lhs}
                        // are all zero, and if so we know that we can perform a division
                        // safely (and fast by doing an arithmetic - aka sign preserving -
                        // right shift on {lhs}).
                        let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new(divisor.wrapping_sub(1) as u32))), ConstOrV_Word32_u32::new(0));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check, frame_state, deoptimize_reason::kLostPrecision, &raw const feedback);
                        return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32ShiftRightArithmeticShiftOutZeros_ConstOrV_Word32_u32_ConstOrV_Word32_u32_be7f2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new(WhichPowerOfTwo_i32(divisor) as u32)));
                    } else {
                        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done = rt::guard(done);
                        // Check if {rhs} is positive (and not zero).
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(0), ConstOrV_Word32_u32::new_Word32(right_w32)), branch_hint::kNone), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32Div_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5789(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new_Word32(right_w32))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    // Check if {rhs} is zero.
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right_w32), ConstOrV_Word32_u32::new(0)), frame_state, deoptimize_reason::kDivisionByZero, &raw const feedback);
                                    // Check if {lhs} is zero, as that would produce minus zero.
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new(0)), frame_state, deoptimize_reason::kMinusZero, &raw const feedback);
                                    // Check if {lhs} is kMinInt and {rhs} is -1, in which case we'd
                                    // have to return -kMinInt, which is not representable as Word32.
                                    {
                                        let mut state = rt::room!(
                                            AssemblerOpInterface_ControlFlowHelper_IfState<
                                                ReducerBase<GraphEmitter_5b2e>,
                                            >
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new(kMinInt as u32)), branch_hint::kFalse), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right_w32), ConstOrV_Word32_u32::new(u32::MAX)), frame_state, deoptimize_reason::kOverflow, &raw const feedback);
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32Div_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5789(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new_Word32(right_w32))));
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let value = get_1_bool_V_Word32(&raw mut parts);
                        let lossless = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_07c2b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*value), ConstOrV_Word32_u32::new_Word32(right_w32))));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, lossless, frame_state, deoptimize_reason::kLostPrecision, &raw const feedback);
                        return V::<Word>::new_T::<WordWithBits<32>>(*value);
                    }
                } else {
                    let left_w64 = V::<WordWithBits<64>>::Cast_T::<Word>(left);
                    let right_w64 = V::<WordWithBits<64>>::Cast_T::<Word>(right);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(right_w64), ConstOrV_Word64_usize::new(0)), frame_state, deoptimize_reason::kDivisionByZero, &raw const feedback);
                    // Check if {lhs} is kMinInt64 and {rhs} is -1, in which case we'd
                    // have to return -kMinInt64, which is not representable as Word64.
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(left_w64), ConstOrV_Word64_usize::new(isize::MIN as usize)), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(right_w64), ConstOrV_Word64_usize::new(usize::MAX)), frame_state, deoptimize_reason::kOverflow, &raw const feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int64Div_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ce23f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(left_w64), ConstOrV_Word64_usize::new_Word64(right_w64)));
                }
            }
            word_binop_deopt_on_overflow_op_kind::kSignedMod => {
                if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
                    let left_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(left);
                    let right_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(right);
                    // General case for signed integer modulus, with optimization for
                    // (unknown) power of 2 right hand side.
                    //
                    //   if rhs <= 0 then
                    //     rhs = -rhs
                    //     deopt if rhs == 0
                    //   if lhs < 0 then
                    //     let lhs_abs = -lhs in
                    //     let res = lhs_abs % rhs in
                    //     deopt if res == 0
                    //     -res
                    //   else
                    //     let msk = rhs - 1 in
                    //     if rhs & msk == 0 then
                    //       lhs & msk
                    //     else
                    //       lhs % rhs
                    //
                    rt::local!(rhs_checked, turboshaft_Label_6dde7<WordWithBits<32>>);
                    turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                        rhs_checked,
                        this,
                        kUnknown,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let _rhs_checked = rt::guard(rhs_checked);
                    rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                    turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                        done,
                        this,
                        kUnknown,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let _done_2 = rt::guard(done);
                    // Check if {rhs} is not strictly positive.
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d7caa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right_w32), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // Negate {rhs}, might still produce a negative result in case of
                                // -2^31, but that is handled safely below.
                                let temp = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(0), ConstOrV_Word32_u32::new_Word32(right_w32));
                                // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, temp, frame_state, deoptimize_reason::kDivisionByZero, &raw const feedback);
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, rhs_checked, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(temp));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, rhs_checked, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(right_w32));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, rhs_checked, SourceLocation::CurrentIfDebug());
                    let rhs_value = get_1_bool_V_Word32(&raw mut parts_2);
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // The {lhs} is a negative integer. This is very unlikely and
                                // we intentionally don't use the BuildUint32Mod() here, which
                                // would try to figure out whether {rhs} is a power of two,
                                // since this is intended to be a slow-path.
                                let temp = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32Mod_ConstOrV_Word32_u32_ConstOrV_Word32_u32_42965(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(0), ConstOrV_Word32_u32::new_Word32(left_w32))), ConstOrV_Word32_u32::new_Word32(*rhs_value));
                                // Check if we would have to return -0.
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(temp), ConstOrV_Word32_u32::new(0)), frame_state, deoptimize_reason::kMinusZero, &raw const feedback);
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(0), ConstOrV_Word32_u32::new_Word32(temp))));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // The {lhs} is a non-negative integer.
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(Self::turboshaft_BuildUint32Mod_V_Word32_V_Word32_d4df9(this, left_w32, *rhs_value)));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let result = get_1_bool_V_Word32(&raw mut parts_3);
                    return V::<Word>::new_T::<WordWithBits<32>>(*result);
                } else {
                    let left_w64 = V::<WordWithBits<64>>::Cast_T::<Word>(left);
                    let right_w64 = V::<WordWithBits<64>>::Cast_T::<Word>(right);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(right_w64), ConstOrV_Word64_usize::new(0)), frame_state, deoptimize_reason::kDivisionByZero, &raw const feedback);
                    // While the mod-result cannot overflow, the underlying instruction is
                    // `idiv` and will trap when the accompanying div-result overflows.
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(left_w64), ConstOrV_Word64_usize::new(isize::MIN as usize)), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a9529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(right_w64), ConstOrV_Word64_usize::new(usize::MAX)), frame_state, deoptimize_reason::kOverflow, &raw const feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int64Mod_ConstOrV_Word64_usize_ConstOrV_Word64_usize_d3d2c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(left_w64), ConstOrV_Word64_usize::new_Word64(right_w64)));
                }
            }
            word_binop_deopt_on_overflow_op_kind::kUnsignedDiv => {
                let left_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(left);
                let right_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(right);
                // Check if the {rhs} is a known power of two.
                let mut divisor: i32 = 0;
                if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::matcher(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                ))
                .MatchPowerOfTwoWord32Constant(V::<Any>::new_T::<WordWithBits<32>>(right_w32), &raw mut divisor)
                {
                    // Since we know that {rhs} is a power of two, we can perform a fast
                    // check to see if the relevant least significant bits of the {lhs}
                    // are all zero, and if so we know that we can perform a division
                    // safely (and fast by doing a logical - aka zero extending - right
                    // shift on {lhs}).
                    let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new(divisor.wrapping_sub(1) as u32))), ConstOrV_Word32_u32::new(0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, check, frame_state, deoptimize_reason::kLostPrecision, &raw const feedback);
                    return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_643f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new(WhichPowerOfTwo_i32(divisor) as u32)));
                } else {
                    // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right_w32), ConstOrV_Word32_u32::new(0)), frame_state, deoptimize_reason::kDivisionByZero, &raw const feedback);
                    // Perform the actual unsigned integer division.
                    let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32Div_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0fe95(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new_Word32(right_w32));
                    // Check if the remainder is non-zero.
                    let lossless = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_w32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_07c2b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right_w32), ConstOrV_Word32_u32::new_Word32(value))));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, lossless, frame_state, deoptimize_reason::kLostPrecision, &raw const feedback);
                    return V::<Word>::new_T::<WordWithBits<32>>(value);
                }
            }
            word_binop_deopt_on_overflow_op_kind::kUnsignedMod => {
                let left_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(left);
                let right_w32 = V::<WordWithBits<32>>::Cast_T::<Word>(right);
                // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right_w32), ConstOrV_Word32_u32::new(0)), frame_state, deoptimize_reason::kDivisionByZero, &raw const feedback);
                return V::<Word>::new_T::<WordWithBits<32>>(Self::turboshaft_BuildUint32Mod_V_Word32_V_Word32_d4df9(
                    this, left_w32, right_w32,
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_264f8(
        this: *mut Self,
        left: V<BigInt>,
        right: V<BigInt>,
        frame_state: V<EagerFrameState>,
        kind: BigIntBinopOp_Kind,
    ) -> V<BigInt> {
        let builtin = Self::GetBuiltinForBigIntBinop(this, kind);
        match kind {
            big_int_binop_op_kind::kAdd
            | big_int_binop_op_kind::kSub
            | big_int_binop_op_kind::kBitwiseAnd
            | big_int_binop_op_kind::kBitwiseXor
            | big_int_binop_op_kind::kShiftLeft
            | big_int_binop_op_kind::kShiftRightArithmetic => {
                let result = V::<Numeric>::new_OpIndex(
                    Self::turboshaft_CallBuiltinForBigIntOp_Builtin_initializer_list_OpIndex_13335(
                        this,
                        builtin,
                        initializer_list::<OpIndex> {
                            __begin_: &[left.base, right.base] as *const [OpIndex; 2] as *const OpIndex,
                            __size_: 2,
                        },
                    ),
                );
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Numeric>(result)), frame_state, deoptimize_reason::kBigIntTooBig, &FeedbackSource::new());
                V::<BigInt>::Cast_T::<Numeric>(result)
            }
            big_int_binop_op_kind::kMul | big_int_binop_op_kind::kDiv | big_int_binop_op_kind::kMod => {
                let result = V::<Numeric>::new_OpIndex(
                    Self::turboshaft_CallBuiltinForBigIntOp_Builtin_initializer_list_OpIndex_13335(
                        this,
                        builtin,
                        initializer_list::<OpIndex> {
                            __begin_: &[left.base, right.base] as *const [OpIndex; 2] as *const OpIndex,
                            __size_: 2,
                        },
                    ),
                );
                // Check for exception sentinel: Smi 1 is returned to signal
                // TerminationRequested.
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Numeric>(result), V::<MaybeObject>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(1)))), branch_hint::kFalse), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallRuntime_TerminateExecution_V_Context_NoArguments_ref_4065_495a8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Context>::new_T::<NativeContext>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<NativeContext>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, NativeContextRef::object(&JSHeapBroker::target_native_context((*this).broker_)))), &CallDescriptorBuilder_NoArguments { _empty: 0 });
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Unreachable_96796(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                    .base_GraphVisitor_24f2
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig or DivisionByZero.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Numeric>(result)), frame_state, if kind == big_int_binop_op_kind::kMul { deoptimize_reason::kBigIntTooBig } else { deoptimize_reason::kDivisionByZero }, &FeedbackSource::new());
                V::<BigInt>::Cast_T::<Numeric>(result)
            }
            big_int_binop_op_kind::kBitwiseOr => V::<BigInt>::new_OpIndex(
                Self::turboshaft_CallBuiltinForBigIntOp_Builtin_initializer_list_OpIndex_13335(
                    this,
                    builtin,
                    initializer_list::<OpIndex> {
                        __begin_: &[left.base, right.base] as *const [OpIndex; 2] as *const OpIndex,
                        __size_: 2,
                    },
                ),
            ),
            _ => FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()),
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBigIntComparison_V_BigInt_V_BigInt_Kind_30411(
        this: *mut Self,
        left: V<BigInt>,
        right: V<BigInt>,
        kind: BigIntComparisonOp_Kind,
    ) -> V<Boolean> {
        match kind {
            big_int_comparison_op_kind::kEqual => {
                return V::<Boolean>::new_OpIndex(
                    Self::turboshaft_CallBuiltinForBigIntOp_Builtin_initializer_list_OpIndex_13335(
                        this,
                        builtin::BigIntEqual,
                        initializer_list::<OpIndex> {
                            __begin_: &[left.base, right.base] as *const [OpIndex; 2] as *const OpIndex,
                            __size_: 2,
                        },
                    ),
                );
            }
            big_int_comparison_op_kind::kLessThan => {
                return V::<Boolean>::new_OpIndex(
                    Self::turboshaft_CallBuiltinForBigIntOp_Builtin_initializer_list_OpIndex_13335(
                        this,
                        builtin::BigIntLessThan,
                        initializer_list::<OpIndex> {
                            __begin_: &[left.base, right.base] as *const [OpIndex; 2] as *const OpIndex,
                            __size_: 2,
                        },
                    ),
                );
            }
            big_int_comparison_op_kind::kLessThanOrEqual => {
                return V::<Boolean>::new_OpIndex(
                    Self::turboshaft_CallBuiltinForBigIntOp_Builtin_initializer_list_OpIndex_13335(
                        this,
                        builtin::BigIntLessThanOrEqual,
                        initializer_list::<OpIndex> {
                            __begin_: &[left.base, right.base] as *const [OpIndex; 2] as *const OpIndex,
                            __size_: 2,
                        },
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBigIntUnary_V_BigInt_Kind_83ea5(
        this: *mut Self,
        input: V<BigInt>,
        kind: BigIntUnaryOp_Kind,
    ) -> V<BigInt> {
        V::<BigInt>::new_OpIndex(Self::turboshaft_CallBuiltinForBigIntOp_Builtin_initializer_list_OpIndex_13335(
            this,
            builtin::BigIntUnaryMinus,
            initializer_list::<OpIndex> {
                __begin_: &[input.base] as *const [OpIndex; 1] as *const OpIndex,
                __size_: 1,
            },
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringAt_V_String__V_Word64_Kind_b0aa8(
        this: *mut Self,
        string: V<String_>,
        pos: V<WordWithBits<64>>,
        kind: StringAtOp_Kind,
    ) -> V<WordWithBits<32>> {
        if kind == string_at_op_kind::kCharCode {
            rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
            turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                done,
                this,
                kUnknown,
                SourceLocation::CurrentIfDebug(),
            );
            let _done = rt::guard(done);
            let cst = (*AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::matcher(
                &raw const (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ))
            .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
                V_AnyOrNone::new_T::<String_>(string),
            );
            if !cst.is_null() && (*cst).kind == constant_op_kind::kHeapObject {
                // For constant SeqString, we have a fast-path that doesn't run through
                // the loop. It requires fewer loads (we only load the map once, but not
                // the instance type), uses static 1/2-byte, and only uses a single
                // comparison to check that the string has indeed the correct SeqString
                // map.
                rt::local!(unpark, UnparkedScopeIfNeeded);
                UnparkedScopeIfNeeded::ctor(unpark, (*this).broker_, true);
                let _unpark = rt::guard(unpark);
                let ref_ = MakeRef_HeapObject((*this).broker_, ConstantOp::handle(cst));
                if ObjectRef::IsString(&raw const ref_.base) {
                    let str_ = ObjectRef::AsString(&raw const ref_.base);
                    let map = HeapObjectRef::map(&raw const str_.base.base, (*this).broker_);
                    if MapRef::IsSeqStringMap(&raw const map) {
                        let dynamic_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(string), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                        let expected_map = MapRef::object(&raw const map);
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(dynamic_map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, expected_map))), branch_hint::kNone), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    let one_byte = MapRef::IsOneByteStringMap(&raw const map);
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(Self::turboshaft_LoadFromSeqString_V_Object_V_Word64_V_Word32_861ea(this, V::<Object>::new_T::<String_>(string), pos, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, one_byte as i32))));
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                }
            }
            rt::local!(seq_string, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_172b(seq_string, this, kUnknown, SourceLocation::CurrentIfDebug());
            let _seq_string = rt::guard(seq_string);
            rt::local!(external_string, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_172b(external_string, this, kUnknown, SourceLocation::CurrentIfDebug());
            let _external_string = rt::guard(external_string);
            rt::local!(cons_string, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_172b(cons_string, this, kUnknown, SourceLocation::CurrentIfDebug());
            let _cons_string = rt::guard(cons_string);
            rt::local!(sliced_string, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_172b(sliced_string, this, kUnknown, SourceLocation::CurrentIfDebug());
            let _sliced_string = rt::guard(sliced_string);
            rt::local!(thin_string, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_172b(thin_string, this, kUnknown, SourceLocation::CurrentIfDebug());
            let _thin_string = rt::guard(thin_string);
            // TODO(dmercadier): the runtime label should be deferred, and because
            // Labels/Blocks don't have deferred annotation, we achieve this by
            // marking all branches to this Label as UNLIKELY, but 1) it's easy to
            // forget one, and 2) it makes the code less clear: `if(x) {} else
            // if(likely(y)) {} else {}` looks like `y` is more likely than `x`, but
            // it just means that `y` is more likely than `!y`.
            rt::local!(runtime, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_172b(runtime, this, kUnknown, SourceLocation::CurrentIfDebug());
            let _runtime = rt::guard(runtime);
            // We need a loop here to properly deal with indirect strings
            // (SlicedString, ConsString and ThinString).
            rt::local!(loop_, turboshaft_LoopLabel_cdac9);
            turboshaft_LoopLabel_cdac9::ctor_0e07(loop_, this, SourceLocation::CurrentIfDebug());
            let _loop = rt::guard(loop_);
            rt::local!(receiver, ScopedVar<String_, Assembler_GraphVisitor_04bb>);
            ScopedVar::<String_, Assembler_GraphVisitor_04bb>::ctor_MachineLoweringReducer_636c_ptr_V_String_(
                receiver, this, string,
            );
            let _receiver = rt::guard(receiver);
            rt::local!(position, ScopedVar_Word64_a8e5);
            ScopedVar_Word64_a8e5::ctor_MachineLoweringReducer_636c_ptr_ConstOrV_Word64(
                position,
                this,
                ConstOrV_Word64_usize::new_Word64(pos),
            );
            let _position = rt::guard(position);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_LoopLabel_ref_tuple_ref_5784_a7af0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_, rt::zeroed!(__Cr_tuple_ae173));
            let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindLoop_LoopLabel_LoopLabel_ref_SourceLocation_5693_e98b3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_, SourceLocation::CurrentIfDebug());
            let run_loop_2644 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts);
            while *run_loop_2644 {
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_const_1055_6e6a1(receiver as *const Var<String_, Assembler_GraphVisitor_04bb>), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                let map_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastTaggedToWordPtr_V_Object_a4659(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map))));
                // Check the string map ranges in dense increasing order, to avoid
                // needing to subtract away the lower bound.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kUniqueMapRangeOfStringType::kSeqString.second)), branch_hint::kNone), seq_string, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kUniqueMapRangeOfStringType::kExternalString.second)), branch_hint::kNone), external_string, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kUniqueMapRangeOfStringType::kConsString.second)), branch_hint::kNone), cons_string, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kUniqueMapRangeOfStringType::kSlicedString.second)), branch_hint::kNone), sliced_string, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kUniqueMapRangeOfStringType::kThinString.second)), branch_hint::kNone), thin_string, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Unreachable_96796(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, seq_string, SourceLocation::CurrentIfDebug());
                let is_bound_2698 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_2);
                if *is_bound_2698 {
                    let is_one_byte = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kStringMapEncodingMask))), ConstOrV_Word32_u32::new(kOneByteStringMapBit));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(Self::turboshaft_LoadFromSeqString_V_Object_V_Word64_V_Word32_861ea(this, Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_const_1055_6e6a1(receiver as *const Var<String_, Assembler_GraphVisitor_04bb>), Var_Word64_acbe::turboshaft_to_V_Word64_Word64_const_1055_65315(position as *const Var_Word64_acbe), is_one_byte)));
                }
                let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, external_string, SourceLocation::CurrentIfDebug());
                let is_bound_2712 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_3);
                if *is_bound_2712 {
                    // We need to bailout to the runtime for uncached external
                    // strings.

                    let is_uncached_external_string = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kUniqueMapRangeOfStringType::kUncachedExternalString.first))), ConstOrV_Word32_u32::new(kUniqueMapRangeOfStringType::kUncachedExternalString.second.wrapping_sub(kUniqueMapRangeOfStringType::kUncachedExternalString.first)));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(is_uncached_external_string, branch_hint::kFalse), runtime, rt::zeroed!(__Cr_tuple_ae173));
                    let data = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Any>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_const_1055_6e6a1(receiver as *const Var<String_, Assembler_GraphVisitor_04bb>), &AccessBuilder::ForExternalStringResourceData()).base;
                    let is_two_byte = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kStringMapEncodingMask))), ConstOrV_Word32_u32::new(kTwoByteStringMapBit));
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(is_two_byte, branch_hint::kNone), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let twobyte_size_log2: u8 = 1;
                                let value = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, data, Var_Word64_acbe::turboshaft_to_OptionalOpIndex_const_7dbb6(position as *const Var_Word64_acbe), LoadOp_Kind::Aligned(kUntaggedBase), MemoryRepresentation::Uint16(), 0, twobyte_size_log2));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(value));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let onebyte_size_log2: u8 = 0;
                                let value = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, data, Var_Word64_acbe::turboshaft_to_OptionalOpIndex_const_7dbb6(position as *const Var_Word64_acbe), LoadOp_Kind::Aligned(kUntaggedBase), MemoryRepresentation::Uint8(), 0, onebyte_size_log2));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(value));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, cons_string, SourceLocation::CurrentIfDebug());
                let is_bound_2757 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_4);
                if *is_bound_2757 {
                    let second = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_const_1055_6e6a1(receiver as *const Var<String_, Assembler_GraphVisitor_04bb>), &AccessBuilder::ForConsStringSecond());
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_117d8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<String_>(second), V::<MaybeObject>::new_T::<InternalizedString>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<InternalizedString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_empty_string_2ea47((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kTrue), runtime, rt::zeroed!(__Cr_tuple_ae173));
                    Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(receiver as *mut Var<String_, Assembler_GraphVisitor_04bb>, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_const_1055_6e6a1(receiver as *const Var<String_, Assembler_GraphVisitor_04bb>), &AccessBuilder::ForConsStringFirst()));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_LoopLabel_ref_tuple_ref_5784_a7af0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_, rt::zeroed!(__Cr_tuple_ae173));
                }
                let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, sliced_string, SourceLocation::CurrentIfDebug());
                let is_bound_2768 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_5);
                if *is_bound_2768 {
                    let offset = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Smi>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_const_1055_6e6a1(receiver as *const Var<String_, Assembler_GraphVisitor_04bb>), &AccessBuilder::ForSlicedStringOffset());
                    Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(receiver as *mut Var<String_, Assembler_GraphVisitor_04bb>, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_const_1055_6e6a1(receiver as *const Var<String_, Assembler_GraphVisitor_04bb>), &AccessBuilder::ForSlicedStringParent()));
                    // Clamp accumulated offsets using 32-bit wrapping arithmetic to
                    // prevent out-of-sandbox reads under memory corruption (see
                    // b/519768343).
                    let position_32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(position as *const Var_Word64_acbe));
                    let new_position_32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_897f0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(position_32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, offset)));
                    Var_Word64_acbe::turboshaft_op_assign_ConstOrV_Word64_usize_8ae5b(position as *mut Var_Word64_acbe, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_73b37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, new_position_32)));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_LoopLabel_ref_tuple_ref_5784_a7af0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_, rt::zeroed!(__Cr_tuple_ae173));
                }
                let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, thin_string, SourceLocation::CurrentIfDebug());
                let is_bound_2783 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_6);
                if *is_bound_2783 {
                    Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(receiver as *mut Var<String_, Assembler_GraphVisitor_04bb>, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_const_1055_6e6a1(receiver as *const Var<String_, Assembler_GraphVisitor_04bb>), &AccessBuilder::ForThinStringActual()));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_LoopLabel_ref_tuple_ref_5784_a7af0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_, rt::zeroed!(__Cr_tuple_ae173));
                }
                let mut parts_7 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, runtime, SourceLocation::CurrentIfDebug());
                let is_bound_2789 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_7);
                if *is_bound_2789 {
                    let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallRuntime_StringCharCodeAt_V_Context_Arguments_ref_4065_32a05(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &runtime_StringCharCodeAt_Arguments { string: Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_String__String__const_1055_a7ddb(receiver as *const Var<String_, Assembler_GraphVisitor_04bb>), index: V_Number::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(position as *const Var_Word64_acbe))))) }));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(value));
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndLoop_LoopLabel_LoopLabel_ref_5702_bc978(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_);
                *run_loop_2644 = false;
            }
            let mut parts_8 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
            let result = get_1_bool_V_Word32(&raw mut parts_8);
            *result
        } else {
            Self::turboshaft_LoadSurrogatePairAt_V_String__OptionalV_Word64_V_Word64_UnicodeEnco_d09a0(
                this,
                string,
                OptionalV::<WordWithBits<64>>::new(),
                pos,
                unicode_encoding::UTF32,
            )
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringLength_V_String__e9ff5(
        this: *mut Self,
        string: V<String_>,
    ) -> V<WordWithBits<32>> {
        // TODO(dmercadier): Somewhere (maybe not here but instead in a new
        // SimplifiedOptimizationReducer?), constant fold StringLength(Constant).
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<
            WordWithBits<32>,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V::<Object>::new_T::<String_>(string),
            &AccessBuilder::ForStringLength(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTypedArrayLength_V_JSTypedArray_ElementsKind_387d2(
        this: *mut Self,
        typed_array: V<JSTypedArray>,
        elements_kind: ElementsKind,
    ) -> V<WordWithBits<64>> {
        // TODO(dmercadier): Somewhere (maybe not here but instead in a new
        // SimplifiedOptimizationReducer?), constant fold
        // TypedArrayLength(Constant).
        let byte_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSTypedArray>(typed_array), &AccessBuilder::ForJSTypedArrayByteLength());
        rt::check!(
            !IsRabGsabTypedArrayElementsKind(elements_kind),
            V8_Fatal,
            c"!IsRabGsabTypedArrayElementsKind(elements_kind)"
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_fe9bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(byte_length), ConstOrV_Word32_u32::new(ElementsKindToShiftSize(elements_kind) as u32))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringIndexOf_V_String__V_String__V_Smi_98345(
        this: *mut Self,
        string: V<String_>,
        search: V<String_>,
        position: V<Smi>,
    ) -> V<Smi> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_StringIndexOf_Arguments_ref_3881_ffc3c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_StringIndexOf_Arguments { s: string, search_string: search, start: position })
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringFromCodePointAt_V_String__V_Word64_8d61d(
        this: *mut Self,
        string: V<String_>,
        index: V<WordWithBits<64>>,
    ) -> V<String_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_StringFromCodePointAt_Arguments_ref_3881_f3ddf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_StringFromCodePointAt_Arguments { receiver: string, position: index })
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringToCaseIntl_V_String__V_LazyFrameState_V_Context_Kind_LazyD_e57b0(
        this: *mut Self,
        string: V<String_>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: StringToCaseIntlOp_Kind,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<String_> {
        if kind == string_to_case_intl_op_kind::kLower {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_StringToLowerCaseIntl_OptionalV_LazyFrameState_V_Context_Arguments_re_2f191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), context, &builtin_StringToLowerCaseIntl_Arguments { string }, lazy_deopt_on_throw)
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallRuntime_StringToUpperCaseIntl_OptionalV_LazyFrameState_V_Context_Arguments_re_c1200(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), context, &runtime_StringToUpperCaseIntl_Arguments { string }, lazy_deopt_on_throw)
        }
    }

    #[inline]
    pub unsafe fn turboshaft_CreateSubstring_V_String__V_Word32_V_Word32_7ea2d(
        this: *mut Self,
        string: V<String_>,
        start: V<WordWithBits<32>>,
        end: V<WordWithBits<32>>,
    ) -> V<String_> {
        rt::local!(done, turboshaft_Label_6dde7<String_>);
        turboshaft_Label_6dde7::<String_>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::local!(right_type, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_172b(right_type, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _right_type = rt::guard(right_type);
        rt::local!(single_char, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_172b(single_char, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _single_char = rt::guard(single_char);
        rt::local!(slow, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_172b(slow, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _slow = rt::guard(slow);
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<Object>::new_T::<String_>(string),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
        // Fast path for INTERNALIZED_ONE_BYTE_STRING_TYPE /
        // SEQ_ONE_BYTE_STRING_TYPE and length < Substring::kMinLength.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as u32)), branch_hint::kNone), right_type, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::SEQ_ONE_BYTE_STRING_TYPE as u32)), branch_hint::kNone), right_type, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_7cf7e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, slow, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, right_type, SourceLocation::CurrentIfDebug());
        {
            let length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(end), ConstOrV_Word32_u32::new_Word32(start));
            let mut length_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_117d8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f15d2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(length_ptr), ConstOrV_Word64_usize::new(SlicedString::kMinLength as usize)), branch_hint::kNone), slow, rt::zeroed!(__Cr_tuple_ae173));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4060e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(length_ptr), ConstOrV_Word64_usize::new(1)), branch_hint::kNone), single_char, rt::zeroed!(__Cr_tuple_ae173));
            // Calculate the allocation size: Header + Length * 1 (kOneByteSize),
            // aligned to kObjectAlignment.
            let mut size = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrConstant_isize_7fe73(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ObjectTraits_SeqOneByteString::kHeaderSize as isize)), ConstOrV_Word64_usize::new_Word64(length_ptr));
            // Align: (size + kObjectAlignmentMask) & ~kObjectAlignmentMask
            size = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_13d9c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrConstant_isize_7fe73(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, kObjectAlignment - 1)))), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrConstant_isize_7fe73(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, !(kObjectAlignment - 1))));
            let mut new_string = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_78a7d::<SeqOneByteString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), allocation_type::kYoung, kTaggedAligned);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccessTS_Object_Map_ref_V_Map_3288_133f5::<SeqOneByteString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut new_string, &AccessBuilderTS::ForMap(kMapWriteBarrier), AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_SeqOneByteStringMapConstant_a0fa9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_T_ConstOrV_Word32_u32_3288_ce3f3::<SeqOneByteString, Name>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut new_string, &AccessBuilderTS::ForNameRawHashField(), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Name::kEmptyHashField)));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_T_ConstOrV_Word32_u32_3288_ce3f3::<SeqOneByteString, String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut new_string, &AccessBuilderTS::ForStringLength(), ConstOrV_Word32_u32::new_Word32(length));
            let access = AccessBuilderTS::ForSeqOneByteStringCharacter();
            let start_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(start));
            rt::local!(index, ScopedVar_Word64_a8e5);
            ScopedVar_Word64_a8e5::ctor_MachineLoweringReducer_636c_ptr_ConstOrV_Word64(
                index,
                this,
                ConstOrV_Word64_usize::new(0),
            );
            let _index = rt::guard(index);
            // TODO(marja): Loop 4 bytes at once.
            {
                rt::local!(parts_2, tuple_bool_LoopLabel_Label);
                {
                    rt::temp!(t_5, __Cr_function_fn_f9fd1);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_While_function_fn_c8d25(parts_2, &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, {
                        __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_68191(t_5.p(), MachineLoweringReducer_CreateSubstring_Lambda_2904::<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb> { this_: this, index, length_ptr: &raw mut length_ptr });
                        t_5.live()
                    });
                }
                let _parts = rt::guard(parts_2);
                let run_loop_2904 = get_0_bool_LoopLabel_Label(parts_2);
                let loop_header_xx = get_1_bool_LoopLabel_Label(parts_2);
                let loop_exit_xx = get_2_bool_LoopLabel_Label(parts_2);
                while *run_loop_2904 {
                    let char_code = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadNonArrayBufferElement_T_ElementAccess_ref_V_Word64_3384_42755::<String_, WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, string, &AccessBuilder::ForSeqOneByteStringCharacter(), AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(index as *const Var_Word64_acbe), ConstOrV_Word64_usize::new_Word64(start_ptr)));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeElement_T_T_ConstOrV_Word64_usize_V_Word32_3417_e933b::<SeqOneByteString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut new_string, &raw const access, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(index as *const Var_Word64_acbe), char_code);
                    Var_Word64_acbe::turboshaft_op_assign_ConstOrV_Word64_usize_8ae5b(index as *mut Var_Word64_acbe, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(index as *const Var_Word64_acbe), ConstOrV_Word64_usize::new(1))));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_771cb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_header_xx, loop_exit_xx);
                    *run_loop_2904 = false;
                }
            }
            // Padding must be zeroed.
            let mut payload_size = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrSub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_3bf8d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrConstant_isize_7fe73(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, access.header_size as isize)));
            {
                rt::local!(parts_3, tuple_bool_LoopLabel_Label);
                {
                    rt::temp!(t_6, __Cr_function_fn_f9fd1);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_While_function_fn_c8d25(parts_3, &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, {
                        __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_1ff93(t_6.p(), MachineLoweringReducer_CreateSubstring_Lambda_2915::<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb> { this_: this, index, payload_size: &raw mut payload_size });
                        t_6.live()
                    });
                }
                let _parts_2 = rt::guard(parts_3);
                let run_loop_2915 = get_0_bool_LoopLabel_Label(parts_3);
                let loop_header_xx = get_1_bool_LoopLabel_Label(parts_3);
                let loop_exit_xx = get_2_bool_LoopLabel_Label(parts_3);
                while *run_loop_2915 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeElement_T_T_ConstOrV_Word64_usize_V_Word32_3417_e933b::<SeqOneByteString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut new_string, &raw const access, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(index as *const Var_Word64_acbe), AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, 0));
                    Var_Word64_acbe::turboshaft_op_assign_ConstOrV_Word64_usize_8ae5b(index as *mut Var_Word64_acbe, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(index as *const Var_Word64_acbe), ConstOrV_Word64_usize::new(1))));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_771cb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_header_xx, loop_exit_xx);
                    *run_loop_2915 = false;
                }
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<
                String_,
            >(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_128eb::<SeqOneByteString>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_5b2e>,
                >::FinishInitialization::<
                    SeqOneByteString,
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    &raw mut new_string,
                )),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, single_char, SourceLocation::CurrentIfDebug());
        let start_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(start));
        let char_code = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadNonArrayBufferElement_T_ElementAccess_ref_V_Word64_3384_42755::<String_, WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, string, &AccessBuilder::ForSeqOneByteStringCharacter(), start_ptr);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<
            String_,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(
                Self::turboshaft_StringFromSingleCharCode_V_Word32_414e6(this, char_code),
            ),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, slow, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_StringSubstring_Arguments_ref_3881_07c3e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_StringSubstring_Arguments { string, from: AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(start)), to: AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(end)) })));
        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_String__Label_String__ref_SourceLocation_5684_40d84(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_String_(&raw mut parts_6);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringSubstring_V_String__V_Word32_V_Word32_aa4f4(
        this: *mut Self,
        string: V<String_>,
        start: V<WordWithBits<32>>,
        end: V<WordWithBits<32>>,
    ) -> V<String_> {
        let s = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(start));
        let e = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(end));
        // TODO(marja): This can be replaced with CreateSubstring too, but we need
        // bounds checking outside.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_StringSubstring_Arguments_ref_3881_07c3e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_StringSubstring_Arguments { string, from: s, to: e })
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringSlice_V_String__V_Word32_V_Word32_16e71(
        this: *mut Self,
        string: V<String_>,
        start: V<WordWithBits<32>>,
        end: V<WordWithBits<32>>,
    ) -> V<String_> {
        let length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StringLength_V_String__3248a(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            string,
        );
        // Avoid negating `start` and `end`, so that INT32_MIN is handled correctly.

        let mut relative_start = ScopedVar_Word32_8461::turboshaft_new_MachineLoweringReducer_636c_ptr_36ee7(this);
        let _relative_start = rt::guard(&raw mut relative_start);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(start), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Word32_3e0d::turboshaft_op_assign_ConstOrV_Word32_u32_0f762(&raw mut relative_start.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_897f0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length), ConstOrV_Word32_u32::new_Word32(start))));
                    Var_Word32_3e0d::turboshaft_op_assign_ConstOrV_Word32_u32_0f762(&raw mut relative_start.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_9c194(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word32_3e0d::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_10ae5(&raw const relative_start.base), ConstOrV_Word32_u32::new(0))), ConstOrV_Word32_u32::new(0), Var_Word32_3e0d::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_10ae5(&raw const relative_start.base))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Word32_3e0d::turboshaft_op_assign_ConstOrV_Word32_u32_0f762(&raw mut relative_start.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_9c194(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(start), ConstOrV_Word32_u32::new_Word32(length))), ConstOrV_Word32_u32::new_Word32(start), ConstOrV_Word32_u32::new_Word32(length))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut relative_end = ScopedVar_Word32_8461::turboshaft_new_MachineLoweringReducer_636c_ptr_36ee7(this);
        let _relative_end = rt::guard(&raw mut relative_end);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(end), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Word32_3e0d::turboshaft_op_assign_ConstOrV_Word32_u32_0f762(&raw mut relative_end.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_897f0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length), ConstOrV_Word32_u32::new_Word32(end))));
                    Var_Word32_3e0d::turboshaft_op_assign_ConstOrV_Word32_u32_0f762(&raw mut relative_end.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_9c194(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word32_3e0d::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_10ae5(&raw const relative_end.base), ConstOrV_Word32_u32::new(0))), ConstOrV_Word32_u32::new(0), Var_Word32_3e0d::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_10ae5(&raw const relative_end.base))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Word32_3e0d::turboshaft_op_assign_ConstOrV_Word32_u32_0f762(&raw mut relative_end.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_9c194(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d7caa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(end), ConstOrV_Word32_u32::new_Word32(length))), ConstOrV_Word32_u32::new_Word32(end), ConstOrV_Word32_u32::new_Word32(length))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        // substring() and slice() handle end < start differently; return empty here
        // if end <= start.
        let mut result =
            ScopedVar::<String_, Assembler_GraphVisitor_04bb>::turboshaft_new_MachineLoweringReducer_636c_ptr_72f0a(
                this,
            );
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d7caa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word32_3e0d::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_10ae5(&raw const relative_end.base), Var_Word32_3e0d::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_10ae5(&raw const relative_start.base)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(&raw mut result.base, V::<String_>::new_T::<InternalizedString>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<InternalizedString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_empty_string_2ea47((*this).factory_ as *mut FactoryBase<Factory>))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(
                        &raw mut result.base,
                        Self::turboshaft_CreateSubstring_V_String__V_Word32_V_Word32_7ea2d(
                            this,
                            string,
                            Var_Word32_3e0d::turboshaft_to_V_Word32_Word32_const_1055_e82f9(
                                &raw const relative_start.base,
                            ),
                            Var_Word32_3e0d::turboshaft_to_V_Word32_Word32_const_1055_e82f9(
                                &raw const relative_end.base,
                            ),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var::<String_, Assembler_GraphVisitor_04bb>::turboshaft_to_V_String__String__const_1055_a7ddb(
            &raw const result.base,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringConcat_V_Smi_V_String__V_String__b4f20(
        this: *mut Self,
        length: V<Smi>,
        left: V<String_>,
        right: V<String_>,
    ) -> V<String_> {
        // TODO(nicohartmann@): Port StringBuilder once it is stable.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_StringAdd_NoMapCheck_V_Context_Arguments_ref_3900_5352e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &builtin_StringAdd_NoMapCheck_Arguments { left, right })
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringComparison_V_String__V_String__Kind_c75b0(
        this: *mut Self,
        left: V<String_>,
        right: V<String_>,
        kind: StringComparisonOp_Kind,
    ) -> V<Boolean> {
        match kind {
            string_comparison_op_kind::kEqual => {
                rt::local!(done, turboshaft_Label_6dde7<Boolean>);
                turboshaft_Label_6dde7::<Boolean>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                let _done = rt::guard(done);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<String_>(left), V::<MaybeObject>::new_T::<String_>(right)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<True>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<True>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_true_value_175bd((*this).factory_ as *mut FactoryBase<Factory>))));
                Self::turboshaft_GenerateStringEqualBuiltinCall_V_String__V_String__Label_Boolean_ptr_a847d(this, left, right, done);
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Boolean_Label_Boolean_ref_SourceLocation_5684_85839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Boolean(&raw mut parts);
                return *result;
            }
            string_comparison_op_kind::kLessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_Arguments_ref_3881_6c0df::<78, { builtin_StringComparison::<78>::turboshaft_kFunction_c8596 }>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_StringComparison_Arguments::<78> { left, right }),
            string_comparison_op_kind::kLessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_Arguments_ref_3881_6c0df::<79, { builtin_StringComparison::<79>::turboshaft_kFunction_eeead }>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_StringComparison_Arguments::<79> { left, right }),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStringOrOddballStrictEqual_V_HeapObject_V_HeapObject_e52dd(
        this: *mut Self,
        left: V<HeapObject>,
        right: V<HeapObject>,
    ) -> V<Boolean> {
        rt::local!(done, turboshaft_Label_6dde7<Boolean>);
        turboshaft_Label_6dde7::<Boolean>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<HeapObject>(left), V::<MaybeObject>::new_T::<HeapObject>(right)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<True>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<True>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_true_value_175bd((*this).factory_ as *mut FactoryBase<Factory>))));
        // This code is only used for strict equality. If either left or right
        // is not a string, then they must be non-equal (they cannot be the
        // same oddball, since that was checked above).

        let left_map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<Object>::new_T::<HeapObject>(left),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        let left_instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                left_map,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_instance_type), ConstOrV_Word32_u32::new(instance_types::ODDBALL_TYPE as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<False>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<False>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_false_value_4ebcb((*this).factory_ as *mut FactoryBase<Factory>))));
        let right_map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<Object>::new_T::<HeapObject>(right),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        let right_instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                right_map,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right_instance_type), ConstOrV_Word32_u32::new(instance_types::ODDBALL_TYPE as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<False>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<False>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_false_value_4ebcb((*this).factory_ as *mut FactoryBase<Factory>))));
        Self::turboshaft_GenerateStringEqualBuiltinCall_V_String__V_String__Label_Boolean_ptr_a847d(
            this,
            V::<String_>::Cast_T::<HeapObject>(left),
            V::<String_>::Cast_T::<HeapObject>(right),
            done,
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Boolean_Label_Boolean_ref_SourceLocation_5684_85839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Boolean(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_TryGenerateShortConstantStringEqual_V_String__V_String__Label_Boolean_ptr_408a0(
        this: *mut Self,
        mut left: V<String_>,
        mut right: V<String_>,
        done: *mut turboshaft_Label_6dde7<Boolean>,
    ) {
        let max_inline_length = (*v8_flags.p()).turboshaft_max_inline_string_equal_length.to_u32();
        if max_inline_length == 0 {
            return;
        }
        let left_cst =
            Operation::turboshaft_TryCast_const_1024_ea395::<
                ConstantOp,
                { turboshaft_mask_dc9b0 },
                { OpMaskT_ConstantOp_9d80::turboshaft_value_a722d },
            >(Assembler_GraphVisitor_04bb::Get(Self::Asm::<Assembler_GraphVisitor_04bb>(this), left.base));
        let right_cst =
            Operation::turboshaft_TryCast_const_1024_ea395::<
                ConstantOp,
                { turboshaft_mask_dc9b0 },
                { OpMaskT_ConstantOp_9d80::turboshaft_value_a722d },
            >(Assembler_GraphVisitor_04bb::Get(Self::Asm::<Assembler_GraphVisitor_04bb>(this), right.base));
        if !left_cst.is_null() == !right_cst.is_null() {
            return;
        }
        let cst: *const ConstantOp = if !left_cst.is_null() { left_cst } else { right_cst };
        let mut other = *if !left_cst.is_null() { &raw mut right } else { &raw mut left };
        rt::local!(unpark, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(unpark, (*this).broker_, true);
        let _unpark = rt::guard(unpark);
        let ref_ = MakeRef_HeapObject((*this).broker_, ConstantOp::handle(cst));
        // Only InternalizedStrings are safe to read on a background thread:
        // non-internalized strings can be converted in-place to ThinStrings or
        // externalized on the main thread without holding
        // internalized_string_access.
        if !ObjectRef::IsInternalizedString(&raw const ref_.base) {
            return;
        }
        let str_ = ObjectRef::AsString(&raw const ref_.base);
        if !StringRef::IsOneByteRepresentation(&raw const str_) {
            return;
        }
        let length = StringRef::length(&raw const str_);
        if length == 0 || length > max_inline_length {
            return;
        }
        // If {other} is not a SeqOneByteString, fall through to the StringEqual
        // builtin call in the caller.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(Self::turboshaft_IsSeqOneByteStringMap_V_Map_f4177(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(other), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let mut chunk_size = (kSystemPointerSize as u32).min(bit_floor_u32(length));
                    let mut mem_rep: MemoryRepresentation = match chunk_size {
                        1 => MemoryRepresentation::Uint8(),
                        2 => MemoryRepresentation::Uint16(),
                        4 => MemoryRepresentation::Uint32(),
                        8 => MemoryRepresentation::Uint64(),
                        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
                    };
                    let mut word_rep =
                        WordRepresentation::new_RegisterRepresentation(mem_rep.ToRegisterRepresentation());
                    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                    rt::local!(access_guard, SharedStringAccessGuardIfNeeded);
                    SharedStringAccessGuardIfNeeded::ctor_Tagged_String__LocalIsolate_ptr(
                        access_guard,
                        StringRef::object(&raw const str_).internal_op_deref_const_a21ff(),
                        JSHeapBroker::local_isolate((*this).broker_),
                    );
                    let _access_guard = rt::guard(access_guard);
                    let mut chars: base_Vector_d161b<u8> = {
                        let mut t_1 = rt::room!(String__FlatContent);
                        String_::GetFlatContent_SharedStringAccessGuardIfNeeded_ref(
                            &raw mut t_1,
                            StringRef::object(&raw const str_).internal_op_arrow_const_e867b().op_arrow(),
                            &raw const no_gc,
                            access_guard,
                        );
                        String__FlatContent::ToOneByteVector(&raw mut t_1)
                    };
                    let mut load_chunk = MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3101::<
                        EmitProjectionReducer_4497,
                    > {
                        this_: this,
                        other: &raw mut other,
                        mem_rep: &raw mut mem_rep,
                    };
                    let mut expected_chunk = MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3105::<
                        EmitProjectionReducer_4497,
                    > {
                        chunk_size: &raw mut chunk_size,
                        chars: &raw mut chars,
                        this_: this,
                        word_rep: &raw mut word_rep,
                    };
                    let difference = MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3125::<
                        EmitProjectionReducer_4497,
                    > {
                        this_: this,
                        load_chunk: &raw mut load_chunk,
                        expected_chunk: &raw mut expected_chunk,
                        word_rep: &raw mut word_rep,
                    };
                    let is_equal: V<WordWithBits<32>> = if length == chunk_size {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_7e98a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Any>::new_T::<Word>(MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3101::<EmitProjectionReducer_4497>::turboshaft_call_u32_const_dd3ca(&raw const load_chunk, 0)), V::<Any>::new_T::<Word>(MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3105::<EmitProjectionReducer_4497>::turboshaft_call_u32_const_d34a3(&raw const expected_chunk, 0)), word_rep.base)
                    } else {
                        // The final load overlaps the previous one when length is not a
                        // multiple of chunk_size.
                        let mut diff =
                            MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3125::<
                                EmitProjectionReducer_4497,
                            >::turboshaft_call_u32_const_27179(&raw const difference, 0);
                        let mut offset = chunk_size;
                        while offset.wrapping_add(chunk_size) < length {
                            diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordBitwiseOr_V_Word_V_Word_WordRepresentation_b9a61(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, diff, MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3125::<EmitProjectionReducer_4497>::turboshaft_call_u32_const_27179(&raw const difference, offset), word_rep);
                            offset = offset.wrapping_add(chunk_size);
                        }
                        diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordBitwiseOr_V_Word_V_Word_WordRepresentation_b9a61(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, diff, MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3125::<EmitProjectionReducer_4497>::turboshaft_call_u32_const_27179(&raw const difference, length.wrapping_sub(chunk_size)), word_rep);
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_7e98a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Any>::new_T::<Word>(diff), V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordConstant_usize_WordRepresentation_659ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, 0, word_rep)), word_rep.base)
                    };
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(is_equal, branch_hint::kNone), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<True>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<True>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_true_value_175bd((*this).factory_ as *mut FactoryBase<Factory>))));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<False>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<False>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_false_value_4ebcb((*this).factory_ as *mut FactoryBase<Factory>))));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_GenerateStringEqualBuiltinCall_V_String__V_String__Label_Boolean_ptr_a847d(
        this: *mut Self,
        left: V<String_>,
        right: V<String_>,
        done: *mut turboshaft_Label_6dde7<Boolean>,
    ) {
        let left_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(left), &AccessBuilder::ForStringLength());
        let right_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(right), &AccessBuilder::ForStringLength());
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_length), ConstOrV_Word32_u32::new_Word32(right_length)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Self::turboshaft_TryGenerateShortConstantStringEqual_V_String__V_String__Label_Boolean_ptr_408a0(
                        this, left, right, done,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_StringEqual_Arguments_ref_3881_4da9b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_StringEqual_Arguments { left, right, length: AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_length)) })));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Boolean>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<False>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<False>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_false_value_4ebcb((*this).factory_ as *mut FactoryBase<Factory>))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    /// Inlines the ASCII fast path of String.prototype.localeCompare:
    ///   1. Bail unless both inputs are SeqOneByteString.
    ///   2. Pointer-eq receiver/arg -> 0 (after the type guards, so
    ///      localeCompare.call(null, null) still throws TypeError).
    ///   3. Byte-equality prefix loop, restricted to ASCII (<128); min length
    ///      capped at Intl::kInlineLocaleCompareMaxMinLength.
    ///   4. At first differing byte: lookup L1 collation weight; bail if
    ///      either weight is 0 or weights tie; else return sign(left - right).
    ///   5. Equal prefix with equal lengths -> 0; with unequal lengths -> bail.
    #[inline]
    pub unsafe fn turboshaft_ReduceStringLocaleCompareIntl_V_JSFunction_V_Object_V_Object_V_Union_String___d261e(
        this: *mut Self,
        mut locale_compare_fn: V<JSFunction>,
        mut receiver: V<Object>,
        mut compare_str: V<Object>,
        mut locales: V_Union_String__Undefined,
        mut frame_state: V<LazyFrameState>,
        mut context: V<Context>,
        mut lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Smi> {
        // A constant operand whose map is outside the SeqOneByteString map set can
        // never reach the fast path: no string transition enters that set, so the
        // check below is statically false and the whole inline is dead.
        let can_be_seq_one_byte =
            MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3190::<EmitProjectionReducer_4497> {
                this_: this,
            };
        let always_bail = !MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3190::<EmitProjectionReducer_4497>::turboshaft_call_V_Object_const_004e5(&raw const can_be_seq_one_byte, receiver) || !MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3190::<EmitProjectionReducer_4497>::turboshaft_call_V_Object_const_004e5(&raw const can_be_seq_one_byte, compare_str);
        rt::local!(done, turboshaft_Label_6dde7<Smi>);
        turboshaft_Label_6dde7::<Smi>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::local!(bailout, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_172b(bailout, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _bailout = rt::guard(bailout);
        rt::local!(weight_compare, Label_Word32_Word32);
        Label_Word32_Word32::ctor_31b3(weight_compare, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _weight_compare = rt::guard(weight_compare);
        let emit_bailout =
            MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3207::<EmitProjectionReducer_4497> {
                this_: this,
                frame_state: &raw mut frame_state,
                context: &raw mut context,
                locale_compare_fn: &raw mut locale_compare_fn,
                receiver: &raw mut receiver,
                compare_str: &raw mut compare_str,
                locales: &raw mut locales,
                lazy_deopt_on_throw: &raw mut lazy_deopt_on_throw,
            };
        if always_bail {
            return MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3207::<EmitProjectionReducer_4497>::turboshaft_call_const_241f4(&raw const emit_bailout);
        }
        // Both inputs must be SeqOneByteString. This has to be re-checked at
        // runtime even for constants: a string can be thinned, externalized,
        // internalized or shared in place after this code is compiled, and the
        // first two shrink the object while String::length keeps its old value.
        let check_seq_1byte =
            MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3223::<EmitProjectionReducer_4497> {
                this_: this,
                bailout,
            };
        MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3223::<EmitProjectionReducer_4497>::turboshaft_call_V_Object_const_b6cef(&raw const check_seq_1byte, receiver);
        MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3223::<EmitProjectionReducer_4497>::turboshaft_call_V_Object_const_b6cef(&raw const check_seq_1byte, compare_str);
        // Pointer-eq receiver/arg -> 0. Done after the type guards so a
        // non-string receiver passed via .call falls through to the bailout
        // (which lets the builtin invoke the original localeCompare and surface
        // the right TypeError).
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Smi_ConditionWithHint_Label_Smi_ref_tuple_ConstOrV__e3d17(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(receiver), V::<MaybeObject>::new_T::<Object>(compare_str)), branch_hint::kNone), done, &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_SmiConstant_Tagged_Smi_98f91(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Smi::FromInt(0))));
        let left = V::<String_>::Cast_T::<Object>(receiver);
        let right = V::<String_>::Cast_T::<Object>(compare_str);
        let left_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(left), &AccessBuilder::ForStringLength());
        let right_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(right), &AccessBuilder::ForStringLength());
        // The prefix loop runs to min(left_length, right_length). It still has
        // value for unequal-length strings: when a byte in the common prefix
        // differs we return via L1 weights without a stub call.
        let min_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_9c194(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right_length), ConstOrV_Word32_u32::new_Word32(left_length))), ConstOrV_Word32_u32::new_Word32(right_length), ConstOrV_Word32_u32::new_Word32(left_length));
        // Cap the inlined prefix to bound the cost of fast-path-then-bail (the
        // builtin restarts from index 0).
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(Intl::kInlineLocaleCompareMaxMinLength as u32), ConstOrV_Word32_u32::new_Word32(min_length)), branch_hint::kNone), bailout, rt::zeroed!(__Cr_tuple_ae173));
        let mut min_length_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(min_length));
        {
            rt::local!(i, ScopedVar_Word64_a8e5);
            ScopedVar_Word64_a8e5::ctor_MachineLoweringReducer_636c_ptr_ConstOrV_Word64(
                i,
                this,
                ConstOrV_Word64_usize::new(0),
            );
            let _i = rt::guard(i);
            {
                rt::local!(parts, tuple_bool_LoopLabel_Label);
                {
                    rt::temp!(t_2, __Cr_function_fn_f9fd1);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_While_function_fn_c8d25(parts, &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, {
                        __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_613b1(t_2.p(), MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3259::<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb> { this_: this, i, min_length_ptr: &raw mut min_length_ptr });
                        t_2.live()
                    });
                }
                let _parts = rt::guard(parts);
                let run_loop_3259 = get_0_bool_LoopLabel_Label(parts);
                let loop_header_xx = get_1_bool_LoopLabel_Label(parts);
                let loop_exit_xx = get_2_bool_LoopLabel_Label(parts);
                while *run_loop_3259 {
                    let lc = Self::turboshaft_LoadFromSeqOneByteString_V_Object_V_Word64_aa7e6(
                        this,
                        V::<Object>::new_T::<String_>(left),
                        Var_Word64_acbe::turboshaft_to_V_Word64_Word64_const_1055_65315(i as *const Var_Word64_acbe),
                    );
                    let rc = Self::turboshaft_LoadFromSeqOneByteString_V_Object_V_Word64_aa7e6(
                        this,
                        V::<Object>::new_T::<String_>(right),
                        Var_Word64_acbe::turboshaft_to_V_Word64_Word64_const_1055_65315(i as *const Var_Word64_acbe),
                    );
                    // If bytes differ, lookup L1 weights.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_Word32_ConditionWithHint_Label_Word32_Word32_ref_tuple_0d17f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(lc), ConstOrV_Word32_u32::new_Word32(rc)), branch_hint::kNone), weight_compare, &tuple_c903::new_V_Word32_ref_V_Word32_ref_0(lc, rc));
                    // Bytes equal but >=128: contraction with the next char is possible,
                    // so bail. Sound because kCollationWeightsL1[i] == 0 for i >= 128
                    // (see static_assert in src/objects/intl-objects.cc).
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_937c0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(127), ConstOrV_Word32_u32::new_Word32(lc)), branch_hint::kNone), bailout, rt::zeroed!(__Cr_tuple_ae173));
                    Var_Word64_acbe::turboshaft_op_assign_ConstOrV_Word64_usize_8ae5b(i as *mut Var_Word64_acbe, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f(i as *const Var_Word64_acbe), ConstOrV_Word64_usize::new(1))));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_771cb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_header_xx, loop_exit_xx);
                    *run_loop_3259 = false;
                }
            }
        }
        // Equal prefix. Equal lengths -> 0; else bail so the builtin can check
        // ignorable trailing chars (combining marks etc).
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Smi_ConditionWithHint_Label_Smi_ref_tuple_ConstOrV__e3d17(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_length), ConstOrV_Word32_u32::new_Word32(right_length)), branch_hint::kNone), done, &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_SmiConstant_Tagged_Smi_98f91(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Smi::FromInt(0))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_7cf7e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, bailout, rt::zeroed!(__Cr_tuple_ae173));
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Word32_Label_Word32_Word32_ref_SourceLocation_5684_7d14f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, weight_compare, SourceLocation::CurrentIfDebug());
        let lc = get_1_bool_V_Word32_V_Word32(&raw mut parts_2);
        let rc = get_2_bool_V_Word32_V_Word32(&raw mut parts_2);
        let l1_base = V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ExternalConstant_ExternalReference_caa71(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ExternalReference::intl_ascii_collation_weights_l1(),
            ),
        );
        let lw = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, l1_base.base, OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*lc)).base), LoadOp_Kind::RawAligned(), MemoryRepresentation::Uint8(), 0, 0));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(lw), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), bailout, rt::zeroed!(__Cr_tuple_ae173));
        let rw = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, l1_base.base, OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(*rc)).base), LoadOp_Kind::RawAligned(), MemoryRepresentation::Uint8(), 0, 0));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(rw), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), bailout, rt::zeroed!(__Cr_tuple_ae173));
        // In case of L1 tie (e.g. 'a' vs 'A'): bail so the builtin breaks
        // the tie via L3.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(lw), ConstOrV_Word32_u32::new_Word32(rw)), branch_hint::kNone), bailout, rt::zeroed!(__Cr_tuple_ae173));
        let sign = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_9c194(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_937c0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(lw), ConstOrV_Word32_u32::new_Word32(rw))), ConstOrV_Word32_u32::new(u32::MAX), ConstOrV_Word32_u32::new(1));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Smi_Label_Smi_ref_tuple_ConstOrV_Smi_Tagged_Smi_ref_37765(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(sign))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, bailout, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Smi_Label_Smi_ref_tuple_ConstOrV_Smi_Tagged_Smi_ref_37765(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_ref(MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3207::<EmitProjectionReducer_4497>::turboshaft_call_const_241f4(&raw const emit_bailout)));
        let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Smi_Label_Smi_ref_SourceLocation_5684_6aa20(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Smi(&raw mut parts_4);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceArgumentsLength_Kind_i32_5d9eb(
        this: *mut Self,
        kind: ArgumentsLengthOp_Kind,
        formal_parameter_count: i32,
    ) -> V<Smi> {
        let count = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_0aa9e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_FramePointer_9688a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base).base, StandardFrameConstants::kArgCOffset, MemoryRepresentation::UintPtr()));
        let arguments_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrSub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_3bf8d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(count), ConstOrV_Word64_usize::new(kJSArgcReceiverSlots as usize));
        if kind == arguments_length_op_kind::kArguments {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(arguments_length))))
        } else {
            let rest_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrSub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_3bf8d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(arguments_length), ConstOrV_Word64_usize::new(formal_parameter_count as usize));
            rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
            turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                done,
                this,
                kUnknown,
                SourceLocation::CurrentIfDebug(),
            );
            let _done = rt::guard(done);
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f15d2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(rest_length), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::__Cr_new_i32_0_i32_ref_617_be645(0));
                    } else if iteration == 1
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_1d341(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(rest_length));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
            let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_8409d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
            let value = get_1_bool_V_Word64_1102(&raw mut parts);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(*value))))
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceNewArgumentsElements_V_Smi_CreateArgumentsType_i32_3c4fe(
        this: *mut Self,
        arguments_count: V<Smi>,
        type_: CreateArgumentsType,
        formal_parameter_count: i32,
    ) -> V<Object> {
        let frame = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_FramePointer_9688a(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        let p_count = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrConstant_isize_7fe73(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            formal_parameter_count as isize,
        );
        match type_ {
            create_arguments_type::kMappedArguments => return V::<Object>::new_T::<FixedArray>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_Arguments_ref_3881_4742f::<
                    1412,
                    { builtin_NewArgumentsElements::<1412>::turboshaft_kFunction_5e0e5 },
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    &builtin_NewArgumentsElements_Arguments::<1412> {
                        frame,
                        formal_parameter_count: p_count,
                        arguments_count,
                    },
                ),
            ),
            create_arguments_type::kUnmappedArguments => return V::<Object>::new_T::<FixedArray>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_Arguments_ref_3881_4742f::<
                    1413,
                    { builtin_NewArgumentsElements::<1413>::turboshaft_kFunction_f72a7 },
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    &builtin_NewArgumentsElements_Arguments::<1413> {
                        frame,
                        formal_parameter_count: p_count,
                        arguments_count,
                    },
                ),
            ),
            create_arguments_type::kRestParameter => return V::<Object>::new_T::<FixedArray>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_Arguments_ref_3881_4742f::<
                    1414,
                    { builtin_NewArgumentsElements::<1414>::turboshaft_kFunction_c8e33 },
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    &builtin_NewArgumentsElements_Arguments::<1414> {
                        frame,
                        formal_parameter_count: p_count,
                        arguments_count,
                    },
                ),
            ),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadTypedElement_OpIndex_V_Object_V_Word64_V_Word64_ExternalArra_99962(
        this: *mut Self,
        buffer: OpIndex,
        base: V<Object>,
        external: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        array_type: ExternalArrayType,
    ) -> V<Any> {
        let data_ptr = Self::turboshaft_BuildTypedArrayDataPointer_V_Object_V_Word64_85afc(this, base, external);
        // Perform the actual typed element access.
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadArrayBufferElement_Any_Word64_V_Word64_ElementAccess_ref_V_Word64_3377_9785e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, data_ptr, &AccessBuilder::ForTypedArrayElement(array_type, true), index);
        // We need to keep the {buffer} alive so that the GC will not release the
        // ArrayBuffer (if there's any) as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Retain_V_Object_fd170(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V::<Object>::new_OpIndex(buffer),
        );
        result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadStackArgument_V_Word64_V_Word64_469fb(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
    ) -> V<Object> {
        let offset = CommonFrameConstants::kFixedFrameSizeAboveFp - kSystemPointerSize;
        V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, base.base, OptionalOpIndex::new_OpIndex(index.base), LoadOp_Kind::RawAligned(), MemoryRepresentation::AnyTagged(), offset, kSystemPointerSizeLog2 as u8))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStoreTypedElement_OpIndex_V_Object_V_Word64_V_Word64_V_Any_Extern_eb84a(
        this: *mut Self,
        buffer: OpIndex,
        base: V<Object>,
        external: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        value: V<Any>,
        array_type: ExternalArrayType,
    ) -> V<None_> {
        let data_ptr = Self::turboshaft_BuildTypedArrayDataPointer_V_Object_V_Word64_85afc(this, base, external);
        // Perform the actual typed element access.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreArrayBufferElement_Word64_V_Word64_ElementAccess_ref_V_Word64_V_Any_3396_2626d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, data_ptr, &AccessBuilder::ForTypedArrayElement(array_type, true), index, value);
        // We need to keep the {buffer} alive so that the GC will not release the
        // ArrayBuffer (if there's any) as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Retain_V_Object_fd170(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V::<Object>::new_OpIndex(buffer),
        );
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTransitionAndStoreArrayElement_V_JSArray_V_Word64_OpIndex_Kind_MaybeHandle_Map_10481(
        this: *mut Self,
        array: V<JSArray>,
        index: V<WordWithBits<64>>,
        value: OpIndex,
        kind: TransitionAndStoreArrayElementOp_Kind,
        fast_map: MaybeHandle<Map>,
        double_map: MaybeHandle<Map>,
    ) -> V<None_> {
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<Object>::new_T::<JSArray>(array),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        let bitfield2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map), &AccessBuilder::ForMapBitField2());
        let elements_kind = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_643f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield2), ConstOrV_Word32_u32::new(BitField_ElementsKind_2_6_u8::base_kMask_02778 as u32))), ConstOrV_Word32_u32::new(base_kShift_e82a8 as u32));
        match kind {
            transition_and_store_array_element_op_kind::kElement => {
                // Possibly transition array based on input and store.
                //
                //   -- TRANSITION PHASE -----------------
                //   kind = ElementsKind(array)
                //   if value is not smi {
                //     if kind == HOLEY_SMI_ELEMENTS {
                //       if value is heap number {
                //         Transition array to HOLEY_DOUBLE_ELEMENTS
                //         kind = HOLEY_DOUBLE_ELEMENTS
                //       } else {
                //         Transition array to HOLEY_ELEMENTS
                //         kind = HOLEY_ELEMENTS
                //       }
                //     } else if kind == HOLEY_DOUBLE_ELEMENTS {
                //       if value is not heap number {
                //         Transition array to HOLEY_ELEMENTS
                //         kind = HOLEY_ELEMENTS
                //       }
                //     }
                //   }
                //
                //   -- STORE PHASE ----------------------
                //   [make sure {kind} is up-to-date]
                //   if kind == HOLEY_DOUBLE_ELEMENTS {
                //     if value is smi {
                //       float_value = convert smi to float
                //       Store array[index] = float_value
                //     } else {
                //       float_value = value
                //       Store array[index] = float_value
                //     }
                //   } else {
                //     // kind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS
                //     Store array[index] = value
                //   }
                //
                rt::local!(do_store, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
                    do_store,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _do_store = rt::guard(do_store);
                // We can store a smi anywhere.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(value)), branch_hint::kNone), do_store, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(elements_kind));
                // {value} is a HeapObject.
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(HOLEY_SMI_ELEMENTS as u32), ConstOrV_Word32_u32::new_Word32(elements_kind)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_DOUBLE_ELEMENTS
                            // or to HOLEY_ELEMENTS.
                            let value_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(value), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                            {
                                let mut state = rt::room!(
                                    AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                                );
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(value_map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // {value} is a HeapNumber.
                                        Self::turboshaft_TransitionElementsTo_V_JSArray_ElementsKind_ElementsKind_Handle_Map_dae6d(this, array, HOLEY_SMI_ELEMENTS, HOLEY_DOUBLE_ELEMENTS, double_map.ToHandleChecked());
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, do_store, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_ElementsKind_0(HOLEY_DOUBLE_ELEMENTS));
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        Self::turboshaft_TransitionElementsTo_V_JSArray_ElementsKind_ElementsKind_Handle_Map_dae6d(this, array, HOLEY_SMI_ELEMENTS, HOLEY_ELEMENTS, fast_map.ToHandleChecked());
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, do_store, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_ElementsKind_0(HOLEY_ELEMENTS));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration = iteration.wrapping_add(1);
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(HOLEY_ELEMENTS as u32), ConstOrV_Word32_u32::new_Word32(elements_kind)), branch_hint::kTrue), do_store, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(elements_kind));
                // We have double elements kind. Only a HeapNumber can be stored
                // without effecting a transition.
                let value_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(value), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(value_map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kFalse), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Self::turboshaft_TransitionElementsTo_V_JSArray_ElementsKind_ElementsKind_Handle_Map_dae6d(
                                this,
                                array,
                                HOLEY_DOUBLE_ELEMENTS,
                                HOLEY_ELEMENTS,
                                fast_map.ToHandleChecked(),
                            );
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, do_store, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_ElementsKind_0(HOLEY_ELEMENTS));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, do_store, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(elements_kind));
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, do_store, SourceLocation::CurrentIfDebug());
                let store_kind = get_1_bool_V_Word32(&raw mut parts);
                let elements = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSArray>(array), &AccessBuilder::ForJSObjectElements());
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(HOLEY_ELEMENTS as u32), ConstOrV_Word32_u32::new_Word32(*store_kind)), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                            {
                                let mut state = rt::room!(
                                    AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                                );
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(value)), branch_hint::kNone), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let float_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(value))));
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreNonArrayBufferElement_T_ElementAccess_ref_V_Word64_V_Any_bool_3401_ffa61::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, elements, &AccessBuilder::ForFixedDoubleArrayElement(), index, V::<Any>::new_T::<FloatWithBits<64>>(float_value), false);
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let float_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast(value));
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreNonArrayBufferElement_T_ElementAccess_ref_V_Word64_V_Any_bool_3401_ffa61::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, elements, &AccessBuilder::ForFixedDoubleArrayElement(), index, V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64SilenceNaN_ConstOrV_Float64_f64_3a6bc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value))), false);
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration = iteration.wrapping_add(1);
                                }
                            }
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreNonArrayBufferElement_T_ElementAccess_ref_V_Word64_V_Any_bool_3401_ffa61::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, elements, &AccessBuilder::ForFixedArrayElement_ElementsKind(HOLEY_ELEMENTS), index, V::<Any>::new_OpIndex(value), false);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
            transition_and_store_array_element_op_kind::kNumberElement => {
                rt::local!(done, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_172b(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                let _done = rt::guard(done);
                // Possibly transition array based on input and store.
                //
                //   -- TRANSITION PHASE -----------------
                //   kind = ElementsKind(array)
                //   if kind == HOLEY_SMI_ELEMENTS {
                //     Transition array to HOLEY_DOUBLE_ELEMENTS
                //   } else if kind != HOLEY_DOUBLE_ELEMENTS {
                //     if kind == HOLEY_ELEMENTS {
                //       Store value as a HeapNumber in array[index].
                //     } else {
                //       This is UNREACHABLE, execute a debug break.
                //     }
                //   }
                //
                //   -- STORE PHASE ----------------------
                //   Store array[index] = value (it's a float)
                //
                // {value} is a float64.
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(HOLEY_SMI_ELEMENTS as u32), ConstOrV_Word32_u32::new_Word32(elements_kind)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to
                            // HOLEY_DOUBLE_ELEMENTS.
                            Self::turboshaft_TransitionElementsTo_V_JSArray_ElementsKind_ElementsKind_Handle_Map_dae6d(
                                this,
                                array,
                                HOLEY_SMI_ELEMENTS,
                                HOLEY_DOUBLE_ELEMENTS,
                                double_map.ToHandleChecked(),
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // We expect that our input array started at HOLEY_SMI_ELEMENTS, and
                            // climbs the lattice up to HOLEY_DOUBLE_ELEMENTS. However, loop
                            // peeling can break this assumption, because in the peeled iteration,
                            // the array might have transitioned to HOLEY_ELEMENTS kind, so we
                            // handle this as well.
                            {
                                let mut state = rt::room!(
                                    AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                                );
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(elements_kind), ConstOrV_Word32_u32::new(HOLEY_DOUBLE_ELEMENTS as u32)), branch_hint::kTrue), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        {
                                            let mut state = rt::room!(
                                                AssemblerOpInterface_ControlFlowHelper_IfState<
                                                    ReducerBase<GraphEmitter_5b2e>,
                                                >
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(elements_kind), ConstOrV_Word32_u32::new(HOLEY_ELEMENTS as u32)), branch_hint::kNone), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    let elements = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSArray>(array), &AccessBuilder::ForJSObjectElements());
                                                    // Our ElementsKind is HOLEY_ELEMENTS.
                                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreNonArrayBufferElement_T_ElementAccess_ref_V_Word64_V_Any_bool_3401_ffa61::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, elements, &AccessBuilder::ForFixedArrayElement_ElementsKind(HOLEY_ELEMENTS), index, V::<Any>::new_T::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_3568a(this, V::<FloatWithBits<64>>::new_OpIndex(value))), false);
                                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_7cf7e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, rt::zeroed!(__Cr_tuple_ae173));
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration = iteration.wrapping_add(1);
                                            }
                                        }
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Unreachable_96796(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base);
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration = iteration.wrapping_add(1);
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let elements = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSArray>(array), &AccessBuilder::ForJSObjectElements());
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreNonArrayBufferElement_T_ElementAccess_ref_V_Word64_V_Any_bool_3401_ffa61::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, elements, &AccessBuilder::ForFixedDoubleArrayElement(), index, V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64SilenceNaN_ConstOrV_Float64_f64_3a6bc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(value))), false);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_7cf7e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
            }
            transition_and_store_array_element_op_kind::kOddballElement
            | transition_and_store_array_element_op_kind::kNonNumberElement => {
                // Possibly transition array based on input and store.
                //
                //   -- TRANSITION PHASE -----------------
                //   kind = ElementsKind(array)
                //   if kind == HOLEY_SMI_ELEMENTS {
                //     Transition array to HOLEY_ELEMENTS
                //   } else if kind == HOLEY_DOUBLE_ELEMENTS {
                //     Transition array to HOLEY_ELEMENTS
                //   }
                //
                //   -- STORE PHASE ----------------------
                //   // kind is HOLEY_ELEMENTS
                //   Store array[index] = value
                //
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(HOLEY_SMI_ELEMENTS as u32), ConstOrV_Word32_u32::new_Word32(elements_kind)), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_ELEMENTS.
                            Self::turboshaft_TransitionElementsTo_V_JSArray_ElementsKind_ElementsKind_Handle_Map_dae6d(
                                this,
                                array,
                                HOLEY_SMI_ELEMENTS,
                                HOLEY_ELEMENTS,
                                fast_map.ToHandleChecked(),
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            {
                                let mut state = rt::room!(
                                    AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                                );
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(HOLEY_ELEMENTS as u32), ConstOrV_Word32_u32::new_Word32(elements_kind)), branch_hint::kFalse), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        Self::turboshaft_TransitionElementsTo_V_JSArray_ElementsKind_ElementsKind_Handle_Map_dae6d(this, array, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, fast_map.ToHandleChecked());
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration = iteration.wrapping_add(1);
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let elements = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSArray>(array), &AccessBuilder::ForJSObjectElements());
                let mut access = AccessBuilder::ForFixedArrayElement_ElementsKind(HOLEY_ELEMENTS);
                if kind == transition_and_store_array_element_op_kind::kOddballElement {
                    access.type_ = Type::BooleanOrNullOrUndefined();
                    access.write_barrier_kind = kNoWriteBarrier;
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreNonArrayBufferElement_T_ElementAccess_ref_V_Word64_V_Any_bool_3401_ffa61::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, elements, &raw const access, index, V::<Any>::new_OpIndex(value), false);
            }
            transition_and_store_array_element_op_kind::kSignedSmallElement => {
                // Store a signed small in an output array.
                //
                //   kind = ElementsKind(array)
                //
                //   -- STORE PHASE ----------------------
                //   if kind == HOLEY_DOUBLE_ELEMENTS {
                //     float_value = convert int32 to float
                //     Store array[index] = float_value
                //   } else {
                //     // kind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS
                //     smi_value = convert int32 to smi
                //     Store array[index] = smi_value
                //   }
                //
                let elements = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSArray>(array), &AccessBuilder::ForJSObjectElements());
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c0bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(HOLEY_ELEMENTS as u32), ConstOrV_Word32_u32::new_Word32(elements_kind)), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                            let f64_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(value));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreNonArrayBufferElement_T_ElementAccess_ref_V_Word64_V_Any_bool_3401_ffa61::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, elements, &AccessBuilder::ForFixedDoubleArrayElement(), index, V::<Any>::new_T::<FloatWithBits<64>>(f64_), false);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                            // In this case, we know our value is a signed small, and we can
                            // optimize the ElementAccess information.
                            let mut access = AccessBuilder::ForFixedArrayElement();
                            access.type_ = Type::SignedSmall();
                            access.machine_type = MachineType::TaggedSigned();
                            access.write_barrier_kind = kNoWriteBarrier;
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreNonArrayBufferElement_T_ElementAccess_ref_V_Word64_V_Any_bool_3401_ffa61::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, elements, &raw const access, index, V::<Any>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(value))), false);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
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
    pub unsafe fn turboshaft_ReduceCompareMaps_V_HeapObject_OptionalV_Map_ZoneCompactSet_MapRe_6a346(
        this: *mut Self,
        heap_object: V<HeapObject>,
        mut map: OptionalV<Map>,
        maps: *const ZoneCompactSet<MapRef>,
    ) -> V<WordWithBits<32>> {
        if !map.base.has_value() {
            map = OptionalV::<Map>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(heap_object), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
        }
        Self::turboshaft_CompareMapAgainstMultipleMaps_V_Map_ZoneCompactSet_MapRef_ref_3e6b1(this, map.value(), maps)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCheckMaps_V_HeapObject_V_EagerFrameState_OptionalV_Map_Zo_fc51a(
        this: *mut Self,
        heap_object: V<HeapObject>,
        frame_state: V<EagerFrameState>,
        map: OptionalV<Map>,
        maps: *const ZoneCompactSet<MapRef>,
        flags: Flags<u8, u8>,
        feedback: *const FeedbackSource,
    ) -> V<None_> {
        if (*maps).is_empty() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Deoptimize_V_EagerFrameState_DeoptimizeReason_FeedbackSour_fdf26(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, frame_state, deoptimize_reason::kWrongMap, feedback);
            return V::<None_>::new();
        }
        let mut heap_object_map: V<Map> = if map.base.has_value() {
            map.value()
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<Object>::new_T::<HeapObject>(heap_object),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            )
        };
        if base_op_and_T_T_da37f(flags, check_maps_flag::kTryMigrateInstance).base_to_u8_const_a53a3() != 0 {
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(Self::turboshaft_CompareMapAgainstMultipleMaps_V_Map_ZoneCompactSet_MapRef_ref_3e6b1(this, heap_object_map, maps), branch_hint::kTrue), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        // Reloading the map slightly reduces register pressure, and we are on a
                        // slow path here anyway.
                        Self::turboshaft_MigrateInstanceOrDeopt_V_HeapObject_V_Map_V_EagerFrameState_FeedbackSo_eaada(
                            this,
                            heap_object,
                            heap_object_map,
                            frame_state,
                            feedback,
                        );
                        heap_object_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(heap_object), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CompareMaps_V_HeapObject_OptionalV_Map_ZoneCompactSet_MapRe_752b4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_object, OptionalV::<Map>::new_T::<Map>(heap_object_map), *maps), frame_state, deoptimize_reason::kWrongMap, feedback);
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        } else if base_op_and_T_T_da37f(flags, check_maps_flag::kTryMigrateInstanceAndDeopt).base_to_u8_const_a53a3()
            != 0
        {
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(Self::turboshaft_CompareMapAgainstMultipleMaps_V_Map_ZoneCompactSet_MapRef_ref_3e6b1(this, heap_object_map, maps), branch_hint::kTrue), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        Self::turboshaft_TryMigrateInstanceAndMarkMapAsMigrationTarget_V_HeapObject_V_Map_V_EagerFrameState_FeedbackSo_05efb(this, heap_object, heap_object_map, frame_state, feedback);
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Deoptimize_V_EagerFrameState_DeoptimizeReason_FeedbackSour_fdf26(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, frame_state, deoptimize_reason::kWrongMap, feedback);
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CompareMaps_V_HeapObject_OptionalV_Map_ZoneCompactSet_MapRe_752b4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_object, OptionalV::<Map>::new_T::<Map>(heap_object_map), *maps), frame_state, deoptimize_reason::kWrongMap, feedback);
        }
        // Inserting a AssumeMap so that subsequent optimizations know the map of
        // this object.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_AssumeMap_V_HeapObject_ZoneCompactSet_MapRef_ref_b2203(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_object, *maps);
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCheckHomomorphic_V_Object_V_EagerFrameState_NameRef_WeakHomomorp_ab4c8(
        this: *mut Self,
        heap_object: V<Object>,
        frame_state: V<EagerFrameState>,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler_value: i32,
        check_heap_object: bool,
        feedback: *const FeedbackSource,
    ) -> V<None_> {
        rt::local!(done, turboshaft_Label_6dde7<Map>);
        turboshaft_Label_6dde7::<Map>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        if check_heap_object {
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsSmi_V_Object_36702(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_object), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Map>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_object, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))));
                    } else if iteration == 1
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Map>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>))));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        } else {
            // TODO(leszeks): Assert that the object is not a Smi.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Map>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_object, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))));
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Map_Label_Map_ref_SourceLocation_5684_6be24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let map = get_1_bool_V_Map_1102(&raw mut parts);
        let handler = handler_value;
        let descriptor_index = BitField_u32_19_11::base_decode_u32_f0a0f::<
            { BitField_u32_19_11::base_kMask_987e2 },
            { base_kShift_55e82 },
        >(handler as u32) as i32;
        let map_word =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastTaggedToWordPtr_V_Object_a4659(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<Object>::new_T::<Map>(*map),
            );
        let cache_index = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_13d9c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_fe9bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(map_word), ConstOrV_Word32_u32::new(kTaggedSizeLog2 as u32))), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrConstant_usize_0b0a5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, (*v8_flags.p()).homomorphic_ic_count.to_u32().wrapping_sub(1) as usize)));
        let array = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_HeapObject_Handle_HeapObject_2471_c4097(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, HeapObjectRef::object(&raw const homomorphic_array.base));
        let weak_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrBitwiseOr_ConstOrV_Word64_usize_ConstOrV_Word64_usize_cb8c5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(map_word), ConstOrV_Word64_usize::new(kWeakHeapObjectMask));
        let array_entry = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, array.base, OptionalOpIndex::new_OpIndex(cache_index.base), LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(0), kTaggedSizeLog2 as u8));
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4060e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastTaggedToWordPtr_V_Object_a4659(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, array_entry)), ConstOrV_Word64_usize::new_Word64(weak_map)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // 0. Special receivers must deopt. Access checks and named interceptors
                    // imply special receiver.
                    let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, *map);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::LAST_SPECIAL_RECEIVER_TYPE as u32)), frame_state, deoptimize_reason::kWrongMap, feedback);
                    // 1. Check descriptor count.
                    let bitfield3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(*map), &AccessBuilder::ForMapBitField3());
                    let nof_desc = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield3), ConstOrV_Word32_u32::new(BitField_i32_10_10::base_kMask_c0ddb));
                    let encoded_descriptor_index = BitField_i32_10_10::base_encode_i32_4bdc3::<
                        { BitField_i32_10_10::base_kMax_e17b1 },
                        { base_kShift_f0bc7 },
                    >(descriptor_index);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(nof_desc), ConstOrV_Word32_u32::new(encoded_descriptor_index)), frame_state, deoptimize_reason::kWrongMap, feedback);
                    // 2. Load descriptor array.
                    let descriptors = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<DescriptorArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(*map), &AccessBuilder::ForMapDescriptors());
                    // 3. Check key.
                    let key_offset = DescriptorArray::OffsetOfDescriptorAt(descriptor_index)
                        .wrapping_add(DescriptorArray::kEntryKeyOffset);
                    let key = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadTaggedField_V_Object_i32_3274_66f9f::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<DescriptorArray>(descriptors), key_offset);
                    let name_node = V::<Object>::new_T::<Name>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<
                            Name,
                        >(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                .base_GraphVisitor_24f2
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            NameRef::object(&raw const name),
                        ),
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(key), V::<MaybeObject>::new_T::<Object>(name_node)), frame_state, deoptimize_reason::kWrongMap, feedback);
                    // 4. Check details.
                    let details_offset = DescriptorArray::OffsetOfDescriptorAt(descriptor_index)
                        .wrapping_add(DescriptorArray::kEntryDetailsOffset);
                    let details_smi = V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_6750f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, descriptors.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedSigned(), details_offset));
                    let details =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                .base_GraphVisitor_24f2
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            details_smi,
                        );
                    // 4a. Check kind, location, and in-object.
                    let storage_offset = BitField_u32_6_11::base_decode_u32_f0a0f::<
                        { BitField_u32_6_11::base_kMask_e7015 },
                        { base_kShift_1b599 },
                    >(handler as u32) as u16;
                    let is_inobject = BitField_bool_17_1::base_decode_u32_37bc9::<
                        { BitField_bool_17_1::base_kMask_11d7b },
                    >(handler as u32);
                    let is_double = BitField_bool_18_1::base_decode_u32_37bc9::<{ BitField_bool_18_1::base_kMask_2aca7 }>(
                        handler as u32,
                    );
                    let mut expected_details_mask = BitField_DisposableStackState_0_1::base_kMask_b80cf
                        | BitField_Display_5_1::base_kMask_75b76
                        | BitField_u16_19_11::base_kMask_0e0d5
                        | BitField_bool_30_1::base_kMask_4f662;
                    let mut expected_details = BitField_DisposableStackState_0_1::base_encode_T_645d9::<
                        { base_kShift_185f4 },
                    >(property_kind::kData)
                        | BitField_Display_5_1::base_encode_T_645d9::<{ base_kShift_aba77 }>(property_location::kField)
                        | BitField_u16_19_11::base_encode_u16_e51be(storage_offset)
                        | BitField_bool_30_1::base_encode_bool_2f93b::<{ base_kShift_ef6c2 }>(is_inobject);
                    if is_double {
                        // 4b. Check Representation is exactly double, if needed.
                        expected_details_mask |= BitField_u32_6_3::base_kMask_9ccf6;
                        expected_details |= BitField_u32_6_3::base_encode_u32_83011::<
                            { BitField_u32_6_3::base_kMax_af863 },
                            { base_kShift_1b599 },
                        >(PropertyDetails::EncodeRepresentation(
                            Representation::Double(),
                        ) as u32);
                    }
                    let masked_details = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(details), ConstOrV_Word32_u32::new(expected_details_mask));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(masked_details), ConstOrV_Word32_u32::new(expected_details)), frame_state, deoptimize_reason::kWrongMap, feedback);
                    if !is_double {
                        // 4b. Check Representation is NOT double. If we wanted a double
                        // representation, we would have checked it already as part of the
                        // expected details check.
                        let repr_mask = BitField_u32_6_3::base_kMask_9ccf6;
                        let expected_repr = BitField_u32_6_3::base_encode_u32_83011::<
                            { BitField_u32_6_3::base_kMax_af863 },
                            { base_kShift_1b599 },
                        >(PropertyDetails::EncodeRepresentation(
                            Representation::Double(),
                        ) as u32);
                        let masked_repr = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(details), ConstOrV_Word32_u32::new(repr_mask));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(masked_repr), ConstOrV_Word32_u32::new(expected_repr)), frame_state, deoptimize_reason::kWrongMap, feedback);
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_4b0a0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, array.base, OptionalOpIndex::new_OpIndex(cache_index.base), AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastWordPtrToTagged_Object_ConstOrV_Word64_usize_2126_efead(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(weak_map)).base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), kFullWriteBarrier, TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(0), kTaggedSizeLog2 as u8, false, kTrustedPointerNullTag);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_d70d7(
        this: *mut Self,
        input: V<Float>,
        kind: FloatUnaryOp_Kind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        'no_change: {
            match kind {
                float_unary_op_kind::kRoundUp
                | float_unary_op_kind::kRoundDown
                | float_unary_op_kind::kRoundTiesEven
                | float_unary_op_kind::kRoundToZero => {
                    // TODO(14108): Implement for Float32.
                    if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
                        break 'no_change;
                    }
                    let input_f64 = V::<FloatWithBits<64>>::Cast_T::<Float>(input);
                    if FloatUnaryOp::IsSupported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Constant_f64_047db(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                .base_GraphVisitor_24f2
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            4503599627370496.0E0,
                        );
                    let minus_two_52 =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Constant_f64_047db(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                                .base_GraphVisitor_24f2
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            -4503599627370496.0E0,
                        );
                    if kind == float_unary_op_kind::kRoundUp {
                        // General case for ceil.
                        //
                        //   if 0.0 < input then
                        //     if 2^52 <= input then
                        //       input
                        //     else
                        //       let temp1 = (2^52 + input) - 2^52 in
                        //       if temp1 < input then
                        //         temp1 + 1
                        //       else
                        //         temp1
                        //   else
                        //     if input == 0 then
                        //       input
                        //     else
                        //       if input <= -2^52 then
                        //         input
                        //       else
                        //         let temp1 = -0 - input in
                        //         let temp2 = (2^52 + temp1) - 2^52 in
                        //         if temp1 < temp2 then -0 - (temp2 - 1) else -0 - temp2

                        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done = rt::guard(done);
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(0.0), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kTrue), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_c611c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0fcc9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64))), ConstOrV_Float64_f64::new_Float64(two_52));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_1887d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(temp1));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0fcc9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new(1.0))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    {
                                        let mut state = rt::room!(
                                            AssemblerOpInterface_ControlFlowHelper_IfState<
                                                ReducerBase<GraphEmitter_5b2e>,
                                            >
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new(0.0)), branch_hint::kFalse), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state = rt::room!(
                                                        AssemblerOpInterface_ControlFlowHelper_IfState<
                                                            ReducerBase<GraphEmitter_5b2e>,
                                                        >
                                                    );
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_c611c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(minus_two_52)), branch_hint::kFalse), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(input_f64));
                                                            let temp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0fcc9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(temp1))), ConstOrV_Float64_f64::new_Float64(two_52));
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_1887d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new_Float64(temp2)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new(1.0))))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Float64(&raw mut parts);
                        return V::<Float>::new_T::<FloatWithBits<64>>(*result);
                    } else if kind == float_unary_op_kind::kRoundDown {
                        // General case for floor.
                        //
                        //   if 0.0 < input then
                        //     if 2^52 <= input then
                        //       input
                        //     else
                        //       let temp1 = (2^52 + input) - 2^52 in
                        //       if input < temp1 then
                        //         temp1 - 1
                        //       else
                        //         temp1
                        //   else
                        //     if input == 0 then
                        //       input
                        //     else
                        //       if input <= -2^52 then
                        //         input
                        //       else
                        //         let temp1 = -0 - input in
                        //         let temp2 = (2^52 + temp1) - 2^52 in
                        //         if temp2 < temp1 then
                        //           -1 - temp2
                        //         else
                        //           -0 - temp2

                        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_2 = rt::guard(done);
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(0.0), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kTrue), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_c611c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0fcc9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64))), ConstOrV_Float64_f64::new_Float64(two_52));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_1887d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(temp1)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(temp1));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new(1.0))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    {
                                        let mut state = rt::room!(
                                            AssemblerOpInterface_ControlFlowHelper_IfState<
                                                ReducerBase<GraphEmitter_5b2e>,
                                            >
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new(0.0)), branch_hint::kFalse), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state = rt::room!(
                                                        AssemblerOpInterface_ControlFlowHelper_IfState<
                                                            ReducerBase<GraphEmitter_5b2e>,
                                                        >
                                                    );
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_c611c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(minus_two_52)), branch_hint::kFalse), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(input_f64));
                                                            let temp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0fcc9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(temp1))), ConstOrV_Float64_f64::new_Float64(two_52));
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_1887d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new_Float64(temp1)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-1.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Float64(&raw mut parts_2);
                        return V::<Float>::new_T::<FloatWithBits<64>>(*result);
                    } else if kind == float_unary_op_kind::kRoundTiesEven {
                        // Generate case for round ties to even:
                        //
                        //   let value = floor(input) in
                        //   let temp1 = input - value in
                        //   if temp1 < 0.5 then
                        //     value
                        //   else if 0.5 < temp1 then
                        //     value + 1.0
                        //   else
                        //     let temp2 = value % 2.0 in
                        //     if temp2 == 0.0 then
                        //       value
                        //     else
                        //       value + 1.0

                        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_3 = rt::guard(done);
                        let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64RoundDown_ConstOrV_Float64_f64_ff5d7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64));
                        let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(value));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new(0.5)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(value));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(0.5), ConstOrV_Float64_f64::new_Float64(temp1)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0fcc9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value), ConstOrV_Float64_f64::new(1.0))));
                        let temp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Mod_ConstOrV_Float64_f64_ConstOrV_Float64_f64_00558(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value), ConstOrV_Float64_f64::new(2.0));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new(0.0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(value));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0fcc9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value), ConstOrV_Float64_f64::new(1.0))));
                        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Float64(&raw mut parts_3);
                        return V::<Float>::new_T::<FloatWithBits<64>>(*result);
                    } else if kind == float_unary_op_kind::kRoundToZero {
                        // General case for trunc.
                        //
                        //   if 0.0 < input then
                        //     if 2^52 <= input then
                        //       input
                        //     else
                        //       let temp1 = (2^52 + input) - 2^52 in
                        //       if input < temp1 then
                        //         temp1 - 1
                        //       else
                        //         temp1
                        //   else
                        //     if input == 0 then
                        //        input
                        //     if input <= -2^52 then
                        //       input
                        //     else
                        //       let temp1 = -0 - input in
                        //       let temp2 = (2^52 + temp1) - 2^52 in
                        //       if temp1 < temp2 then
                        //          -0 - (temp2 - 1)
                        //       else
                        //          -0 - temp2

                        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_4 = rt::guard(done);
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(0.0), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kNone), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_c611c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0fcc9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64))), ConstOrV_Float64_f64::new_Float64(two_52));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(temp1)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new(1.0))));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(temp1));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new(0.0)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_af975(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_c611c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(minus_two_52)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(input_f64));
                                    let temp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0fcc9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(temp1))), ConstOrV_Float64_f64::new_Float64(two_52));
                                    {
                                        let mut state = rt::room!(
                                            AssemblerOpInterface_ControlFlowHelper_IfState<
                                                ReducerBase<GraphEmitter_5b2e>,
                                            >
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_618bb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new_Float64(temp2)), branch_hint::kNone), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new(1.0))))));
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_d3ee3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0e5ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_fcf77(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Float64(&raw mut parts_4);
                        return V::<Float>::new_T::<FloatWithBits<64>>(*result);
                    }
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        V::<Float>::new_OpIndex(UniformReducerAdapter_97a1::turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_V_Float_Kind_FloatRepresentation_147_84f7a(this as *mut UniformReducerAdapter_97a1, input, kind, rep))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCheckedClosure_V_Object_V_EagerFrameState_Handle_FeedbackCell_50b1f(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<EagerFrameState>,
        feedback_cell: Handle<FeedbackCell>,
    ) -> V<Object> {
        // Check that {input} is actually a JSFunction.
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                input,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
        let is_function_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_JS_FUNCTION_TYPE as u32))), ConstOrV_Word32_u32::new((instance_types::LAST_JS_FUNCTION_TYPE as i32 - instance_types::FIRST_JS_FUNCTION_TYPE as i32) as u32));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, is_function_type, frame_state, deoptimize_reason::kWrongCallTarget, &FeedbackSource::new());
        // Check that the {input}s feedback vector cell matches the one
        // we recorded before.
        let cell = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, input, &AccessBuilder::ForJSFunctionFeedbackCell());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<HeapObject>(cell), V::<MaybeObject>::new_T::<FeedbackCell>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<FeedbackCell>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, feedback_cell))), frame_state, deoptimize_reason::kWrongFeedbackCell, &FeedbackSource::new());
        input
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCheckEqualsInternalizedString_V_Object_V_Object_V_EagerFrameState_2e07a(
        this: *mut Self,
        expected: V<Object>,
        value: V<Object>,
        frame_state: V<EagerFrameState>,
    ) -> V<None_> {
        rt::local!(done, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_172b(done, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        // Check if {expected} and {value} are the same, which is the likely case.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(expected), V::<MaybeObject>::new_T::<Object>(value)), branch_hint::kTrue), done, rt::zeroed!(__Cr_tuple_ae173));
        // Now {value} could still be a non-internalized String that matches
        // {expected}.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, value), frame_state, deoptimize_reason::kWrongName, &FeedbackSource::new());
        let value_map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                value,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        let value_instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadInstanceTypeField_V_Map_e3fb2(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                value_map,
            );
        let value_representation = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value_instance_type), ConstOrV_Word32_u32::new(kStringRepresentationMask));
        // ThinString
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value_representation), ConstOrV_Word32_u32::new(kThinStringTag)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // The {value} is a ThinString, let's check the actual value.
                    let value_actual = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, value, &AccessBuilder::ForThinStringActual());
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(expected), V::<MaybeObject>::new_T::<String_>(value_actual)), frame_state, deoptimize_reason::kWrongName, &FeedbackSource::new());
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Check that the {value} is a non-internalized String, if it's anything
                    // else it cannot match the recorded feedback {expected} anyways.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value_instance_type), ConstOrV_Word32_u32::new(kIsNotStringMask | kIsNotInternalizedMask))), ConstOrV_Word32_u32::new(kStringTag | kNotInternalizedTag)), frame_state, deoptimize_reason::kWrongName, &FeedbackSource::new());
                    // Try to find the {value} in the string table.
                    let mut builder = SignatureBuilder_MachineSignature_MachineType::new(
                        Assembler_GraphVisitor_04bb::graph_zone(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
                        1,
                        2,
                    );
                    SignatureBuilder_MachineSignature_MachineType::AddReturn(
                        &raw mut builder,
                        MachineType::AnyTagged(),
                    );
                    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
                    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::AnyTagged());
                    let try_string_to_index_or_lookup_existing = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ExternalConstant_ExternalReference_caa71(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ExternalReference::try_string_to_index_or_lookup_existing());
                    let isolate_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ExternalConstant_ExternalReference_caa71(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ExternalReference::isolate_address());
                    let value_internalized = V::<String_>::Cast_T::<UntaggedUnion<Any, None_>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_a3fdd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(try_string_to_index_or_lookup_existing), initializer_list::<OpIndex> { __begin_: &[isolate_ptr, value.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, TSCallDescriptor::Create(Linkage::GetSimplifiedCDescriptor(Assembler_GraphVisitor_04bb::graph_zone(Self::Asm::<Assembler_GraphVisitor_04bb>(this)), SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder), Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags), Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow)), StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false), StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false), Assembler_GraphVisitor_04bb::graph_zone(Self::Asm::<Assembler_GraphVisitor_04bb>(this)), std::ptr::null::<JSWasmCallParameters>()), OpEffects::new().CanCallAnything()));
                    // Now see if the results match.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(expected), V::<MaybeObject>::new_T::<String_>(value_internalized)), frame_state, deoptimize_reason::kWrongName, &FeedbackSource::new());
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_7cf7e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadMessage_V_Word64_4d441(this: *mut Self, addr: V<WordWithBits<64>>) -> V<Object> {
        V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_eaaf5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, addr.base, MemoryRepresentation::UncompressedTaggedPointer()))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStoreMessage_V_Word64_V_Object_cb4f7(
        this: *mut Self,
        offset: V<WordWithBits<64>>,
        object: V<Object>,
    ) -> V<None_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreField_T_FieldAccess_ref_V_Any_3282_278d5::<WordWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, offset, &AccessBuilder::ForExternalIntPtr(), V::<Any>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastTaggedToWordPtr_V_Object_a4659(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object)));
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSameValue_V_Object_V_Object_Mode_d3991(
        this: *mut Self,
        left: V<Object>,
        right: V<Object>,
        mode: SameValueOp_Mode,
    ) -> V<Boolean> {
        match mode {
            same_value_op_mode::kSameValue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_SameValue_Arguments_ref_3881_0b976(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_SameValue_Arguments { left, right }),
            same_value_op_mode::kSameValueNumbersOnly => return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_SameValueNumbersOnly_Arguments_ref_3881_a525c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_SameValueNumbersOnly_Arguments { left, right }),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloat64SameValue_V_Float64_V_Float64_7eb2d(
        this: *mut Self,
        left: V<FloatWithBits<64>>,
        right: V<FloatWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // TODO(dmercadier): Optimize if one of the sides is a constant.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(left), ConstOrV_Float64_f64::new_Float64(right)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Even if the values are float64-equal, we still need to distinguish
                    // zero and minus zero.
                    let left_hi = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(left));
                    let right_hi = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_af771(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(right));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left_hi), ConstOrV_Word32_u32::new_Word32(right_hi))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Return true iff both {lhs} and {rhs} are NaN.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(left), ConstOrV_Float64_f64::new_Float64(left)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d3551(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(right), ConstOrV_Float64_f64::new_Float64(right)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRuntimeAbort_AbortReason_f4c04(this: *mut Self, reason: AbortReason) -> V<None_> {
        if !FlagValues::trap_on_abort.to_bool() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallRuntime_Abort_V_Context_Arguments_ref_4065_3fe66(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &runtime_Abort_Arguments { messageOrMessageId: AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_SmiConstant_Tagged_Smi_98f91(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Smi::internal_FromEnum_T_92_1a48d(reason)) });
        }
        // RuntimeAbort exits the function and should thus be a block terminator,
        // but we currently don't allow Simplified operations to be block
        // terminators. We thus manually add an Unreachable after it.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Unreachable_96796(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceEnsureWritableFastElements_V_Object_V_Object_a4145(
        this: *mut Self,
        object: V<Object>,
        elements: V<Object>,
    ) -> V<Object> {
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Load the current map of {elements}.
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                elements,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        // Check if {elements} is not a copy-on-write FixedArray.
        // Nothing to do if the {elements} are not copy-on-write.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_fixed_array_map_3c2a8((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(elements));
        // We need to take a copy of the {elements} and set them up for {object}.
        let copy = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_CopyFastSmiOrObjectElements_Arguments_ref_3881_5e498(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_CopyFastSmiOrObjectElements_Arguments { object });
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(copy),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_c675b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMaybeGrowFastElements_V_Object_V_Object_V_Word32_V_Word32_V_EagerFram_2a9d0(
        this: *mut Self,
        object: V<Object>,
        elements: V<Object>,
        index: V<WordWithBits<32>>,
        elements_length: V<WordWithBits<32>>,
        frame_state: V<EagerFrameState>,
        mode: GrowFastElementsMode,
        feedback: *const FeedbackSource,
    ) -> V<Object> {
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Check if we need to grow the {elements} backing store.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<Object>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_937c0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(index), ConstOrV_Word32_u32::new_Word32(elements_length)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(elements));
        // We need to grow the {elements} for {object}.
        let mut new_elements = V::<Object>::new();
        match mode {
            grow_fast_elements_mode::kDoubleElements => {
                new_elements = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_Arguments_ref_3881_73103::<136, { builtin_GrowFastElements::<136>::turboshaft_kFunction_27c58 }>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_GrowFastElements_Arguments::<136> { object, size: AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(index)) });
            }
            grow_fast_elements_mode::kSmiOrObjectElements => {
                new_elements = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_Arguments_ref_3881_73103::<137, { builtin_GrowFastElements::<137>::turboshaft_kFunction_5cfac }>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &builtin_GrowFastElements_Arguments::<137> { object, size: AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TagSmi_ConstOrV_Word32_u32_3835e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(index)) });
            }
            _ => {}
        }
        // Ensure that we were able to grow the {elements}.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, new_elements), frame_state, deoptimize_reason::kCouldNotGrowElements, feedback);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<
            Object,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(new_elements),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_c675b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTransitionElementsKind_V_HeapObject_ElementsTransition_ref_a427c(
        this: *mut Self,
        object: V<HeapObject>,
        transition: *const ElementsTransition,
    ) -> V<None_> {
        let source_map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                MapRef::object(&ElementsTransition::source(transition)),
            );
        let target_map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                MapRef::object(&ElementsTransition::target(transition)),
            );
        // Load the current map of {object}.
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<Object>::new_T::<HeapObject>(object),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        // Check if {map} is the same as {source_map}.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(source_map)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    match ElementsTransition::mode(transition) {
                        ElementsTransition::kFastTransition => {
                            // In-place migration of {object}, just store the {target_map}.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreField_T_FieldAccess_ref_V_Any_3282_278d5::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), V::<Any>::new_T::<Map>(target_map));
                        }
                        ElementsTransition::kSlowTransition => {
                            // Instance migration, call out to the runtime for {object}.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallRuntime_TransitionElementsKind_V_Context_Arguments_ref_4065_b7210(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &runtime_TransitionElementsKind_Arguments { object, target_map });
                        }
                        _ => {}
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTransitionElementsKindOrCheckMap_V_HeapObject_V_Map_V_EagerFrameState_ElementsTr_97db1(
        this: *mut Self,
        object: V<HeapObject>,
        map: V<Map>,
        frame_state: V<EagerFrameState>,
        transition: *const ElementsTransitionWithMultipleSources,
    ) -> V<None_> {
        rt::local!(done, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_172b(done, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        let target = ElementsTransitionWithMultipleSources::target(transition);
        let target_map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                MapRef::object(&raw const target),
            );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(target_map)), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_7cf7e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, rt::zeroed!(__Cr_tuple_ae173));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let transition_sources = ElementsTransitionWithMultipleSources::sources(transition);
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(transition_sources);
        let end_1 = ZoneCompactSet::<MapRef>::end(transition_sources);
        while begin_1.op_ne(end_1) {
            let transition_source = begin_1.op_deref();
            let is_simple = IsSimpleMapChangeTransition(
                MapRef::elements_kind(&raw const transition_source),
                MapRef::elements_kind(&raw const target),
            );
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, MapRef::object(&raw const transition_source)))), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        if is_simple {
                            // In-place migration of {object}, just store the {target_map}.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreField_T_FieldAccess_ref_V_Any_3282_278d5::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), V::<Any>::new_T::<Map>(target_map));
                        } else {
                            // Instance migration, call out to the runtime for {object}.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallRuntime_TransitionElementsKind_V_Context_Arguments_ref_4065_b7210(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &runtime_TransitionElementsKind_Arguments { object, target_map });
                        }
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_7cf7e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, rt::zeroed!(__Cr_tuple_ae173));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        // Successful transitions jumped to `done`. If we didn't jump, we know the
        // map is not the target map.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Deoptimize_V_EagerFrameState_DeoptimizeReason_FeedbackSour_fdf26(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, frame_state, deoptimize_reason::kWrongMap, ElementsTransitionWithMultipleSources::feedback(transition));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_61eea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        // Inserting a AssumeMap so that subsequent optimizations know the map of
        // this object.
        let maps = ZoneCompactSet::<MapRef>::new_initializer_list_MapRef(
            initializer_list::<MapRef> { __begin_: &[target] as *const [MapRef; 1] as *const MapRef, __size_: 1 },
            Assembler_GraphVisitor_04bb::graph_zone(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_AssumeMap_V_HeapObject_ZoneCompactSet_MapRef_ref_b2203(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, object, maps);
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFindOrderedHashEntry_V_Object_OpIndex_Kind_a0371(
        this: *mut Self,
        data_structure: V<Object>,
        key: OpIndex,
        kind: FindOrderedHashEntryOp_Kind,
    ) -> OpIndex {
        match kind {
            find_ordered_hash_entry_op_kind::kFindOrderedHashMapEntry => return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_V_Context_Arguments_ref_3900_ccaa5::<531, { builtin_FindOrderedHashEntry::<531>::turboshaft_kFunction_9c633 }>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &builtin_FindOrderedHashEntry_Arguments::<531> { table: data_structure, key: V::<Object>::new_OpIndex(key) }).base,
            find_ordered_hash_entry_op_kind::kFindOrderedHashMapEntryForInt32Key => {
                // Compute the integer hash code.
                let mut hash = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_73b37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Self::turboshaft_ComputeUnseededHash_V_Word32_e4ab7(this, V::<WordWithBits<32>>::new_OpIndex(key)));
                let number_of_buckets = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<Smi>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, data_structure, &AccessBuilder::ForOrderedHashMapOrSetNumberOfBuckets()))));
                hash = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_13d9c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(hash), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrSub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_3bf8d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(number_of_buckets), ConstOrV_Word64_usize::new(1))));
                let first_entry = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, data_structure.base, OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_88449(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(hash), ConstOrV_Word32_u32::new(kTaggedSizeLog2 as u32))), ConstOrV_Word64_usize::new(OrderedHashTable::<OrderedHashMap, 2>::HashTableStartOffset() as usize)).base), LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedSigned(), 0, 0)))));
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
                turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_MachineLoweringReducer_636c_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                let _done = rt::guard(done);
                rt::local!(loop_, turboshaft_LoopLabel_9a313<WordWithBits<64>>);
                turboshaft_LoopLabel_9a313::<WordWithBits<64>>::ctor_14ee(loop_, this, SourceLocation::CurrentIfDebug());
                let _loop = rt::guard(loop_);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_Word64_LoopLabel_Word64_ref_tuple_ConstOrV_Word64_usiz_445aa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(first_entry));
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindLoop_LoopLabel_Word64_LoopLabel_Word64_ref_SourceLocation_5693_6c30f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_, SourceLocation::CurrentIfDebug());
                let run_loop_4332 = get_0_bool_V_Word64_1102(&raw mut parts);
                let entry = get_1_bool_V_Word64_1102(&raw mut parts);
                while *run_loop_4332 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word64_ConditionWithHint_Label_Word64_ref_tuple_ConstO_3c8d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4060e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(*entry), ConstOrV_Word64_usize::new(kNotFound as usize)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(*entry));
                    let candidate = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrMul_ConstOrV_Word64_usize_ConstOrV_Word64_usize_6e33d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(*entry), ConstOrV_Word64_usize::new(OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 as usize))), ConstOrV_Word64_usize::new_Word64(number_of_buckets));
                    let candidate_key = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, data_structure.base, OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_88449(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(candidate), ConstOrV_Word32_u32::new(kTaggedSizeLog2 as u32))), ConstOrV_Word64_usize::new(OrderedHashTable::<OrderedHashMap, 2>::HashTableStartOffset() as usize)).base), LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), 0, 0));
                    {
                        let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, candidate_key), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word64_ConditionWithHint_Label_Word64_ref_tuple_ConstO_3c8d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(candidate_key))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(key)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(candidate));
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0 {
                                {
                                    let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                        } else if iteration == 0 && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(candidate_key), V::<MaybeObject>::new_T::<HashTableHole>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<HashTableHole>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_hash_table_hole_value_ee685((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), &raw mut state) as i32;
                                            bound
                                        } != 0 {
                                            // Deleted entry, continue to the next one.
                                        } else if iteration == 1 && {
                                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                                            bound
                                        } != 0 {
                                            {
                                                let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                                                let mut iteration: i32 = 0;
                                                let mut bound = false as i32;
                                                while iteration < 3 {
                                                    if iteration == 2 {
                                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                                    } else if iteration == 0 && {
                                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, candidate_key, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), &raw mut state) as i32;
                                                        bound
                                                    } != 0 {
                                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word64_ConditionWithHint_Label_Word64_ref_tuple_ConstO_3c8d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_083e8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<Object>(candidate_key))), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_4498c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(key)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(candidate));
                                                    }
                                                    if bound != 0 {
                                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                                    }
                                                    bound = false as i32;
                                                    iteration = iteration.wrapping_add(1);
                                                }
                                            }
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration = iteration.wrapping_add(1);
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    let next_entry = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_39050(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, data_structure.base, OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_88449(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(candidate), ConstOrV_Word32_u32::new(kTaggedSizeLog2 as u32))), ConstOrV_Word64_usize::new(OrderedHashTable::<OrderedHashMap, 2>::HashTableStartOffset().wrapping_add(OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c * kTaggedSize) as usize)).base), LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedSigned(), 0, 0)))));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_LoopLabel_Word64_LoopLabel_Word64_ref_tuple_ConstOrV_Word64_usiz_445aa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(next_entry));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndLoop_LoopLabel_Word64_LoopLabel_Word64_ref_5702_f74f2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, loop_);
                    *run_loop_4332 = false;
                }
                let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_8409d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word64_1102(&raw mut parts_2);
                return (*result).base;
            }
            find_ordered_hash_entry_op_kind::kFindOrderedHashSetEntry => return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_V_Context_Arguments_ref_3900_ccaa5::<763, { builtin_FindOrderedHashEntry::<763>::turboshaft_kFunction_e7be1 }>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &builtin_FindOrderedHashEntry_Arguments::<763> { table: data_structure, key: V::<Object>::new_OpIndex(key) }).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWeakCollectionGet_V_JSWeakCollection_V_Object_5c5bc(
        this: *mut Self,
        receiver: V<JSWeakCollection>,
        key: V<Object>,
    ) -> V<Object> {
        let table = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<EphemeronHashTable>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<JSWeakCollection>(receiver), &AccessBuilder::ForJSWeakCollectionTable());
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_WeakMapLookupHashIndex_V_Context_Arguments_ref_3900_baba4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &builtin_WeakMapLookupHashIndex_Arguments { table, key });
        rt::local!(result, ScopedVar<Object, Assembler_GraphVisitor_04bb>);
        ScopedVar::<Object, Assembler_GraphVisitor_04bb>::ctor_MachineLoweringReducer_636c_ptr_V_Object(
            result,
            this,
            V::<Object>::new_T::<Undefined>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Undefined>(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        (*this).factory_ as *mut FactoryBase<Factory>,
                    ),
                ),
            ),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Smi>(index), V::<MaybeObject>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_SmiConstant_Tagged_Smi_98f91(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Smi::FromInt(-1)))), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler_GraphVisitor_04bb>::turboshaft_op_assign_T_3d18b(result as *mut Var<Object, Assembler_GraphVisitor_04bb>, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadFixedArrayElement_V_FixedArray_V_Word64_d47ca(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<FixedArray>::new_T::<EphemeronHashTable>(table), AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeInt32ToIntPtr_ConstOrV_Word32_u32_16484(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UntagSmi_V_Smi_39191(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, index)))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var::<Object, Assembler_GraphVisitor_04bb>::turboshaft_to_V_Object_Object_const_1055_f77a9(
            result as *const Var<Object, Assembler_GraphVisitor_04bb>,
        )
    }

    /// Loads a surrogate pair from {string} starting at {index} and returns the
    /// result encode in {encoding}. Note that UTF32 encoding is identical to the
    /// code point. If the string's {length} is already available, it can be
    /// passed, otherwise it will be loaded when required.
    #[inline]
    pub unsafe fn turboshaft_LoadSurrogatePairAt_V_String__OptionalV_Word64_V_Word64_UnicodeEnco_d09a0(
        this: *mut Self,
        string: V<String_>,
        mut length: OptionalV<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        encoding: UnicodeEncoding,
    ) -> V<WordWithBits<32>> {
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let first_code_unit = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StringCharCodeAt_V_String__V_Word64_72f73(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, string, index);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(first_code_unit), ConstOrV_Word32_u32::new(0xFC00))), ConstOrV_Word32_u32::new(0xD800)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(first_code_unit));
        if !length.base.has_value() {
            length = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_73b37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<String_>(string), &AccessBuilder::ForStringLength())));
        }
        let next_index = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index), ConstOrV_Word64_usize::new(1));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f15d2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(next_index), ConstOrV_Word64_usize::new_Word64(length.value())), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(first_code_unit));
        let second_code_unit = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StringCharCodeAt_V_String__V_Word64_72f73(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, string, next_index);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_d5809(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(second_code_unit), ConstOrV_Word32_u32::new(0xFC00))), ConstOrV_Word32_u32::new(0xDC00)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(first_code_unit));
        match encoding {
            unicode_encoding::UTF16 => {
                let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_55b8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c9565(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(second_code_unit), ConstOrV_Word32_u32::new(16))), ConstOrV_Word32_u32::new_Word32(first_code_unit));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(value));
            }
            unicode_encoding::UTF32 => {
                let surrogate_offset: i32 = 0x10000 - (0xD800 << 10) - 0xDC00;
                let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_897f0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c9565(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(first_code_unit), ConstOrV_Word32_u32::new(10))), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_897f0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(second_code_unit), ConstOrV_Word32_u32::new(surrogate_offset as u32))));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(value));
            }
            _ => {}
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_StringFromSingleCharCode_V_Word32_414e6(
        this: *mut Self,
        code: V<WordWithBits<32>>,
    ) -> V<String_> {
        rt::local!(done, turboshaft_Label_6dde7<String_>);
        turboshaft_Label_6dde7::<String_>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Check if the {code} is a one byte character.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(code), ConstOrV_Word32_u32::new(String_::kMaxOneByteCharCode as u32)), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Load the string for the {code} directly from the roots table.
                    let index = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_73b37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, code);
                    let entry = V::<String_>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadOffHeap_OpIndex_OptionalOpIndex_i32_MemoryRepresentatio_024a8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadRootRegister_5876c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), OptionalOpIndex::new_OpIndex(index.base), IsolateData::root_slot_offset(root_index::kFirstSingleCharacterString), MemoryRepresentation::UncompressedTaggedPointer()));
                    // Use the {entry} from the {table}.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(entry));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let mut string = Self::turboshaft_AllocateSeqTwoByteString_u32_AllocationType_6960f(
                        this,
                        1,
                        allocation_type::kYoung,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeElement_T_T_ConstOrV_Word64_usize_V_Word32_3417_e933b::<SeqTwoByteString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &AccessBuilderTS::ForSeqTwoByteStringCharacter(), ConstOrV_Word64_usize::new(0), code);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_128eb::<SeqTwoByteString>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::FinishInitialization::<SeqTwoByteString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_String__Label_String__ref_SourceLocation_5684_40d84(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_String_(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_StringFromSingleCodePoint_V_Word32_UnicodeEncoding_88869(
        this: *mut Self,
        codepoint: V<WordWithBits<32>>,
        encoding: UnicodeEncoding,
    ) -> V<String_> {
        rt::local!(done, turboshaft_Label_6dde7<String_>);
        turboshaft_Label_6dde7::<String_>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Check if the input is a single code unit.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_1e727::<String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_937c0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(codepoint), ConstOrV_Word32_u32::new(0x10000)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(Self::turboshaft_StringFromSingleCharCode_V_Word32_414e6(this, codepoint)));
        let mut code = V::<WordWithBits<32>>::new();
        match encoding {
            unicode_encoding::UTF16 => {
                code = codepoint;
            }
            unicode_encoding::UTF32 => {
                // Convert UTF32 to UTF16 code units and store as a 32 bit word.
                let lead_offset =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                            .base_GraphVisitor_24f2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0xD800 - (0x10000 >> 10),
                    );
                // lead = (codepoint >> 10) + LEAD_OFFSET
                let lead = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_897f0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_643f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(codepoint), ConstOrV_Word32_u32::new(10))), ConstOrV_Word32_u32::new_Word32(lead_offset));
                // trail = (codepoint & 0x3FF) + 0xDC00
                let trail = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_897f0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(codepoint), ConstOrV_Word32_u32::new(0x3FF))), ConstOrV_Word32_u32::new(0xDC00));
                code = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_55b8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c9565(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(trail), ConstOrV_Word32_u32::new(16))), ConstOrV_Word32_u32::new_Word32(lead));
            }
            _ => {}
        }
        let mut string =
            Self::turboshaft_AllocateSeqTwoByteString_u32_AllocationType_6960f(this, 2, allocation_type::kYoung);
        // Write the code as a single 32-bit value by adapting the elements
        // access to SeqTwoByteString characters.
        let mut access = AccessBuilderTS::ForSeqTwoByteStringCharacter();
        access.machine_type = MachineType::Uint32();
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeElement_T_T_ConstOrV_Word64_usize_V_Word32_3417_e933b::<SeqTwoByteString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &raw const access, ConstOrV_Word64_usize::new(0), code);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<
            String_,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_128eb::<SeqTwoByteString>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_5b2e>,
            >::FinishInitialization::<
                SeqTwoByteString,
            >(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                &raw mut string,
            )),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_String__Label_String__ref_SourceLocation_5684_40d84(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_String_(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateSeqTwoByteString_u32_AllocationType_6960f(
        this: *mut Self,
        length: u32,
        type_: AllocationType,
    ) -> Uninitialized<SeqTwoByteString> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CodeComment_MessageWithSourceLocation_4759_30415(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, CodeAssembler_MessageWithSourceLocation::new(c"AllocateSeqTwoByteString".as_ptr(), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_96eac.p() })));
        // Allocate a new string object.
        let mut string = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_78a7d::<SeqTwoByteString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(SeqTwoByteString::SizeFor(length as i32) as usize), type_, kTaggedAligned);
        // Set padding to 0.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Initialize_SeqTwoByteString_Uninitialized_SeqTwoByteString_ref_OpIndex_Memo_e3f87(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, 0).base, MemoryRepresentation::Uint32(), kNoWriteBarrier, SeqTwoByteString::SizeFor(length as i32).wrapping_sub(kObjectAlignment as i32));
        // Initialize remaining fields.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccessTS_Object_Map_ref_V_Map_3288_133f5::<SeqTwoByteString>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &AccessBuilderTS::ForMap(kMapWriteBarrier), AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_SeqTwoByteStringMapConstant_a0080(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_T_ConstOrV_Word32_u32_3288_ce3f3::<SeqTwoByteString, String_>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &AccessBuilderTS::ForStringLength(), ConstOrV_Word32_u32::new(length));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_T_ConstOrV_Word32_u32_3288_ce3f3::<SeqTwoByteString, Name>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut string, &AccessBuilderTS::ForNameRawHashField(), ConstOrV_Word32_u32::new(Name::kEmptyHashField as u32));
        // Do not finish allocation here, because the caller has to initialize
        // characters.
        string
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGetContinuationPreservedEmbedderData_1d7fc(this: *mut Self) -> V<Object> {
        V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_eaaf5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsolateField_IsolateFieldId_b2e4e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, isolate_field_id::kContinuationPreservedEmbedderData), MemoryRepresentation::UncompressedTaggedPointer()))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSetContinuationPreservedEmbedderData_V_Object_d0e89(
        this: *mut Self,
        data: V<Object>,
    ) -> V<None_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_71095(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IsolateField_IsolateFieldId_b2e4e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, isolate_field_id::kContinuationPreservedEmbedderData), data.base, MemoryRepresentation::UncompressedTaggedPointer(), 0);
        V::<None_>::new()
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePrepareForLoop_V_EagerFrameState_FeedbackSource_6bbcb(
        this: *mut Self,
        frame_state: V<EagerFrameState>,
        feedback: FeedbackSource,
    ) -> V<None_> {
        // This has no effect other than holding onto a FrameState for optimizations
        // earlier in the pipeline.
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_BuildUint32Mod_V_Word32_V_Word32_d4df9(
        this: *mut Self,
        left: V<WordWithBits<32>>,
        right: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Compute the mask for the {rhs}.
        let msk = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right), ConstOrV_Word32_u32::new(1));
        // Check if the {rhs} is a power of two.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(right), ConstOrV_Word32_u32::new_Word32(msk))), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // The {rhs} is a power of two, just do a fast bit masking.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left), ConstOrV_Word32_u32::new_Word32(msk))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // The {rhs} is not a power of two, do a generic Uint32Mod.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32Mod_ConstOrV_Word32_u32_ConstOrV_Word32_u32_42965(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left), ConstOrV_Word32_u32::new_Word32(right))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        *result
    }

    /// Pass {bitfield} = {digit} = OpIndex::Invalid() to construct the canonical
    /// 0n BigInt.
    #[inline]
    pub unsafe fn turboshaft_AllocateBigInt_V_Word32_V_Word64_87e02(
        this: *mut Self,
        bitfield: V<WordWithBits<32>>,
        digit: V<WordWithBits<64>>,
    ) -> V<BigInt> {
        if Assembler_GraphVisitor_04bb::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_04bb>(
            this,
        )) {
            return V::<BigInt>::Invalid();
        }
        let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            FactoryBase::<Factory>::internal_bigint_map_37d76((*this).factory_ as *mut FactoryBase<Factory>),
        );
        let mut bigint = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_78a7d::<FreshlyAllocatedBigInt>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrConstant_isize_7fe73(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, BigInt::SizeFor(if digit.base.valid() { 1i32 } else { 0i32 } as u32) as isize)), allocation_type::kYoung, kTaggedAligned);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<FreshlyAllocatedBigInt>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut bigint, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), V::<Any>::new_T::<Map>(map));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<FreshlyAllocatedBigInt>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut bigint, &AccessBuilder::ForBigIntBitfield(), V::<Any>::new_T::<WordWithBits<32>>(if bitfield.base.valid() { bitfield } else { AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_u32_e71d5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, MachineLoweringReducer_AllocateBigInt_zero_bitfield) }));
        if digit.base.valid() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_43707::<FreshlyAllocatedBigInt>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut bigint, &AccessBuilder::ForBigIntLeastSignificantDigit64(), V::<Any>::new_T::<WordWithBits<64>>(digit));
        }
        V::<BigInt>::Cast_T::<FreshlyAllocatedBigInt>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::FinishInitialization::<FreshlyAllocatedBigInt>(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                &raw mut bigint,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_TagSmiOrOverflow_V_Word32_Label_ptr_Label_Number_ptr_a5c1c(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        overflow: *mut turboshaft_Label_12b82,
        done: *mut Label_Number,
    ) {
        // Check for overflow at the same time that we are smi tagging.
        // Since smi tagging shifts left by one, it's the same as adding value
        // twice.
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bf423(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input), ConstOrV_Word32_u32::new_Word32(input));
        let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<
            WordWithBits<32>,
            1,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            add,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(check, branch_hint::kFalse), overflow, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_8a75f::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_5b2e>,
            >::turboshaft_BitcastWord32ToSmi_V_Word32_a1c6f(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Projection_T_4349_45c5d::<
                    WordWithBits<32>,
                    0,
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                        .base_GraphVisitor_24f2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    add,
                ),
            )),
        );
    }

    /// `IsNonZero` converts any non-0 value into 1.
    #[inline]
    pub unsafe fn turboshaft_IsNonZero_V_Word32_af6ca(
        this: *mut Self,
        value: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value), ConstOrV_Word32_u32::new(0))), ConstOrV_Word32_u32::new(0))
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateHeapNumber_V_Float64_3568a(
        this: *mut Self,
        value: V<FloatWithBits<64>>,
    ) -> V<HeapNumber> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_AllocateHeapNumberWithValue_V_Float64_Factory_ptr_ebcac(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, value, (*this).factory_)
    }

    #[inline]
    pub unsafe fn turboshaft_ConvertHeapObjectToFloat64OrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Feed_2593d(
        this: *mut Self,
        heap_object: V<Object>,
        frame_state: V<EagerFrameState>,
        input_kind: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        feedback: *const FeedbackSource,
        loaded_map: OptionalV<Map>,
    ) -> V<FloatWithBits<64>> {
        let mut map = loaded_map.value_or_invalid();
        if !map.base.valid() {
            map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, heap_object, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
        }
        match input_kind {
            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi
            | convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrString => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kAdditiveSafeInteger => {
                let is_number = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>))));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, is_number, frame_state, deoptimize_reason::kNotAHeapNumber, feedback);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeFloat64ToAdditiveSafeIntegerOrDeopt_V_Float64_V_EagerFrameState_CheckForMinusZeroMo_532ff(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_84389(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapNumber>::Cast_T::<Object>(heap_object)), frame_state, check_for_minus_zero_mode::kCheckForMinusZero, *feedback);
            }
            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber => {
                let is_number = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>))));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, is_number, frame_state, deoptimize_reason::kNotAHeapNumber, feedback);
            }
            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrUndefined => {
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_0915a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb((*this).factory_ as *mut FactoryBase<Factory>)))), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // TODO(nicohartmann@): Consider a separate DeoptimizeReason.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_map_84ac3((*this).factory_ as *mut FactoryBase<Factory>)))), frame_state, deoptimize_reason::kNotANumberOrOddball, feedback);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrBoolean => {
                // TODO(leszeks): Consider checking the boolean oddballs by value,
                // before loading the map.
                let map_int32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_40ec0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Map>(map))));
                let is_in_range = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_int32), ConstOrV_Word32_u32::new(crate::static_roots::BooleanMap))), ConstOrV_Word32_u32::new(crate::static_roots::HeapNumberMap - crate::static_roots::BooleanMap));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, is_in_range, frame_state, deoptimize_reason::kNotANumberOrBoolean, feedback);
            }
            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrOddball => {
                let kNumberOrOddballRange = pair::<u32, u32> { first: 1181, second: 1301 };
                let map_int32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_40ec0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Map>(map))));
                let is_in_range = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8a97(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_int32), ConstOrV_Word32_u32::new(kNumberOrOddballRange.first))), ConstOrV_Word32_u32::new(kNumberOrOddballRange.second.wrapping_sub(kNumberOrOddballRange.first)));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, is_in_range, frame_state, deoptimize_reason::kNotANumberOrOddball, feedback);
            }
            _ => {}
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<
            FloatWithBits<64>,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            heap_object,
            &AccessBuilder::ForHeapNumberOrOddballValue(),
        )
    }

    /// Accepts the sequential, internalized and shared one-byte string maps
    /// alike, matching InstanceTypeChecker::IsSeqOneByteString(Tagged<Map>).
    /// Guards on a string constant's map need the whole set: the string can be
    /// internalized or shared in place afterwards, which stores one of the other
    /// maps without changing the layout the guarded code reads.
    #[inline]
    pub unsafe fn turboshaft_IsSeqOneByteStringMap_V_Map_f4177(this: *mut Self, map: V<Map>) -> V<WordWithBits<32>> {
        let map_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastTaggedToWordPtr_V_Object_a4659(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3bf29(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kUniqueMapRangeOfStringType::kSeqString.second))), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0110(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(map_bits), ConstOrV_Word32_u32::new(kStringMapEncodingMask))), ConstOrV_Word32_u32::new(kOneByteStringMapBit))))
    }

    #[inline]
    pub unsafe fn turboshaft_LoadFromSeqOneByteString_V_Object_V_Word64_aa7e6(
        this: *mut Self,
        receiver: V<Object>,
        position: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadNonArrayBufferElement_T_ElementAccess_ref_V_Word64_3384_42755::<Object, WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, receiver, &AccessBuilder::ForSeqOneByteStringCharacter(), position)
    }

    #[inline]
    pub unsafe fn turboshaft_LoadFromSeqString_V_Object_V_Word64_V_Word32_861ea(
        this: *mut Self,
        receiver: V<Object>,
        position: V<WordWithBits<64>>,
        onebyte: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_636c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_5b2e>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_36346(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_f27da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(onebyte, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(Self::turboshaft_LoadFromSeqOneByteString_V_Object_V_Word64_aa7e6(this, receiver, position)));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_89576(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__c4044(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadNonArrayBufferElement_T_ElementAccess_ref_V_Word64_3384_42755::<Object, WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, receiver, &AccessBuilder::ForSeqTwoByteStringCharacter(), position)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_3b4f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_15c50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_MigrateInstanceOrDeopt_V_HeapObject_V_Map_V_EagerFrameState_FeedbackSo_eaada(
        this: *mut Self,
        heap_object: V<HeapObject>,
        heap_object_map: V<Map>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) {
        // If {heap_object_map} is not deprecated, the migration attempt does not
        // make sense.
        let bitfield3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(heap_object_map), &AccessBuilder::ForMapBitField3());
        let deprecated = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield3), ConstOrV_Word32_u32::new(BitField_bool_24_1::base_kMask_19afd));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, deprecated, frame_state, deoptimize_reason::kWrongMap, feedback);
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallRuntime_TryMigrateInstance_V_Context_Arguments_ref_4065_01273(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &runtime_TryMigrateInstance_Arguments { heap_object });
        // TryMigrateInstance returns a Smi value to signal failure.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_ed945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, result), frame_state, deoptimize_reason::kInstanceMigrationFailed, feedback);
    }

    #[inline]
    pub unsafe fn turboshaft_TryMigrateInstanceAndMarkMapAsMigrationTarget_V_HeapObject_V_Map_V_EagerFrameState_FeedbackSo_05efb(
        this: *mut Self,
        heap_object: V<HeapObject>,
        heap_object_map: V<Map>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) {
        // If {heap_object_map} is not deprecated, the migration attempt does not
        // make sense.
        let bitfield3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_7d429::<WordWithBits<32>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(heap_object_map), &AccessBuilder::ForMapBitField3());
        let deprecated = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield3), ConstOrV_Word32_u32::new(BitField_bool_24_1::base_kMask_19afd));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_7405c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, deprecated, frame_state, deoptimize_reason::kWrongMap, feedback);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::CallRuntime_695e(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ),
            &runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget_Arguments { heap_object },
        );
    }

    /// TODO(nicohartmann@): Might use the CallBuiltinDescriptors here.
    #[inline]
    pub unsafe fn turboshaft_CallBuiltinForBigIntOp_Builtin_initializer_list_OpIndex_13335(
        this: *mut Self,
        builtin: Builtin,
        arguments: initializer_list<OpIndex>,
    ) -> OpIndex {
        rt::local!(args, SmallVector_OpIndex_4);
        SmallVector_OpIndex_4::base_ctor_T_T_d881b::<{ base_kInlineSize_b0ac7 }>(
            args,
            arguments,
            rt::zeroed!(allocator<OpIndex>),
        );
        let _args = rt::guard(args);
        SmallVector_OpIndex_4::push_back(
            args,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            )
            .base,
        );
        let callable = Builtins::CallableFor((*this).isolate_, builtin);
        let descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_04bb::graph_zone(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
            &callable.descriptor(),
            callable.descriptor().GetStackParameterCount(),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            op_or(Operator::kFoldable, Operator::kNoThrow),
            stub_call_mode::kCallCodeObject,
        );
        let ts_descriptor = TSCallDescriptor::Create(
            descriptor,
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_04bb::graph_zone(Self::Asm::<Assembler_GraphVisitor_04bb>(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_5d4db(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Code>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, callable.code())), OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(V::<LazyFrameState>::Invalid()), base_VectorOf_T_256_5c07f::<OpIndex, 4, 16>(args).to_Vector_const_OpIndex_OpIndex(), ts_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn turboshaft_BuildTypedArrayDataPointer_V_Object_V_Word64_85afc(
        this: *mut Self,
        base: V<Object>,
        external: V<WordWithBits<64>>,
    ) -> V<WordWithBits<64>> {
        if (*AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                .base_GraphVisitor_24f2
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        ))
        .MatchZero(V::<Any>::new_T::<Object>(base))
        {
            return external;
        }
        let mut untagged_base =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_BitcastTaggedToWordPtr_V_Object_a4659(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                base,
            );
        // Zero-extend Tagged_t to UintPtr according to current compression
        // scheme so that the addition with |external_pointer| (which already
        // contains compensated offset value) will decompress the tagged value.
        // See JSTypedArray::ExternalPointerCompensationForOnHeapArray() for
        // details.
        untagged_base = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_73b37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_ad33c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(untagged_base)));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_76bea(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(untagged_base), ConstOrV_Word64_usize::new_Word64(external))
    }

    #[inline]
    pub unsafe fn turboshaft_ComputeUnseededHash_V_Word32_e4ab7(
        this: *mut Self,
        value: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        // Must match v8::base::hash32 followed by the kSmiHashMask mask (i.e. the
        // body of SmiHash32 in utils.h). We use rapidhash "mum" on 64-bit
        // targets; on 32-bit targets the Turboshaft ia32 backend has no 64-bit
        // integer instruction selection, so we keep Wang's 32-bit mixer.

        let key = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_29b7a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value));
        let a = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64BitwiseXor_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ba49f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(key), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Constant_usize_e928f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, kRapidhashSecret1)));
        let b = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64BitwiseXor_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ba49f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(key), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Constant_usize_e928f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, kRapidhashSecret2)));
        let lo = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64Mul_ConstOrV_Word64_usize_ConstOrV_Word64_usize_fce5e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(a), ConstOrV_Word64_usize::new_Word64(b));
        let hi = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Uint64MulOverflownBits_ConstOrV_Word64_usize_ConstOrV_Word64_usize_b6f98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(a), ConstOrV_Word64_usize::new_Word64(b));
        let hash = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_6098d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word64BitwiseXor_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ba49f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(lo), ConstOrV_Word64_usize::new_Word64(hi))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_da487(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(hash), ConstOrV_Word32_u32::new(kSmiHashMask))
    }

    #[inline]
    pub unsafe fn turboshaft_TransitionElementsTo_V_JSArray_ElementsKind_ElementsKind_Handle_Map_dae6d(
        this: *mut Self,
        array: V<JSArray>,
        from: ElementsKind,
        to: ElementsKind,
        target_map: Handle<Map>,
    ) {
        if IsSimpleMapChangeTransition(from, to) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_StoreField_T_FieldAccess_ref_V_Any_3282_278d5::<JSArray>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, array, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), V::<Any>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, target_map)));
        } else {
            // Instance migration, call out to the runtime for {array}.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallRuntime_TransitionElementsKind_V_Context_Arguments_ref_4065_b7210(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_NoContextConstant_b4963(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base), &runtime_TransitionElementsKind_Arguments { object: V::<HeapObject>::new_T::<JSArray>(array), target_map: AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, target_map) });
        }
    }

    #[inline]
    pub unsafe fn turboshaft_CompareMapAgainstMultipleMaps_V_Map_ZoneCompactSet_MapRef_ref_3e6b1(
        this: *mut Self,
        heap_object_map: V<Map>,
        maps: *const ZoneCompactSet<MapRef>,
    ) -> V<WordWithBits<32>> {
        if (*maps).is_empty() {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32Constant_i32_26d4b(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                0,
            );
        }
        let mut result = V::<WordWithBits<32>>::new();
        let mut i: usize = 0;
        while i < (*maps).size::<ObjectData>() {
            let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_HeapConstant_T_2471_df115::<Map>(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this))
                    .base_GraphVisitor_24f2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                MapRef::object(&(*maps).op_index(i)),
            );
            if i == 0 {
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(heap_object_map), V::<MaybeObject>::new_T::<Map>(map));
            } else {
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_55b8f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(result), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_87b4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_04bb>(this)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(heap_object_map), V::<MaybeObject>::new_T::<Map>(map))));
            }
            i = i.wrapping_add(1);
        }
        result
    }
}

impl MachineLoweringReducer_ReduceNewArray_Lambda<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb> {
    #[inline]
    pub unsafe fn turboshaft_call_const_bf5d8(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_60924(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_345d6(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f((*this).index as *const Var_Word64_acbe), ConstOrV_Word64_usize::new_Word64(*(*this).length))))
    }
}

impl MachineLoweringReducer_ReduceDoubleArrayMinMax_Lambda<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb> {
    #[inline]
    pub unsafe fn turboshaft_call_const_7695f(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_60924(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_345d6(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f((*this).index as *const Var_Word64_acbe), ConstOrV_Word64_usize::new_Word64(*(*this).array_length))))
    }
}

impl MachineLoweringReducer_CreateSubstring_Lambda_2904<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb> {
    /// TODO(marja): Loop 4 bytes at once.
    #[inline]
    pub unsafe fn turboshaft_call_const_d47e0(this: *const Self) -> V<WordWithBits<32>> {
        // TODO(marja): Loop 4 bytes at once.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_60924(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_345d6(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f((*this).index as *const Var_Word64_acbe), ConstOrV_Word64_usize::new_Word64(*(*this).length_ptr))))
    }
}

impl MachineLoweringReducer_CreateSubstring_Lambda_2915<EmitProjectionReducer_4497, Assembler_GraphVisitor_04bb> {
    #[inline]
    pub unsafe fn turboshaft_call_const_ac2c3(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_60924(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_345d6(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f((*this).index as *const Var_Word64_acbe), ConstOrV_Word64_usize::new_Word64(*(*this).payload_size))))
    }
}

impl MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3101<EmitProjectionReducer_4497> {
    #[inline]
    pub unsafe fn turboshaft_call_u32_const_dd3ca(this: *const Self, offset: u32) -> V<Word> {
        V::<Word>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_6750f(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, (*(*this).other).base, LoadOp_Kind::TaggedBase(), *(*this).mem_rep, 12i32.wrapping_add(offset as i32)))
    }
}

impl MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3105<EmitProjectionReducer_4497> {
    #[inline]
    pub unsafe fn turboshaft_call_u32_const_d34a3(this: *const Self, offset: u32) -> V<Word> {
        let val: usize = match *(*this).chunk_size {
            1 => *(*(*this).chars).op_index(offset as usize) as usize,
            2 => base_ReadUnalignedValue_u8_ptr_48_e18b9::<u16>((*(*this).chars).op_index(offset as usize)) as usize,
            4 => base_ReadUnalignedValue_u8_ptr_48_e18b9::<u32>((*(*this).chars).op_index(offset as usize)) as usize,
            8 => base_ReadUnalignedValue_u8_ptr_48_e18b9::<usize>((*(*this).chars).op_index(offset as usize)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordConstant_usize_WordRepresentation_659ba(
            &raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>(
                (*this).this_,
            ))
            .base_GraphVisitor_24f2
            .base
            .base
            .base
            .base
            .base
            .base
            .base,
            val,
            *(*this).word_rep,
        )
    }
}

impl MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3125<EmitProjectionReducer_4497> {
    #[inline]
    pub unsafe fn turboshaft_call_u32_const_27179(this: *const Self, offset: u32) -> V<Word> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_WordBitwiseXor_V_Word_V_Word_WordRepresentation_d7209(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3101::<EmitProjectionReducer_4497>::turboshaft_call_u32_const_dd3ca((*this).load_chunk, offset), MachineLoweringReducer_TryGenerateShortConstantStringEqual_Lambda_3105::<EmitProjectionReducer_4497>::turboshaft_call_u32_const_d34a3((*this).expected_chunk, offset), *(*this).word_rep)
    }
}

impl MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3190<EmitProjectionReducer_4497> {
    #[inline]
    pub unsafe fn turboshaft_call_V_Object_const_004e5(this: *const Self, value: V<Object>) -> bool {
        let c = Operation::turboshaft_TryCast_const_1024_ea395::<
            ConstantOp,
            { turboshaft_mask_dc9b0 },
            { OpMaskT_ConstantOp_9d80::turboshaft_value_a722d },
        >(Assembler_GraphVisitor_04bb::Get(
            MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_),
            value.base,
        ));
        if c.is_null() {
            return true;
        }
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, (*(*this).this_).broker_, true);
        let _scope = rt::guard(scope);
        let map = HeapObjectRef::map_direct_read(
            &MakeRef_HeapObject((*(*this).this_).broker_, ConstantOp::handle(c)),
            (*(*this).this_).broker_,
        );
        !map.has_value()
            || MapRef::IsSeqOneByteStringMap(OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(
                &mut map.compiler_op_arrow_const_e229c(),
            ))
    }
}

impl MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3207<EmitProjectionReducer_4497> {
    #[inline]
    pub unsafe fn turboshaft_call_const_241f4(this: *const Self) -> V<Smi> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_CallBuiltin_StringFastLocaleCompare_OptionalV_LazyFrameState_V_Context_Arguments_re_b27ba(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(*(*this).frame_state), *(*this).context, &builtin_StringFastLocaleCompare_Arguments { locale_compare_fn: *(*this).locale_compare_fn, left: *(*this).receiver, right: *(*this).compare_str, locales: *(*this).locales }, *(*this).lazy_deopt_on_throw)
    }
}

impl MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3223<EmitProjectionReducer_4497> {
    #[inline]
    pub unsafe fn turboshaft_call_V_Object_const_b6cef(this: *const Self, value: V<Object>) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_37711(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ObjectIsSmi_V_Object_c8839(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, value), branch_hint::kNone), (*this).bailout, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_117d8(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, ConditionWithHint::new(MachineLoweringReducer::<EmitProjectionReducer_4497>::turboshaft_IsSeqOneByteStringMap_V_Map_f4177((*this).this_, AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_LoadMapField_V_Object_SharedFlag_354ba(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, value, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))), branch_hint::kNone), (*this).bailout, rt::zeroed!(__Cr_tuple_ae173));
    }
}

impl
    MachineLoweringReducer_ReduceStringLocaleCompareIntl_Lambda_3259<
        EmitProjectionReducer_4497,
        Assembler_GraphVisitor_04bb,
    >
{
    #[inline]
    pub unsafe fn turboshaft_call_const_1cc99(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_60924(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, &ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_5b2e>>::turboshaft_IntPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f15d2(&raw mut (*MachineLoweringReducer::<EmitProjectionReducer_4497>::Asm::<Assembler_GraphVisitor_04bb>((*this).this_)).base_GraphVisitor_24f2.base.base.base.base.base.base.base, Var_Word64_acbe::turboshaft_to_ConstOrV_Word64_usize_Word64_const_1067_e410f((*this).i as *const Var_Word64_acbe), ConstOrV_Word64_usize::new_Word64(*(*this).min_length_ptr))))
    }
}
