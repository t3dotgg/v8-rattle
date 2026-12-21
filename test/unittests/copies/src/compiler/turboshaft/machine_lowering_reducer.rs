// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::tuple::{TupleBoolLoopLabel, TupleBoolV, TupleConstOrV, TupleSmiConstOrV, TupleV, TupleWord64};
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_30,
    BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_8, BitField,
};
use crate::src::base::flags::{CheckMapsFlags, Flags, bitand_4};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::memory::read_unaligned_value_str;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{MachineSignature, SignatureBuilder};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH, AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode,
    CreateArgumentsType, DOUBLE_SIZE_LOG2, ExternalArrayType, HOLE_NAN_INT64, HOLE_NAN_UPPER32, MAX_INT,
    MAX_SAFE_INTEGER, MAX_SAFE_INTEGER_UINT64, MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK, MIN_INT, OBJECT_ALIGNMENT,
    SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, StubCallMode, TAGGED_SIZE, TAGGED_SIZE_LOG2, UNDEFINED_NAN_UPPER32,
    UnicodeEncoding, WEAK_HEAP_OBJECT_MASK, kJSArgcReceiverSlots,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::DeoptimizeParameters;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{
    BaseTaggedness, CheckForMinusZeroMode, MINUS_ZERO_BITS, MINUS_ZERO_HI_BITS, MINUS_ZERO_LO_BITS,
};
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::js_heap_broker::{UnparkedScopeIfNeeded, make_ref_handle_heap_object};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::{OperatorProperty, bitor};
use crate::src::compiler::simplified_operator::{
    CheckMapsFlag, ElementAccess, ElementsTransition, ElementsTransitionMode, ElementsTransitionWithMultipleSources,
    GrowFastElementsMode,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceMachineLoweringReducer, ConditionWithHint,
    ControlFlowHelperIfStateMachineLoweringReducer, EmitProjectionReducer, Label, LabelBase, LabelBaseLikelyness,
    LabelBaseWord32, LabelBase_2, LabelFixedArray, LabelHeapNumber, LoopLabelWord64, LoopLabel_2, ScopedVar,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinLoadIC, BuiltinNumberToString, BuiltinStringComparison, BuiltinStringEqual, BuiltinStringIndexOf,
    BuiltinStringSubstring, BuiltinToBoolean, BuiltinToObject, CAN_TRIGGER_LAZY_DEOPT, CopyFastSmiOrObjectElements,
    CopyFastSmiOrObjectElementsArguments, FindOrderedHashEntry, FindOrderedHashEntryArguments,
    GROW_FAST_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT, GrowFastElements, GrowFastElementsArguments, LoadICArguments,
    LoadSuperIC, LoadSuperICArguments, NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT, NewArgumentsElements,
    NewArgumentsElementsArguments, NumberToStringArguments, PlainPrimitiveToNumber, PlainPrimitiveToNumberArguments,
    STRING_COMPARISON_CAN_TRIGGER_LAZY_DEOPT, SameValue, SameValueArguments, SameValueNumbersOnly,
    SameValueNumbersOnlyArguments, StringAddNoMapCheck, StringAddNoMapCheckArguments, StringComparisonArguments,
    StringEqualArguments, StringFastLocaleCompare, StringFastLocaleCompareArguments, StringFromCodePointAt,
    StringFromCodePointAtArguments, StringIndexOfArguments, StringSubstringArguments, StringToLowerCaseIntl,
    StringToLowerCaseIntlArguments, StringToNumber, StringToNumberArguments, ToBooleanArguments, ToObjectArguments,
    WeakMapLookupHashIndex, WeakMapLookupHashIndexArguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::define_assembler_macros::{
    goto, goto_2, goto_3, goto_4, goto_5, goto_6, goto_if, goto_if_2, goto_if_3, goto_if_not, goto_if_not_2,
    goto_if_not_3,
};
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, CallTarget, ConstOrV, EagerFrameState, Float, Float32, Float64, LazyFrameState, None_, OpIndex,
    OptionalOpIndex, OptionalV, Untagged, V, Word, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer, MachineLoweringReducerCreateSubstringClosure,
    MachineLoweringReducerCreateSubstringClosure_2, MachineLoweringReducerStringEncoding,
    ReduceDoubleArrayMinMaxClosure, ReduceNewArrayClosure, ReduceStringLocaleCompareIntlClosure, ZERO_BITFIELD,
};
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, BigIntBinopOpKind, BigIntComparisonOpKind, BigIntUnaryOpKind, ChangeOrDeoptOpKind,
    ConstantOp, ConstantOpKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOpKind,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FindOrderedHashEntryOpKind, FloatUnaryOp,
    FloatUnaryOpKind, LoadOpKind, NewArrayOpKind, NumericKind, OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OpMaskT, OperationT, PhiOp, SameValueOpMode, StringAtOpKind,
    StringComparisonOpKind, StringToCaseIntlOpKind, TSCallDescriptor, TransitionAndStoreArrayElementOpKind,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    WordBinopDeoptOnOverflowOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    AbortArguments, RuntimeAbort, RuntimeTransitionElementsKind, StringCharCodeAt, StringCharCodeAtArguments,
    StringToUpperCaseIntl, StringToUpperCaseIntlArguments, TransitionElementsKindArguments,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::bits::which_power_of_two_i32;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::bit::bit_floor;
use crate::src::copies::lib::tuple::{TupleBool, TupleWord32ConstOrV};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bigint::{BigInt, FreshlyAllocatedBigInt};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_shift_size, is_rab_gsab_typed_array_elements_kind, is_simple_map_change_transition,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{ENTRY_KEY_INDEX, EphemeronHashTable, HashTable};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{HashTableHole, TheHole};
use crate::src::objects::instance_type::{
    IS_NOT_INTERNALIZED_MASK, IS_NOT_STRING_MASK, ONE_BYTE_STRING_MAP_BIT, STRING_ENCODING_MASK,
    STRING_MAP_ENCODING_MASK, STRING_REPRESENTATION_MASK, STRING_TAG, TWO_BYTE_STRING_MAP_BIT,
    UniqueMapRangeOfStringType, kInternalizedTag, kNotInternalizedTag, kThinStringTag, kTwoByteStringTag,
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
use crate::src::objects::ordered_hash_table::{NOT_FOUND, OrderedHashMap, OrderedHashTable};
use crate::src::objects::property_details::{PropertyDetails, PropertyKind, PropertyLocation, Representation};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, FlatContent, InternalizedString, ObjectTraitsSeqOneByteString, SeqOneByteString,
    SharedStringAccessGuardIfNeeded, SlicedString, String,
};
use crate::src::objects::union::{JSAny, JSPrimitive, MaybeObject, Number, Numeric, Union};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerMachineLoweringReducer;
use rt::{Place as _, Ptr, Text as _};

impl MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceMachineLoweringReducer>::construct(self);
        self.m().isolate = self.asm().data().isolate();
        self.m().factory = if !self.isolate.is_null() { self.isolate.factory() } else { Ptr::null() };
        self.m().broker = self.asm().data().broker();
        self.m().undetectable_objects_protector = optional_2::<bool>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) { EmitProjectionReducer::<AssemblerOpInterfaceMachineLoweringReducer>::destroy(self); }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerMachineLoweringReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        &self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Untagged> {
        match kind {
            ChangeOrDeoptOpKind::Uint32ToInt32 => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int32_less_than(
                                ConstOrV::from_v(V::<Word32>::cast(input)),
                                <ConstOrV<Word32, u32>>::new(0),
                            ),
                        frame_state,
                        DeoptimizeReason::LostPrecision,
                        feedback,
                    );
                input
            }
            ChangeOrDeoptOpKind::Int64ToInt32 => {
                let i64_input = V::<Word64>::cast(input);
                let i32_ = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_word64_to_word32(ConstOrV::from_v(i64_input));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word64_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_int32_to_int64(ConstOrV::from_v(i32_)),
                                ),
                                ConstOrV::from_v(i64_input),
                            ),
                        frame_state,
                        DeoptimizeReason::LostPrecision,
                        feedback,
                    );
                V::<Untagged>::from_v_word32_word_with_bits(i32_)
            }
            ChangeOrDeoptOpKind::Int64ToAdditiveSafeInteger => {
                let i64_input = V::<Word64>::cast(input);
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK) >> 51 == 0.
                let check_is_zero =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word64_equal(
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word64_shift_right_arithmetic(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .word64_sub(
                                                ConstOrV::from_v(i64_input),
                                                ConstOrV::<Word64, usize, optional_2<usize>>::new(
                                                    MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as usize,
                                                ),
                                            ),
                                        ),
                                        <ConstOrV<Word32, u32>>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH as u32),
                                    ),
                            ),
                            ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                        );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check_is_zero,
                        frame_state,
                        DeoptimizeReason::NotAdditiveSafeInteger,
                        feedback,
                    );
                V::<Untagged>::from_v_word64_word_with_bits(i64_input)
            }
            ChangeOrDeoptOpKind::Uint64ToInt32 => {
                let i64_input = V::<Word64>::cast(input);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint64_less_than_or_equal(
                                ConstOrV::from_v(i64_input),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(MAX_INT as usize),
                            ),
                        frame_state,
                        DeoptimizeReason::LostPrecision,
                        feedback,
                    );
                V::<Untagged>::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .truncate_word64_to_word32(ConstOrV::from_v(i64_input)),
                )
            }
            ChangeOrDeoptOpKind::Uint64ToInt64 => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint64_less_than_or_equal(
                                ConstOrV::from_v(V::<Word64>::cast(input)),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(isize::MAX as usize),
                            ),
                        frame_state,
                        DeoptimizeReason::LostPrecision,
                        feedback,
                    );
                input
            }
            ChangeOrDeoptOpKind::Float64ToInt32 => {
                let f64_input = V::<Float64>::cast(input);
                let i32_ = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_float64_to_int32_overflow_undefined(ConstOrV::from_v(f64_input));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_int32_to_float64(ConstOrV::from_v(i32_)),
                                ),
                                ConstOrV::from_v(f64_input),
                            ),
                        frame_state,
                        DeoptimizeReason::LostPrecisionOrNaN,
                        feedback,
                    );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(i32_),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        let check_negative =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .int32_less_than(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_extract_high_word32(ConstOrV::from_v(f64_input)),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(0),
                                );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_deoptimize_reason(
                                check_negative,
                                frame_state,
                                DeoptimizeReason::MinusZero,
                                feedback,
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                V::<Untagged>::from_v_word32_word_with_bits(i32_)
            }
            ChangeOrDeoptOpKind::Float64ToUint32 => {
                let f64_input = V::<Float64>::cast(input);
                let ui32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_float64_to_uint32_overflow_undefined_2(ConstOrV::from_v(f64_input));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_uint32_to_float64(ConstOrV::from_v(ui32)),
                                ),
                                ConstOrV::from_v(f64_input),
                            ),
                        frame_state,
                        DeoptimizeReason::LostPrecisionOrNaN,
                        feedback,
                    );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(ui32),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        let check_negative =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .int32_less_than(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_extract_high_word32(ConstOrV::from_v(f64_input)),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(0),
                                );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_deoptimize_reason(
                                check_negative,
                                frame_state,
                                DeoptimizeReason::MinusZero,
                                feedback,
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                V::<Untagged>::from_v_word32_word_with_bits(ui32)
            }
            ChangeOrDeoptOpKind::Float64ToAdditiveSafeInteger => {
                let f64_input = V::<Float64>::cast(input);
                let i64_ = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_float64_to_int64_overflow_to_min(ConstOrV::from_v(f64_input));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_int64_to_float64(ConstOrV::from_v(i64_)),
                                ),
                                ConstOrV::from_v(f64_input),
                            ),
                        frame_state,
                        DeoptimizeReason::LostPrecisionOrNaN,
                        feedback,
                    );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word64_equal(
                                        ConstOrV::<Word64, usize, optional_2<usize>>::from_v(i64_),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                                    ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        let check_negative =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .int32_less_than(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_extract_high_word32(ConstOrV::from_v(f64_input)),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(0),
                                );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_deoptimize_reason(
                                check_negative,
                                frame_state,
                                DeoptimizeReason::MinusZero,
                                feedback,
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK) >> 51 == 0.
                let check_is_zero =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word64_equal(
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word64_shift_right_arithmetic(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .word64_sub(
                                                ConstOrV::from_v(i64_),
                                                ConstOrV::<Word64, usize, optional_2<usize>>::new(
                                                    MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as usize,
                                                ),
                                            ),
                                        ),
                                        <ConstOrV<Word32, u32>>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH as u32),
                                    ),
                            ),
                            ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                        );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check_is_zero,
                        frame_state,
                        DeoptimizeReason::NotAdditiveSafeInteger,
                        feedback,
                    );
                V::<Untagged>::from_v_word64_word_with_bits(i64_)
            }
            ChangeOrDeoptOpKind::Float64ToInt64 => {
                let f64_input = V::<Float64>::cast(input);
                let i64_ = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_float64_to_int64_overflow_to_min(ConstOrV::from_v(f64_input));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_int64_to_float64(ConstOrV::from_v(i64_)),
                                ),
                                ConstOrV::from_v(f64_input),
                            ),
                        frame_state,
                        DeoptimizeReason::LostPrecisionOrNaN,
                        feedback,
                    );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word64_equal(
                                        ConstOrV::<Word64, usize, optional_2<usize>>::from_v(i64_),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                                    ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        let check_negative =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .int32_less_than(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_extract_high_word32(ConstOrV::from_v(f64_input)),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(0),
                                );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_deoptimize_reason(
                                check_negative,
                                frame_state,
                                DeoptimizeReason::MinusZero,
                                feedback,
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                V::<Untagged>::from_v_word64_word_with_bits(i64_)
            }
            ChangeOrDeoptOpKind::Float64ToUint64 => {
                let f64_input = V::<Float64>::cast(input);
                let ui64 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_float64_to_uint64_overflow_to_min(ConstOrV::from_v(f64_input));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_uint64_to_float64(ConstOrV::from_v(ui64)),
                                ),
                                ConstOrV::from_v(f64_input),
                            ),
                        frame_state,
                        DeoptimizeReason::LostPrecisionOrNaN,
                        feedback,
                    );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word64_equal(
                                        ConstOrV::<Word64, usize, optional_2<usize>>::from_v(ui64),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                                    ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        let check_negative =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .int32_less_than(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_extract_high_word32(ConstOrV::from_v(f64_input)),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(0),
                                );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_deoptimize_reason(
                                check_negative,
                                frame_state,
                                DeoptimizeReason::MinusZero,
                                feedback,
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                V::<Untagged>::from_v_word64_word_with_bits(ui64)
            }
            ChangeOrDeoptOpKind::Int32ToUint64 => {
                let v32 = V::<Word32>::cast(input);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int32_less_than(ConstOrV::from_v(v32), <ConstOrV<Word32, u32>>::new(0)),
                        frame_state,
                        DeoptimizeReason::OutOfBounds,
                        feedback,
                    );
                V::<Untagged>::from_v_word64_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .change_uint32_to_uint64(ConstOrV::from_v(v32)),
                )
            }
            ChangeOrDeoptOpKind::Int64ToUint64 => {
                let v64 = V::<Word64>::cast(input);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int64_less_than(
                                ConstOrV::from_v(v64),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                            ),
                        frame_state,
                        DeoptimizeReason::OutOfBounds,
                        feedback,
                    );
                V::<Untagged>::from_v_word64_word_with_bits(v64)
            }
            ChangeOrDeoptOpKind::Float64NotHole => {
                let f64_input = V::<Float64>::cast(input);
                // First check whether {value} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if_not(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .float64_equal(
                                        <ConstOrV<Float64, f64>>::from_v(f64_input),
                                        <ConstOrV<Float64, f64>>::from_v(f64_input),
                                    ),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        // ...and only if {value} is a NaN, perform the expensive bit
                        // check. See http://crbug.com/v8/8264 for details.
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_deoptimize_reason(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_equal(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .float64_extract_high_word32(ConstOrV::from_v(f64_input)),
                                        ),
                                        <ConstOrV<Word32, u32>>::new(HOLE_NAN_UPPER32),
                                    ),
                                frame_state,
                                DeoptimizeReason::Hole,
                                feedback,
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_deoptimize_reason(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_equal(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .float64_extract_high_word32(ConstOrV::from_v(f64_input)),
                                        ),
                                        <ConstOrV<Word32, u32>>::new(UNDEFINED_NAN_UPPER32),
                                    ),
                                frame_state,
                                DeoptimizeReason::Hole,
                                feedback,
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                input
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Block cloning only works for branches, but not for `DeoptimizeIf`. On the
            // other hand, explicit control flow makes the overall pipeline and
            // especially the register allocator slower. So we only switch a
            // `DeoptiomizeIf` to a branch if it has a phi input, which indicates that
            // block cloning could be helpful.
            if self.asm().get(condition.base).is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
                if negated {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if_not(ConditionWithHint::new(condition, BranchHint::True), state.p())
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize(frame_state, parameters);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                } else {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(ConditionWithHint::new(condition, BranchHint::False), state.p())
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize(frame_state, parameters);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                return V::invalid();
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineLoweringReducer>::reduce_deoptimize_if_2::<
            V<Word32>,
            V<EagerFrameState>,
        >(self, condition, frame_state, negated, parameters))
    }

    #[inline]
    pub unsafe fn reduce_object_is(
        &self,
        input: V<Object>,
        kind: ObjectIsOpKind,
        input_assumptions: ObjectIsOpInputAssumptions,
    ) -> V<Word32> {
        match kind {
            ObjectIsOpKind::BigInt | ObjectIsOpKind::BigInt64 => {
                // DCHECK_IMPLIES(kind == ObjectIsOp::Kind::BigInt64, Is64());
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                if !matches!(input_assumptions, ObjectIsOpInputAssumptions::BigInt) {
                    if self.needs_heap_object_check(input_assumptions) {
                        // Check for Smi.
                        goto_if_2!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .is_smi(input),
                                BranchHint::None
                            ),
                            done,
                            0,
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                    }
                    // Check for BigInt.
                    let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_map_field(input, SharedFlag::new(false));
                    let is_bigint_map =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(
                                V::from_v_map(map),
                                V::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .heap_constant(self.factory.bigint_map()),
                                ),
                            );
                    goto_if_not_2!(
                        self,
                        ConditionWithHint::new(is_bigint_map, BranchHint::None),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                if matches!(kind, ObjectIsOpKind::BigInt) {
                    goto_4!(self, done, 1, AssemblerOpInterfaceMachineLoweringReducer);
                } else {
                    // DCHECK_EQ(kind, ObjectIsOp::Kind::BigInt64);
                    // We have to perform check for BigInt64 range.
                    let bitfield =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .load_field::<Word32>(input, Ptr::to(&mut AccessBuilder::for_bigint_bitfield()));
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_equal(ConstOrV::from_v(bitfield), <ConstOrV<Word32, u32>>::new(0)),
                            BranchHint::None
                        ),
                        done,
                        1,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                    // Length must be 1.
                    let length_field =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_bitwise_and(
                                ConstOrV::from_v(bitfield),
                                <ConstOrV<Word32, u32>>::new(BIT_FIELD_MASK_8),
                            );
                    goto_if_not_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_equal(
                                    ConstOrV::from_v(length_field),
                                    <ConstOrV<Word32, u32>>::new(1 << BIT_FIELD_SHIFT_8)
                                ),
                            BranchHint::None
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                    // Check if it fits in 64 bit signed int.
                    let lsd = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<Word64>(
                        input,
                        Ptr::to(&mut AccessBuilder::for_bigint_least_significant_digit64()),
                    );
                    let magnitude_check =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint64_less_than_or_equal(
                                ConstOrV::from_v(lsd),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(isize::MAX as usize),
                            );
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(magnitude_check, BranchHint::None),
                        done,
                        1,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                    // The BigInt probably doesn't fit into signed int64. The only
                    // exception is int64_t::min. We check for this.
                    let sign = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_bitwise_and(
                            ConstOrV::from_v(bitfield),
                            <ConstOrV<Word32, u32>>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
                        );
                    let sign_check =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                ConstOrV::from_v(sign),
                                <ConstOrV<Word32, u32>>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
                            );
                    goto_if_not_2!(
                        self,
                        ConditionWithHint::new(sign_check, BranchHint::None),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                    let min_check =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word64_equal(
                                ConstOrV::from_v(lsd),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(isize::MIN as usize),
                            );
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(min_check, BranchHint::None),
                        done,
                        1,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                    goto_4!(self, done, 0, AssemblerOpInterfaceMachineLoweringReducer);
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::Undetectable
            | ObjectIsOpKind::Callable
            | ObjectIsOpKind::Constructor
            | ObjectIsOpKind::DetectableCallable
            | ObjectIsOpKind::NonCallable
            | ObjectIsOpKind::Receiver
            | ObjectIsOpKind::ReceiverOrNullOrUndefined => {
                if kind == ObjectIsOpKind::Undetectable {
                    if self.depend_on_no_undetectable_objects_protector() {
                        // {undefined} and {null} are the first two objects of the cage, one
                        // right behind the other, so a pointer to an object is one of them if
                        // its distance to {undefined} is a multiple of TAGGED_SIZE and not
                        // larger than that of {null}. A Smi has an odd distance.
                        let max_distance = crate::static_roots::NullValue - crate::static_roots::UndefinedValue;
                        let distance =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_sub(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .truncate_word_ptr_to_word32(
                                            ConstOrV::from_v(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(input),
                                            ),
                                        ),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(crate::static_roots::UndefinedValue),
                                );
                        return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(distance),
                                        <ConstOrV<Word32, u32>>::new(!max_distance),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(0),
                            );
                    }
                }
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::False
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                // Fast check for null_or_undefined before loading the map, if helpful.
                if matches!(kind, ObjectIsOpKind::ReceiverOrNullOrUndefined) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .uint32_less_than_or_equal(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .truncate_word_ptr_to_word32(
                                            ConstOrV::from_v(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .bitcast_heap_object_to_word_ptr_2(V::cast(input))
                                            )
                                        )
                                    ),
                                    <ConstOrV<Word32, u32>>::new(crate::static_roots::NullValue)
                                ),
                            BranchHint::None
                        ),
                        done,
                        1,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                // Load bitfield from map.
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                let bitfield =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<Word32>(V::from_v_map(map), Ptr::to(&mut AccessBuilder::for_map_bit_field()));
                let mut check = V::<Word32>::new();
                match kind {
                    ObjectIsOpKind::Callable => {
                        check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                <ConstOrV<Word32, u32>>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(bitfield),
                                        <ConstOrV<Word32, u32>>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                                    ),
                                ),
                            );
                    }
                    ObjectIsOpKind::Constructor => {
                        check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                <ConstOrV<Word32, u32>>::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as u32),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(bitfield),
                                        <ConstOrV<Word32, u32>>::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as u32),
                                    ),
                                ),
                            );
                    }
                    ObjectIsOpKind::DetectableCallable => {
                        check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                <ConstOrV<Word32, u32>>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(bitfield),
                                        <ConstOrV<Word32, u32>>::new(
                                            BitField::<bool, 0, 1, u8>::MASK_BOOL as u32
                                                | BitField::<bool, 1, 1, u8>::MASK_BOOL as u32,
                                        ),
                                    ),
                                ),
                            );
                    }
                    ObjectIsOpKind::NonCallable | ObjectIsOpKind::Receiver => {
                        if kind == ObjectIsOpKind::NonCallable {
                            check =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::new(0),
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .word32_bitwise_and(
                                                ConstOrV::from_v(bitfield),
                                                <ConstOrV<Word32, u32>>::new(
                                                    BitField::<bool, 0, 1, u8>::MASK_BOOL as u32,
                                                ),
                                            ),
                                        ),
                                    );
                            goto_if_not_2!(
                                self,
                                ConditionWithHint::new(check, BranchHint::None),
                                done,
                                0,
                                AssemblerOpInterfaceMachineLoweringReducer
                            );
                        }
                        check = self
                            .js_any_is_not_primitive_heap_object::<AssemblerMachineLoweringReducer, List1>(input, map);
                    }
                    ObjectIsOpKind::ReceiverOrNullOrUndefined => {
                        // Null and Undefined have already been checked before loading the
                        // map.
                        check = self
                            .js_any_is_not_primitive_heap_object::<AssemblerMachineLoweringReducer, List1>(input, map);
                    }
                    ObjectIsOpKind::Undetectable => {
                        check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                <ConstOrV<Word32, u32>>::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(bitfield),
                                        <ConstOrV<Word32, u32>>::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32),
                                    ),
                                ),
                            );
                    }
                    _ => {
                        unreachable!();
                    }
                }
                goto!(self, done, check, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::Smi => {
                // If we statically know that this is a heap object, it cannot be a Smi.
                if !self.needs_heap_object_check(input_assumptions) {
                    return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_constant_i32(0);
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).is_smi(input)
            }
            ObjectIsOpKind::Number => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::None
                        ),
                        done,
                        1,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::<MaybeObject>::from_v_map(map), V::<MaybeObject>::from_v_map(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant::<Map, Handle_2<Map>>(self.factory.heap_number_map()))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::NumberOrUndefined => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::None
                        ),
                        done,
                        1,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(
                                V::from_v_map(map),
                                V::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .heap_constant(self.factory.heap_number_map())
                                )
                            ),
                        BranchHint::None
                    ),
                    done,
                    1,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::<MaybeObject>::from_v_map(map), V::<MaybeObject>::from_v_map(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant::<Map, Handle_2<Map>>(self.factory.undefined_map()))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::NumberFitsInt32 => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::None
                        ),
                        done,
                        1,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                goto_if_not_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(
                                V::from_v_map(map),
                                V::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .heap_constant(self.factory.heap_number_map())
                                )
                            ),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_is(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_heap_number_value(V::<HeapNumber>::cast(input)), NumericKind::Int32), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::NumberOrBigInt => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // DCHECK_NE(input_assumptions, ObjectIsOp::InputAssumptions::kBigInt);
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::None
                        ),
                        done,
                        1,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(
                                V::from_v_map(map),
                                V::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .heap_constant(self.factory.heap_number_map())
                                )
                            ),
                        BranchHint::None
                    ),
                    done,
                    1,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::<MaybeObject>::from_v_map(map), V::<MaybeObject>::from_v_map(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant::<Map, Handle_2<Map>>(self.factory.bigint_map()))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::StringOrOddball => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::None
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                let instance_type =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_instance_type_field(map);
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(instance_types::ODDBALL_TYPE as u32)
                            ),
                        BranchHint::None
                    ),
                    done,
                    1,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).is_string_map(V::<HeapObject>::from_v_map(map)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::String => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::None
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).is_string_map(V::<HeapObject>::from_v_map(map)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::Symbol => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::None
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).truncate_word_ptr_to_word32(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).bitcast_heap_object_to_word_ptr_2(V::<HeapObject>::from_v_map(map))))), <ConstOrV<Word32, u32>>::new(crate::static_roots::SymbolMap)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::ArrayBufferView => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::None
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                // Load instance type from map.
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                let instance_type =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_instance_type_field(map);
                let mut check: V<Word32> = match kind {
                    ObjectIsOpKind::ArrayBufferView => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_sub(
                                        ConstOrV::from_v(instance_type),
                                        <ConstOrV<Word32, u32>>::new(
                                            instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as u32,
                                        ),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(
                                    (instance_types::LAST_JS_ARRAY_BUFFER_VIEW_TYPE as u32)
                                        .wrapping_sub(instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as u32)
                                        .wrapping_add(1),
                                ),
                            )
                    }
                    _ => unreachable!(),
                };
                goto!(self, done, check, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::InternalizedString => {
                // DCHECK_EQ(input_assumptions, ObjectIsOp::InputAssumptions::kHeapObject);
                // Load instance type from map.
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                let instance_type =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_instance_type_field(map);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_bitwise_and(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK),
                            ),
                    ),
                    <ConstOrV<Word32, u32>>::new(kInternalizedTag),
                )
            }
            ObjectIsOpKind::StringOrStringWrapper => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check for Smi if necessary.
                if self.needs_heap_object_check(input_assumptions) {
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .is_smi(input),
                            BranchHint::None
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                // Load instance type from map.
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(input, SharedFlag::new(false));
                let instance_type =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_instance_type_field(map);
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(instance_types::FIRST_NONSTRING_TYPE as u32)
                            ),
                        BranchHint::None
                    ),
                    done,
                    1,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_if_not_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(instance_types::JS_PRIMITIVE_WRAPPER_TYPE as u32)
                            ),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                let bitfield2 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<Word32>(V::from_v_map(map), Ptr::to(&mut AccessBuilder::for_map_bit_field2()));
                let elements_kind =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_bitwise_and(
                            ConstOrV::from_v(bitfield2),
                            <ConstOrV<Word32, u32>>::new(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32),
                        );
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                <ConstOrV<Word32, u32>>::new(
                                    ((ElementsKind::FAST_STRING_WRAPPER_ELEMENTS as i32) << BIT_FIELD_SHIFT_2) as u32
                                ),
                                ConstOrV::from_v(elements_kind)
                            ),
                        BranchHint::None
                    ),
                    done,
                    1,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                let mut check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word32_equal(
                        <ConstOrV<Word32, u32>>::new(
                            ((ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS as i32) << BIT_FIELD_SHIFT_2) as u32,
                        ),
                        ConstOrV::from_v(elements_kind),
                    );
                goto!(self, done, check, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_float_is(&self, value: V<Float>, kind: NumericKind, rep: FloatRepresentation) -> V<Word32> {
        if eq(rep.base.base, FloatRepresentation::float32().base.base) {
            match kind {
                NumericKind::Finite => {
                    let value_f32 = V::<Float32>::cast(value);
                    let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .float32_sub(ConstOrV::from_v(value_f32), ConstOrV::from_v(value_f32));
                    return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .float32_equal(ConstOrV::from_v(diff), ConstOrV::from_v(diff));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        // DCHECK_EQ(rep, FloatRepresentation::Float64());
        let value_f64 = V::<Float64>::cast(value);
        match kind {
            NumericKind::Float64Hole => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                <ConstOrV<Float64, f64>>::from_v(value_f64),
                                <ConstOrV<Float64, f64>>::from_v(value_f64)
                            ),
                        BranchHint::True
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_extract_high_word32(<ConstOrV<Float64, f64>>::from_v(value_f64))), <ConstOrV<Word32, u32>>::new(HOLE_NAN_UPPER32)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Float64Undefined => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                <ConstOrV<Float64, f64>>::from_v(value_f64),
                                <ConstOrV<Float64, f64>>::from_v(value_f64)
                            ),
                        BranchHint::True
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_extract_high_word32(<ConstOrV<Float64, f64>>::from_v(value_f64))), <ConstOrV<Word32, u32>>::new(UNDEFINED_NAN_UPPER32)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Float64UndefinedOrHole => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                <ConstOrV<Float64, f64>>::from_v(value_f64),
                                <ConstOrV<Float64, f64>>::from_v(value_f64)
                            ),
                        BranchHint::True
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_extract_high_word32(ConstOrV::from_v(value_f64));
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(ConstOrV::from_v(hi), <ConstOrV<Word32, u32>>::new(UNDEFINED_NAN_UPPER32)),
                        BranchHint::None
                    ),
                    done,
                    1,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(hi), <ConstOrV<Word32, u32>>::new(HOLE_NAN_UPPER32)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Finite => {
                let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_sub(ConstOrV::from_v(value_f64), ConstOrV::from_v(value_f64));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_equal(ConstOrV::from_v(diff), ConstOrV::from_v(diff))
            }
            NumericKind::Integer => {
                let trunc = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_round_to_zero(ConstOrV::from_v(value_f64));
                let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_sub(ConstOrV::from_v(value_f64), ConstOrV::from_v(trunc));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_equal(ConstOrV::from_v(diff), <ConstOrV<Float64, f64>>::new(0.0))
            }
            NumericKind::SafeInteger => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                let trunc = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_round_to_zero(ConstOrV::from_v(value_f64));
                let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_sub(ConstOrV::from_v(value_f64), ConstOrV::from_v(trunc));
                goto_if_not_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(ConstOrV::from_v(diff), <ConstOrV<Float64, f64>>::new(0.0)),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                let in_range = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_less_than_or_equal(
                        ConstOrV::from_v(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .float64_abs(ConstOrV::from_v(trunc)),
                        ),
                        <ConstOrV<Float64, f64>>::new(MAX_SAFE_INTEGER),
                    );
                goto!(self, done, in_range, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Int32 => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                let v32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_float64_to_int32_overflow_undefined(ConstOrV::from_v(value_f64));
                goto_if_not_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                ConstOrV::from_v(value_f64),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_int32_to_float64(ConstOrV::from_v(v32))
                                )
                            ),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(v32),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        // Checking -0.
                        goto_if_2!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .int32_less_than(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .float64_extract_high_word32(ConstOrV::from_v(value_f64))
                                        ),
                                        <ConstOrV<Word32, u32>>::new(0)
                                    ),
                                BranchHint::None
                            ),
                            done,
                            0,
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                goto_4!(self, done, 1, AssemblerOpInterfaceMachineLoweringReducer);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Smi => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                let v32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_float64_to_int32_overflow_undefined(ConstOrV::from_v(value_f64));
                goto_if_not_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                ConstOrV::from_v(value_f64),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_int32_to_float64(ConstOrV::from_v(v32))
                                )
                            ),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(v32),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        // Checking -0.
                        goto_if_2!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .int32_less_than(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .float64_extract_high_word32(ConstOrV::from_v(value_f64))
                                        ),
                                        <ConstOrV<Word32, u32>>::new(0)
                                    ),
                                BranchHint::None
                            ),
                            done,
                            0,
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let add = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .int32_add_check_overflow(ConstOrV::from_v(v32), ConstOrV::from_v(v32));
                let overflow = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .projection::<1, _, 32>(add);
                goto_if_2!(
                    self,
                    ConditionWithHint::new(overflow, BranchHint::None),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_4!(self, done, 1, AssemblerOpInterfaceMachineLoweringReducer);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::MinusZero => {
                if is64() {
                    let value64 =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .bitcast_float64_to_word64(ConstOrV::from_v(value_f64));
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word64_equal(
                        ConstOrV::from_v(value64),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(MINUS_ZERO_BITS as usize),
                    )
                } else {
                    rt::object!(
                        done = Label::<LabelBase<false, Word32>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    let value_lo =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_extract_low_word32(ConstOrV::from_v(value_f64));
                    goto_if_not_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_equal(
                                    ConstOrV::from_v(value_lo),
                                    <ConstOrV<Word32, u32>>::new(MINUS_ZERO_LO_BITS as u32)
                                ),
                            BranchHint::None
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                    let value_hi =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_extract_high_word32(ConstOrV::from_v(value_f64));
                    goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(value_hi), <ConstOrV<Word32, u32>>::new(MINUS_ZERO_HI_BITS as u32)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                    let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                        .parts()
                        .1;
                    result
                }
            }
            NumericKind::NaN => {
                let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_equal(ConstOrV::from_v(value_f64), ConstOrV::from_v(value_f64));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word32_equal(ConstOrV::from_v(diff), <ConstOrV<Word32, u32>>::new(0))
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_object_is_numeric_value(
        &self,
        input: V<Object>,
        kind: NumericKind,
        input_rep: FloatRepresentation,
    ) -> V<Word32> {
        // DCHECK_EQ(input_rep, FloatRepresentation::Float64());
        rt::object!(
            done = Label::<LabelBase<false, Word32>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        match kind {
            NumericKind::Finite
            | NumericKind::Integer
            | NumericKind::SafeInteger
            | NumericKind::Int32
            | NumericKind::Smi => {
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .is_smi(input),
                        BranchHint::None
                    ),
                    done,
                    1,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
            }
            NumericKind::MinusZero | NumericKind::NaN => {
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .is_smi(input),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
            }
            NumericKind::Float64Hole | NumericKind::Float64Undefined | NumericKind::Float64UndefinedOrHole => {
                unreachable!();
            }
        }
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_map_field(input, SharedFlag::new(false));
        goto_if_not_2!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(
                    V::from_v_map(map),
                    V::from_v_map(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .heap_constant(self.factory.heap_number_map())
                    )
                ),
                BranchHint::None
            ),
            done,
            0,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        let value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_heap_number_value(V::cast(input));
        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_is(value, kind), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_convert(&self, input: V<Object>, from: ConvertOpKind, to: ConvertOpKind) -> V<Object> {
        match to {
            ConvertOpKind::Number => if matches!(from, ConvertOpKind::PlainPrimitive) { V::<Object>::from_v_number(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<PlainPrimitiveToNumber, _, Number, { PlainPrimitiveToNumber::FUNCTION }, { PlainPrimitiveToNumber::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut PlainPrimitiveToNumberArguments { input: V::cast(input) }))) } else { V::<Object>::from_v_number(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<StringToNumber, _, Number, { StringToNumber::FUNCTION }, { StringToNumber::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut StringToNumberArguments { input: V::cast(input) }))) }
            ConvertOpKind::Boolean => V::<Object>::from_v_boolean(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<BuiltinToBoolean, _, Boolean, { BuiltinToBoolean::FUNCTION }, { BuiltinToBoolean::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut ToBooleanArguments { input }))),
            ConvertOpKind::String => V::<Object>::from_v_string(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<BuiltinNumberToString, _, String, { BuiltinNumberToString::FUNCTION }, { BuiltinNumberToString::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut NumberToStringArguments { input: V::cast(input) }))),
            ConvertOpKind::Smi => {
    // DCHECK_EQ(from, ConvertOp::Kind::kNumberOrOddball);
                rt::object!(done = Label::<LabelBase<false, Smi>>::construct(self.p(), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_goto_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(input), BranchHint::True), done, Ptr::to(&mut TupleSmiConstOrV::new(V::<Smi>::cast(input))));
                let value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_field::<Float64>(input, Ptr::to(&mut AccessBuilder::for_heap_number_or_oddball_value()));
                goto_5!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tag_smi(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).reversible_float64_to_int32(<ConstOrV<Float64, f64>>::from_v(value)))), AssemblerOpInterfaceMachineLoweringReducer);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind(done, SourceLocation::current_if_debug()).parts().1;
                V::<Object>::from_v_smi(result)
            }
            ConvertOpKind::HeapObject => {
    // DCHECK_EQ(from, ConvertOp::Kind::kObject);
                rt::object!(ScopedVar<HeapObject, AssemblerMachineLoweringReducer>, result = ScopedVar::<HeapObject, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, V<HeapObject>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.p(), V::<HeapObject>::cast(input)));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(input), BranchHint::False), state.p()) {
                        result.assign::<V<HeapObject>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(V::<HeapObject>::from_v_heap_number(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).convert_int32_to_heap_number(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::cast(input)))));
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_end_if(state.p());
                }
                result.to_v_2::<Object, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>()
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive(
        &self,
        input: V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<JSPrimitive> {
        match kind {
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt => {
                // DCHECK(Is64());
                // DCHECK_EQ(input_rep, RegisterRepresentation::word64());
                let input_w64 = V::<Word64>::cast(input);
                rt::object!(
                    done = Label::<LabelBase<false, BigInt>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // BigInts with value 0 must be of size 0 (canonical form).
                goto_if_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word64_equal(
                                ConstOrV::from_v(input_w64),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(0)
                            ),
                        BranchHint::None
                    ),
                    done,
                    self.allocate_bigint(V::invalid(), V::invalid()),
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_bitwise_or(
                                <ConstOrV<Word32, u32>>::new(BitField::<u32, 8, 24, u32>::encode::<
                                    { BitField::<u32, 8, 24, u32>::MAX },
                                    { BIT_FIELD_SHIFT_8 },
                                >(1)),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .truncate_word64_to_word32(ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word64_shift_right_logical(
                                            ConstOrV::from_v(input_w64),
                                            <ConstOrV<Word32, u32>>::new((63 - BIT_FIELD_SHIFT_0) as u32),
                                        ),
                                    )),
                                ),
                            );
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word64_shift_right_arithmetic(
                                ConstOrV::from_v(input_w64),
                                <ConstOrV<Word32, u32>>::new(63),
                            );
                    let absolute_value =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word64_sub(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word64_bitwise_xor(ConstOrV::from_v(input_w64), ConstOrV::from_v(sign_mask)),
                                ),
                                ConstOrV::from_v(sign_mask),
                            );
                    goto!(
                        self,
                        done,
                        self.allocate_bigint(bitfield, absolute_value),
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                } else {
                    // DCHECK_EQ(input_interpretation, ConvertUntaggedToJSPrimitiveOp::InputInterpretation::Unsigned);
                    let bitfield: u32 = 256;
                    goto!(
                        self,
                        done,
                        self.allocate_bigint(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_constant(bitfield),
                            input_w64
                        ),
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v_bigint(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    let input_w32 = V::<Word32>::cast(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        if smi_values_are32_bits() {
                            return V::from_v_smi(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tag_smi(ConstOrV::from_v(input_w32)),
                            );
                        }
                        // DCHECK(smi_values_are31_bits());
                        rt::object!(
                            done = Label::<LabelBase<false, Number>>::construct(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            overflow = Label::<LabelBase_2<false>>::construct_stack_bottom(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        self.tag_smi_or_overflow::<AssemblerMachineLoweringReducer, List1>(input_w32, overflow, done);
                        let is_bound_1001 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_label(overflow, SourceLocation::current_if_debug())
                                .parts()
                                .0;
                        if is_bound_1001 {
                            goto_2!(
                                self,
                                done,
                                self.allocate_heap_number::<AssemblerMachineLoweringReducer, List1>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(input_w32))
                                )
                            );
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        V::<JSPrimitive>::from_v_number(result)
                    } else {
                        let _cmp =
                            matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned);
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            done = Label::<LabelBase<false, Number>>::construct(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_goto_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .uint32_less_than_or_equal(
                                        ConstOrV::from_v(input_w32),
                                        <ConstOrV<Word32, u32>>::new(Smi::MAX_VALUE as u32),
                                    ),
                                    BranchHint::None,
                                ),
                                done,
                                Ptr::to(&mut TupleV::<V<Number>>::from_value_2::<_, Smi>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .tag_smi(<ConstOrV<Word32, u32>>::from_v(input_w32)),
                                )),
                            );
                        goto_2!(
                            self,
                            done,
                            self.allocate_heap_number::<AssemblerMachineLoweringReducer, List1>(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .change_uint32_to_float64(<ConstOrV<Word32, u32>>::from_v(input_w32))
                            )
                        );
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        V::<JSPrimitive>::from_v_number(result)
                    }
                } else if eq(input_rep.base, RegisterRepresentation::word64().base) {
                    let input_w64 = V::<Word64>::cast(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        rt::object!(
                            done = Label::<LabelBase<false, Number>>::construct(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            outside_smi_range = Label::<LabelBase_2<false>>::construct_stack_bottom(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        let v32 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .truncate_word64_to_word32(ConstOrV::from_v(input_w64));
                        let v64 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .change_int32_to_int64(ConstOrV::from_v(v32));
                        goto_if_not!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word64_equal(ConstOrV::from_v(v64), ConstOrV::from_v(input_w64)),
                                BranchHint::None
                            ),
                            outside_smi_range,
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        self.tag_smi_or_overflow::<AssemblerMachineLoweringReducer, List1>(
                            v32,
                            outside_smi_range,
                            done,
                        );
                        let is_bound_1038 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_label(outside_smi_range, SourceLocation::current_if_debug())
                                .parts()
                                .0;
                        if is_bound_1038 {
                            goto_2!(
                                self,
                                done,
                                self.allocate_heap_number::<AssemblerMachineLoweringReducer, List1>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .change_int64_to_float64(ConstOrV::<
                                        Word64,
                                        usize,
                                        optional_2<usize>,
                                    >::from_v(
                                        input_w64
                                    ))
                                )
                            );
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        V::<JSPrimitive>::from_v_number(result)
                    } else {
                        let _cmp =
                            matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned);
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            done = Label::<LabelBase<false, Number>>::construct(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_goto_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .uint64_less_than_or_equal(
                                        ConstOrV::from_v(input_w64),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(Smi::MAX_VALUE as usize),
                                    ),
                                    BranchHint::None,
                                ),
                                done,
                                Ptr::to(&mut TupleV::<V<Number>>::from_value_2::<_, Smi>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .tag_smi(<ConstOrV<Word32, u32>>::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .truncate_word64_to_word32(ConstOrV::<
                                            Word64,
                                            usize,
                                            optional_2<usize>,
                                        >::from_v(
                                            input_w64
                                        )),
                                    )),
                                )),
                            );
                        goto_2!(
                            self,
                            done,
                            self.allocate_heap_number::<AssemblerMachineLoweringReducer, List1>(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .change_int64_to_float64(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(
                                        input_w64
                                    ))
                            )
                        );
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        V::<JSPrimitive>::from_v_number(result)
                    }
                } else {
                    // DCHECK_EQ(input_rep, RegisterRepresentation::Float64());
                    let input_f64 = V::<Float64>::cast(input);
                    rt::object!(
                        done = Label::<LabelBase<false, Number>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        outside_smi_range = Label::<LabelBase_2<false>>::construct_stack_bottom(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    let v32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .truncate_float64_to_int32_overflow_undefined(ConstOrV::from_v(input_f64));
                    goto_if_not!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .float64_equal(
                                    ConstOrV::from_v(input_f64),
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .change_int32_to_float64(ConstOrV::from_v(v32))
                                    )
                                ),
                            BranchHint::None
                        ),
                        outside_smi_range,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                    if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(v32),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                state.p(),
                            )
                        {
                            goto_if!(
                                self,
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .int32_less_than(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .float64_extract_high_word32(ConstOrV::from_v(input_f64))
                                        ),
                                        <ConstOrV<Word32, u32>>::new(0)
                                    ),
                                    BranchHint::None
                                ),
                                outside_smi_range,
                                AssemblerOpInterfaceMachineLoweringReducer
                            );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    self.tag_smi_or_overflow::<AssemblerMachineLoweringReducer, List1>(v32, outside_smi_range, done);
                    let is_bound_1084 =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_label(outside_smi_range, SourceLocation::current_if_debug())
                            .parts()
                            .0;
                    if is_bound_1084 {
                        goto_2!(
                            self,
                            done,
                            self.allocate_heap_number::<AssemblerMachineLoweringReducer, List1>(input_f64)
                        );
                    }
                    let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                        .parts()
                        .1;
                    V::<JSPrimitive>::from_v_number(result)
                }
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber => {
                let f64_input: V<Float64> = if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .change_int32_to_float64(ConstOrV::from_v(V::<Word32>::cast(input)))
                } else {
                    V::<Float64>::cast(input)
                };
                V::<JSPrimitive>::from_v_heap_number(
                    self.allocate_heap_number::<AssemblerMachineLoweringReducer, List1>(f64_input),
                )
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined => {
                // DCHECK_EQ(input_rep, RegisterRepresentation::Float64());
                let input_f64 = V::<Float64>::cast(input);
                // DCHECK_EQ(input_interpretation, any_of(ConvertUntaggedToJSPrimitiveOp::InputInterpretation:: DoubleOrHole,
                //     ConvertUntaggedToJSPrimitiveOp::InputInterpretation:: DoubleOrUndefined,
                //     ConvertUntaggedToJSPrimitiveOp::InputInterpretation:: DoubleOrUndefinedOrHole));
                rt::object!(
                    done = LabelHeapNumber::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    allocate_heap_number = Label::<LabelBase_2<false>>::construct_stack_bottom(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // First check whether {input} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .float64_is_nan(input_f64),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        // ...and only if {input} is a NaN, perform the expensive signaling
                        // NaN bit check. See http://crbug.com/v8/8264 for details.
                        let mut need_hole_check = false;
                        let mut need_undefined_check = false;
                        match input_interpretation {
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrHole => {
                                need_hole_check = true;
                            }
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole
                            | ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefined => {
                                if input_interpretation
                                    == ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole
                                {
                                    need_hole_check = true;
                                }
                                need_undefined_check = true;
                            }
                            _ => {
                                unreachable!();
                            }
                        }
                        let mut high_word = OptionalV::<Word32>::new();
                        if need_hole_check {
                            high_word = OptionalV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .float64_extract_high_word32(ConstOrV::from_v(input_f64)),
                            );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_goto_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word32_equal(
                                            ConstOrV::from_v(high_word.value()),
                                            <ConstOrV<Word32, u32>>::new(HOLE_NAN_UPPER32),
                                        ),
                                        BranchHint::None,
                                    ),
                                    done,
                                    Ptr::to(
                                        &mut TupleV::<V<Union<HeapNumber, Undefined>>>::from_value_2::<_, Undefined>(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant::<Undefined, Handle_2<Undefined>>(
                                                self.factory.undefined_value(),
                                            ),
                                        ),
                                    ),
                                );
                        }
                        if need_undefined_check {
                            if !high_word.has_value() {
                                high_word = OptionalV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .float64_extract_high_word32(ConstOrV::from_v(input_f64)),
                                );
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_goto_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word32_equal(
                                            ConstOrV::from_v(high_word.value()),
                                            <ConstOrV<Word32, u32>>::new(UNDEFINED_NAN_UPPER32),
                                        ),
                                        BranchHint::None,
                                    ),
                                    done,
                                    Ptr::to(
                                        &mut TupleV::<V<Union<HeapNumber, Undefined>>>::from_value_2::<_, Undefined>(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant::<Undefined, Handle_2<Undefined>>(
                                                self.factory.undefined_value(),
                                            ),
                                        ),
                                    ),
                                );
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleV::<V<Union<HeapNumber, Undefined>>>::from_value_2::<_, HeapNumber>(
                            self.allocate_heap_number::<AssemblerMachineLoweringReducer, List1>(input_f64),
                        )),
                    );
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v_heap_number_union(result)
            }
            // DCHECK_EQ(input_rep, RegisterRepresentation::word32());
            // DCHECK_EQ(input_interpretation, ConvertUntaggedToJSPrimitiveOp::InputInterpretation::Signed);
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => V::<JSPrimitive>::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .tag_smi(ConstOrV::from_v(V::<Word32>::cast(input))),
            ),
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean => {
                // DCHECK_EQ(input_rep, RegisterRepresentation::word32());
                // DCHECK_EQ(input_interpretation, ConvertUntaggedToJSPrimitiveOp::InputInterpretation::Signed);
                rt::object!(
                    done = Label::<LabelBase<false, Boolean>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(V::cast(input), BranchHint::None),
                            state.p(),
                        )
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_goto(
                                done,
                                Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, True>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .heap_constant::<True, Handle_2<True>>(self.factory.true_value()),
                                )),
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_goto(
                                done,
                                Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, False>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .heap_constant::<False, Handle_2<False>>(self.factory.false_value()),
                                )),
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v_boolean(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {
                // DCHECK_EQ(input_rep, RegisterRepresentation::word32());
                let input_w32 = V::<Word32>::cast(input);
                match input_interpretation {
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode => V::<JSPrimitive>::from_v_string(
                        self.string_from_single_char_code::<AssemblerMachineLoweringReducer, List1>(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_bitwise_and(ConstOrV::from_v(input_w32), <ConstOrV<Word32, u32>>::new(0xFFFF)),
                        ),
                    ),
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint => V::<JSPrimitive>::from_v_string(
                        self.string_from_single_code_point::<AssemblerMachineLoweringReducer, List1>(
                            input_w32,
                            UnicodeEncoding::UTF32,
                        ),
                    ),
                    _ => unreachable!(),
                }
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_word_to_smi_or_deopt(
        &self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertWordToSmiOrDeoptOpInputInterpretation,
        feedback: Ptr<FeedbackSource>,
    ) -> V<JSPrimitive> {
        if eq(input_rep.base, RegisterRepresentation::word32().base) {
            let input_w32 = V::<Word32>::cast(input);
            if matches!(input_interpretation, ConvertWordToSmiOrDeoptOpInputInterpretation::Signed) {
                let test = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .int32_add_check_overflow(ConstOrV::from_v(input_w32), ConstOrV::from_v(input_w32));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .projection::<1, _, 32>(test),
                        frame_state,
                        DeoptimizeReason::LostPrecision,
                        feedback,
                    );
                V::<JSPrimitive>::from_v_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .bitcast_word32_to_smi(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .projection::<0, _, 32>(test),
                        ),
                )
            } else {
                // DCHECK_EQ(input_interpretation, ConvertWordToSmiOrDeoptOp::InputInterpretation::Unsigned);
                let check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .uint32_less_than_or_equal(
                        ConstOrV::from_v(input_w32),
                        <ConstOrV<Word32, u32>>::new(Smi::MAX_VALUE as u32),
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(check, frame_state, DeoptimizeReason::LostPrecision, feedback);
                V::<JSPrimitive>::from_v_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .tag_smi(ConstOrV::from_v(input_w32)),
                )
            }
        } else {
            // DCHECK_EQ(input_rep, RegisterRepresentation::word64());
            let input_w64 = V::<Word64>::cast(input);
            if matches!(input_interpretation, ConvertWordToSmiOrDeoptOpInputInterpretation::Signed) {
                let i32_ = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_word64_to_word32(ConstOrV::from_v(input_w64));
                let check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word64_equal(
                        ConstOrV::from_v(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .change_int32_to_int64(ConstOrV::from_v(i32_)),
                        ),
                        ConstOrV::from_v(input_w64),
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(check, frame_state, DeoptimizeReason::LostPrecision, feedback);
                let test = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .int32_add_check_overflow(ConstOrV::from_v(i32_), ConstOrV::from_v(i32_));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .projection::<1, _, 32>(test),
                        frame_state,
                        DeoptimizeReason::LostPrecision,
                        feedback,
                    );
                V::<JSPrimitive>::from_v_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .bitcast_word32_to_smi(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .projection::<0, _, 32>(test),
                        ),
                )
            } else {
                // DCHECK_EQ(input_interpretation, ConvertWordToSmiOrDeoptOp::InputInterpretation::Unsigned);
                let check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .uint64_less_than_or_equal(
                        ConstOrV::from_v(input_w64),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(Smi::MAX_VALUE as usize),
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(check, frame_state, DeoptimizeReason::LostPrecision, feedback);
                V::<JSPrimitive>::from_v_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tag_smi(
                        ConstOrV::from_v(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .truncate_word64_to_word32(ConstOrV::from_v(input_w64)),
                        ),
                    ),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged(
        &self,
        object: V<JSPrimitive>,
        kind: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Untagged> {
        match kind {
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32 => {
                if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) {
                    V::<Untagged>::from_v_word32_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .untag_smi_smi(V::cast(object)),
                    )
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball) {
                    rt::object!(
                        done = Label::<LabelBase<false, Word32>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .object_is_smi_2(V::<Object>::from_v_js_primitive(object)),
                                    BranchHint::True,
                                ),
                                state.p(),
                            )
                        {
                            goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            let value =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .load_field::<Float64>(
                                    V::from_v_js_primitive(object),
                                    Ptr::to(&mut AccessBuilder::for_heap_number_or_oddball_value()),
                                );
                            goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).reversible_float64_to_int32(<ConstOrV<Float64, f64>>::from_v(value)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    let mut result =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                            .parts()
                            .1;
                    V::<Untagged>::from_v_word32_word_with_bits(result)
                } else {
                    // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp:: InputAssumptions::kPlainPrimitive);
                    rt::object!(
                        done = Label::<LabelBase<false, Word32>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(V::<Object>::from_v_js_primitive(object)), BranchHint::True), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                    let number = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .convert_plain_primitive_to_number(V::cast(object));
                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(V::from_v_number(number)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(number)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                    let f64_ = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_heap_number_value(V::cast(number));
                    goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).js_truncate_float64_to_word32(<ConstOrV<Float64, f64>>::from_v(f64_)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                    let mut result =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                            .parts()
                            .1;
                    V::<Untagged>::from_v_word32_word_with_bits(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64 => {
                if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) {
                    V::<Untagged>::from_v_word64_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .change_int32_to_int64(ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .untag_smi_smi(V::cast(object)),
                            )),
                    )
                } else {
                    // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp:: InputAssumptions::kNumberOrOddball);
                    rt::object!(
                        done = Label::<LabelBase<false, Word64>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .object_is_smi_2(V::<Object>::from_v_js_primitive(object)),
                                    BranchHint::True,
                                ),
                                state.p(),
                            )
                        {
                            goto_2!(
                                self,
                                done,
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .change_int32_to_int64(<ConstOrV<Word32, u32>>::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .untag_smi_smi(V::<Smi>::cast(object))
                                    )),
                                AssemblerOpInterfaceMachineLoweringReducer
                            );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            let value =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .load_field::<Float64>(
                                    V::from_v_js_primitive(object),
                                    Ptr::to(&mut AccessBuilder::for_heap_number_or_oddball_value()),
                                );
                            goto_2!(
                                self,
                                done,
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .reversible_float64_to_int64(<ConstOrV<Float64, f64>>::from_v(value)),
                                AssemblerOpInterfaceMachineLoweringReducer
                            );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    let mut result =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                            .parts()
                            .1;
                    V::<Untagged>::from_v_word64_word_with_bits(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32 => {
                // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kNumberOrOddball);
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .object_is_smi_2(V::<Object>::from_v_js_primitive(object)),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        let value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_field::<Float64>(
                                V::from_v_js_primitive(object),
                                Ptr::to(&mut AccessBuilder::for_heap_number_or_oddball_value()),
                            );
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).reversible_float64_to_uint32(<ConstOrV<Float64, f64>>::from_v(value)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let mut result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Untagged>::from_v_word32_word_with_bits(result)
            }
            // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kBoolean);
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit => V::<Untagged>::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(
                    V::from_v_js_primitive(object),
                    V::from_v_true(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .heap_constant(self.factory.true_value()),
                    ),
                ),
            ),
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64 => {
                if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) {
                    V::<Untagged>::from_v_float64(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .change_int32_to_float64(ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .untag_smi_smi(V::cast(object)),
                            )),
                    )
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball) {
                    rt::object!(
                        done = Label::<LabelBase<false, Float64>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .object_is_smi_2(V::<Object>::from_v_js_primitive(object)),
                                    BranchHint::True,
                                ),
                                state.p(),
                            )
                        {
                            goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            let value =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .load_field::<Float64>(
                                    V::from_v_js_primitive(object),
                                    Ptr::to(&mut AccessBuilder::for_heap_number_or_oddball_value()),
                                );
                            goto!(self, done, value, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    let mut result =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                            .parts()
                            .1;
                    V::<Untagged>::from_v_float64(result)
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole) {
                    rt::scoped!(ScopedVar<Float64, AssemblerMachineLoweringReducer>, result = ScopedVar::<Float64, AssemblerMachineLoweringReducer>::new::<_, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(self.p()));
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .object_is_smi_2(V::<Object>::from_v_js_primitive(object)),
                                    BranchHint::True,
                                ),
                                state.p(),
                            )
                        {
                            result.assign::<ConstOrV<Float64, f64>, MachineLoweringReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            >, List1>(<ConstOrV<Float64, f64>>::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .change_int32_to_float64(ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .untag_smi_smi(V::cast(object)),
                                    )),
                            ));
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            result.assign::<ConstOrV<Float64, f64>, MachineLoweringReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            >, List1>(<ConstOrV<Float64, f64>>::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .float64_constant(boxed_float::Float64::from_bits(HOLE_NAN_INT64)),
                            ));
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    result.to_v_2::<Untagged, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>()
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrHole) {
                    rt::object!(
                        done = Label::<LabelBase<false, Float64>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(V::from_v_js_primitive(object)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::<MaybeObject>::from_v_js_primitive(object), V::<MaybeObject>::from_v_the_hole(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant::<TheHole, Handle_2<TheHole>>(self.factory.the_hole_value()))), BranchHint::True), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_constant(boxed_float::Float64::from_bits(HOLE_NAN_INT64)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                    let value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<Float64>(
                        V::from_v_js_primitive(object),
                        Ptr::to(&mut AccessBuilder::for_heap_number_value()),
                    );
                    goto!(self, done, value, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                    let mut result =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                            .parts()
                            .1;
                    V::<Untagged>::from_v_float64(result)
                } else {
                    // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp:: InputAssumptions::kPlainPrimitive);
                    rt::object!(
                        done = Label::<LabelBase<false, Float64>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(V::<Object>::from_v_js_primitive(object)), BranchHint::True), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                    let number = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .convert_plain_primitive_to_number(V::cast(object));
                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(V::from_v_number(number)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(number)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                    let f64_ = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_heap_number_value(V::cast(number));
                    goto!(self, done, f64_, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                    let mut result =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                            .parts()
                            .1;
                    V::<Untagged>::from_v_float64(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64 => {
                // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kNumberOrOddball);
                rt::object!(
                    done = Label::<LabelBase<false, Float64>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .object_is_smi_2(V::<Object>::from_v_js_primitive(object)),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        let map =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_map_field(V::from_v_heap_object(V::cast(object)), SharedFlag::new(false));
                        goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::from_v_map(map), V::from_v_map(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(self.factory.undefined_map()))), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_constant(boxed_float::Float64::undefined_nan()), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .tagged_equal(
                                            V::<MaybeObject>::from_v_map(map),
                                            V::<MaybeObject>::from_v_map(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .heap_constant::<Map, Handle_2<Map>>(self.factory.hole_map()),
                                            ),
                                        ),
                                        BranchHint::False,
                                    ),
                                    state.p(),
                                )
                            {
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .unreachable();
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        let value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_field::<Float64>(
                                V::from_v_js_primitive(object),
                                Ptr::to(&mut AccessBuilder::for_heap_number_or_oddball_value()),
                            );
                        let silenced_value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .float64_silence_nan(ConstOrV::from_v(value));
                        goto!(self, done, silenced_value, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let mut result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Untagged>::from_v_float64(result)
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_or_deopt(
        &self,
        object: V<Object>,
        frame_state: V<EagerFrameState>,
        mut from_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        to_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Untagged> {
        match to_kind {
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int32 => {
                if matches!(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi) {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .deoptimize_if_not_deoptimize_reason(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .object_is_smi_2(object),
                            frame_state,
                            DeoptimizeReason::NotASmi,
                            feedback,
                        );
                    V::<Untagged>::from_v_word32_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .untag_smi_smi(V::cast(object)),
                    )
                } else {
                    // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp::JSPrimitiveKind::kNumber);
                    rt::object!(
                        done = Label::<LabelBase<false, Word32>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .object_is_smi_2(object),
                                    BranchHint::True,
                                ),
                                state.p(),
                            )
                        {
                            goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            let map =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .load_map_field(object, SharedFlag::new(false));
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .deoptimize_if_not_deoptimize_reason(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .tagged_equal(
                                        V::from_v_map(map),
                                        V::from_v_map(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant(self.factory.heap_number_map()),
                                        ),
                                    ),
                                    frame_state,
                                    DeoptimizeReason::NotAHeapNumber,
                                    feedback,
                                );
                            let heap_number_value =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .load_heap_number_value(V::cast(object));
                            goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_float64_to_int32_or_deopt(heap_number_value, frame_state, minus_zero_mode, *feedback), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                        .parts()
                        .1;
                    V::<Untagged>::from_v_word32_word_with_bits(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::AdditiveSafeInteger => {
                // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp::JSPrimitiveKind::kNumber);
                rt::object!(
                    done = Label::<LabelBase<false, Word64>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .object_is_smi_2(object),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        goto_2!(
                            self,
                            done,
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .change_int32_to_int64(<ConstOrV<Word32, u32>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .untag_smi_smi(V::<Smi>::cast(object))
                                )),
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        let map =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_map_field(object, SharedFlag::new(false));
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_not_deoptimize_reason(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tagged_equal(
                                        V::from_v_map(map),
                                        V::from_v_map(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant(self.factory.heap_number_map()),
                                        ),
                                    ),
                                frame_state,
                                DeoptimizeReason::NotAHeapNumber,
                                feedback,
                            );
                        let heap_number_value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_heap_number_value(V::cast(object));
                        goto_2!(
                            self,
                            done,
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .change_float64_to_additive_safe_integer_or_deopt(
                                    heap_number_value,
                                    frame_state,
                                    minus_zero_mode,
                                    *feedback
                                ),
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Untagged>::from_v_word64_word_with_bits(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int64 => {
                // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp::JSPrimitiveKind::kNumber);
                rt::object!(
                    done = Label::<LabelBase<false, Word64>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .object_is_smi_2(object),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        goto_2!(
                            self,
                            done,
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .change_int32_to_int64(<ConstOrV<Word32, u32>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .untag_smi_smi(V::<Smi>::cast(object))
                                )),
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        let map =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_map_field(object, SharedFlag::new(false));
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_not_deoptimize_reason(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tagged_equal(
                                        V::from_v_map(map),
                                        V::from_v_map(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant(self.factory.heap_number_map()),
                                        ),
                                    ),
                                frame_state,
                                DeoptimizeReason::NotAHeapNumber,
                                feedback,
                            );
                        let heap_number_value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_heap_number_value(V::cast(object));
                        goto_2!(
                            self,
                            done,
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .change_float64_to_int64_or_deopt(
                                    heap_number_value,
                                    frame_state,
                                    minus_zero_mode,
                                    *feedback
                                ),
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Untagged>::from_v_word64_word_with_bits(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Uint64 => {
                // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp::JSPrimitiveKind::kNumber);
                rt::object!(
                    done = Label::<LabelBase<false, Word64>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .object_is_smi_2(object),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        let untagged =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .untag_smi_smi(V::cast(object));
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_deoptimize_reason(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .int32_less_than(ConstOrV::from_v(untagged), <ConstOrV<Word32, u32>>::new(0)),
                                frame_state,
                                DeoptimizeReason::LostPrecision,
                                feedback,
                            );
                        goto_2!(
                            self,
                            done,
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .change_uint32_to_uint64(<ConstOrV<Word32, u32>>::from_v(untagged)),
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        let map =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_map_field(object, SharedFlag::new(false));
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_not_deoptimize_reason(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tagged_equal(
                                        V::from_v_map(map),
                                        V::from_v_map(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant(self.factory.heap_number_map()),
                                        ),
                                    ),
                                frame_state,
                                DeoptimizeReason::NotAHeapNumber,
                                feedback,
                            );
                        let heap_number_value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_heap_number_value(V::cast(object));
                        goto_2!(
                            self,
                            done,
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .change_float64_to_uint64_or_deopt(
                                    heap_number_value,
                                    frame_state,
                                    minus_zero_mode,
                                    *feedback
                                ),
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Untagged>::from_v_word64_word_with_bits(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64 => {
                rt::object!(
                    done = Label::<LabelBase<false, Float64>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // In the Smi case, just convert to int32 and then float64.
                // Otherwise, check heap numberness and load the number.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .object_is_smi_2(object),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        goto!(self, done, self.convert_heap_object_to_float64_or_deopt::<AssemblerMachineLoweringReducer, List1>(object, frame_state, from_kind, feedback, OptionalV::nullopt()), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Untagged>::from_v_float64(result)
            }
            // TODO(nicohartmann): Consider merging this into
            // convert_heap_object_to_float64_or_deopt.
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::HoleyFloat64 => {
                // DCHECK(from_kind == ConvertJSPrimitiveToUntaggedOrDeoptOp:: JSPrimitiveKind::kNumberOrUndefined || from_kind
                //     == ConvertJSPrimitiveToUntaggedOrDeoptOp:: JSPrimitiveKind::kNumberOrOddball);
                rt::object!(
                    done = Label::<LabelBase<false, Float64>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .object_is_smi_2(object),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        let map =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_map_field(V::from_v_heap_object(V::cast(object)), SharedFlag::new(false));
                        goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::from_v_map(map), V::from_v_map(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(self.factory.undefined_map()))), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_constant(boxed_float::Float64::undefined_nan()), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .tagged_equal(
                                            V::<MaybeObject>::from_v_map(map),
                                            V::<MaybeObject>::from_v_map(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .heap_constant::<Map, Handle_2<Map>>(self.factory.hole_map()),
                                            ),
                                        ),
                                        BranchHint::False,
                                    ),
                                    state.p(),
                                )
                            {
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .unreachable();
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        if matches!(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrUndefined)
                        {
                            from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number;
                        }
                        let value = self
                            .convert_heap_object_to_float64_or_deopt::<AssemblerMachineLoweringReducer, List1>(
                                object,
                                frame_state,
                                from_kind,
                                feedback,
                                OptionalV::from_v(map),
                            );
                        let silenced_value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .float64_silence_nan(ConstOrV::from_v(value));
                        goto!(self, done, silenced_value, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Untagged>::from_v_float64(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::ArrayIndex => {
                // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp:: JSPrimitiveKind::NumberOrString);
                rt::object!(
                    done = Label::<LabelBase<false, Word64>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .object_is_smi_2(object),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        // In the Smi case, just convert to intptr_t.
                        goto_2!(
                            self,
                            done,
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .change_int32_to_int_ptr(<ConstOrV<Word32, u32>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .untag_smi_smi(V::<Smi>::cast(object))
                                )),
                            AssemblerOpInterfaceMachineLoweringReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        {
                            let map =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .load_map_field(object, SharedFlag::new(false));
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .tagged_equal(
                                            V::<MaybeObject>::from_v_map(map),
                                            V::<MaybeObject>::from_v_map(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .heap_constant::<Map, Handle_2<Map>>(self.factory.heap_number_map()),
                                            ),
                                        ),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                )
                            {
                                let heap_number_value = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineLoweringReducer
                                )
                                .load_heap_number_value(V::cast(object));
                                // Perform Turbofan's "CheckedFloat64ToIndex"
                                let i64_ = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineLoweringReducer
                                )
                                .truncate_float64_to_int64_overflow_undefined_2(ConstOrV::from_v(heap_number_value));
                                // The TruncateKind above means there will be a precision loss
                                // in case INT64_MAX input is passed, but that precision loss
                                // would not be detected and would not lead to a deoptimization
                                // from the first check. But in this case, we'll deopt anyway
                                // because of the following checks.
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .deoptimize_if_not_deoptimize_reason(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_equal(
                                            ConstOrV::from_v(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .change_int64_to_float64(ConstOrV::from_v(i64_)),
                                            ),
                                            ConstOrV::from_v(heap_number_value),
                                        ),
                                        frame_state,
                                        DeoptimizeReason::LostPrecisionOrNaN,
                                        feedback,
                                    );
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .deoptimize_if_not_deoptimize_reason(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .int_ptr_less_than(
                                            ConstOrV::from_v(i64_),
                                            ConstOrV::<Word64, usize, optional_2<usize>>::new(MAX_SAFE_INTEGER_UINT64),
                                        ),
                                        frame_state,
                                        DeoptimizeReason::NotAnArrayIndex,
                                        feedback,
                                    );
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .deoptimize_if_not_deoptimize_reason(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .int_ptr_less_than(
                                            ConstOrV::<Word64, usize, optional_2<usize>>::new(
                                                MAX_SAFE_INTEGER_UINT64.wrapping_neg(),
                                            ),
                                            ConstOrV::from_v(i64_),
                                        ),
                                        frame_state,
                                        DeoptimizeReason::NotAnArrayIndex,
                                        feedback,
                                    );
                                goto_2!(self, done, i64_, AssemblerOpInterfaceMachineLoweringReducer);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                let is_string_map = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineLoweringReducer
                                )
                                .is_string_map(V::from_v_map(map));
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .deoptimize_if_not_deoptimize_reason(
                                        is_string_map,
                                        frame_state,
                                        DeoptimizeReason::NotAString,
                                        feedback,
                                    );
                                // TODO(nicohartmann@): We might introduce a Turboshaft way for
                                // constructing call descriptors.
                                let builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                                    self.asm().graph_zone(),
                                    1,
                                    1,
                                );
                                builder.add_return(MachineType::Int32());
                                builder.add_param(MachineType::TaggedPointer());
                                let desc = Linkage::get_simplified_c_descriptor(
                                    self.asm().graph_zone(),
                                    builder.get(),
                                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                                        CallDescriptorFlag::NoFlags,
                                    ),
                                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                        OperatorProperty::NoThrow,
                                    ),
                                );
                                let ts_desc = TSCallDescriptor::create(
                                    desc,
                                    CanThrow::new(false),
                                    LazyDeoptOnThrow::new(false),
                                    self.asm().graph_zone(),
                                    Ptr::null(),
                                );
                                let callee = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineLoweringReducer
                                )
                                .external_constant(ExternalReference::string_to_array_index_function());
                                // NOTE: String::to_array_index() currently returns int32_t.
                                let index = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineLoweringReducer
                                )
                                .change_int32_to_int_ptr(ConstOrV::from_v(
                                    V::<Word32>::cast(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .call(
                                            V::from_op_index(callee),
                                            initializer_list::of(&[object.base]),
                                            ts_desc,
                                            OpEffects::new().can_call_anything(),
                                        ),
                                    ),
                                ));
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .deoptimize_if_deoptimize_reason(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word_ptr_equal(
                                            ConstOrV::from_v(index),
                                            ConstOrV::<Word64, usize, optional_2<usize>>::new(usize::MAX),
                                        ),
                                        frame_state,
                                        DeoptimizeReason::NotAnArrayIndex,
                                        feedback,
                                    );
                                goto_2!(self, done, index, AssemblerOpInterfaceMachineLoweringReducer);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Untagged>::from_v_word64_word_with_bits(result)
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(
        &self,
        object: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Word> {
        match kind {
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32 => {
                if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole) {
                    // Merge in the tagged domain and untag once at the end. This keeps
                    // the untag_smi out of the Smi-branch so consumers see a single
                    // shift_right_arithmetic_shift_out_zeros (untag) feeding their own shift
                    // or mask, enabling the consecutive-shift fold and the Ubfx pattern
                    // in arm64 instruction selection.
                    // Hole -> undefined -> NaN -> truncates to zero, which equals
                    // untag_smi(Smi::zero()).
                    rt::scoped!(ScopedVar<Object, AssemblerMachineLoweringReducer>, tagged = ScopedVar::<Object, AssemblerMachineLoweringReducer>::new::<_, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(self.p()));
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .object_is_smi_2(V::<Object>::from_v_js_primitive(object)),
                                    BranchHint::True,
                                ),
                                state.p(),
                            )
                        {
                            tagged.assign::<V<Object>, MachineLoweringReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            >, List1>(V::<Object>::from_v_js_primitive(object));
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            tagged.assign::<V<Object>, MachineLoweringReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            >, List1>(V::<Object>::from_v_smi(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .smi_zero_constant(),
                            ));
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .untag_smi_smi(V::cast(tagged.to_v::<MachineLoweringReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            >>())),
                    );
                }
                // DCHECK_EQ(input_assumptions, any_of(TruncateJSPrimitiveToUntaggedOp::InputAssumptions:: kNumberOrOddball,
                //     TruncateJSPrimitiveToUntaggedOp::InputAssumptions:: NumberOrOddballOrHole));
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .object_is_smi_2(V::<Object>::from_v_js_primitive(object)),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(object)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        if matches!(
                            input_assumptions,
                            TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddballOrHole
                        ) {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .is_the_hole(V::<Object>::from_v_js_primitive(object)),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                )
                            {
                                // Hole -> undefined -> NaN -> truncates to zero.
                                goto_4!(self, done, 0, AssemblerOpInterfaceMachineLoweringReducer);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        let number_value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_field::<Float64>(
                                V::from_v_js_primitive(object),
                                Ptr::to(&mut AccessBuilder::for_heap_number_or_oddball_value()),
                            );
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).js_truncate_float64_to_word32(<ConstOrV<Float64, f64>>::from_v(number_value)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Word>::from_v_word32_word_with_bits(result)
            }
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64 => {
                // DCHECK_EQ(input_assumptions, TruncateJSPrimitiveToUntaggedOp::InputAssumptions::kBigInt);
                // DCHECK(Is64());
                rt::object!(
                    done = Label::<LabelBase<false, Word64>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                let bitfield = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_field::<Word32>(
                    V::from_v_js_primitive(object),
                    Ptr::to(&mut AccessBuilder::for_bigint_bitfield()),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(bitfield),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_goto(done, Ptr::to(&mut TupleWord64::from_i32(0)));
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        let lsd =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_field::<Word64>(
                                V::from_v_js_primitive(object),
                                Ptr::to(&mut AccessBuilder::for_bigint_least_significant_digit64()),
                            );
                        let sign =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_bitwise_and(
                                    ConstOrV::from_v(bitfield),
                                    <ConstOrV<Word32, u32>>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
                                );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word32_equal(
                                            <ConstOrV<Word32, u32>>::from_v(sign),
                                            <ConstOrV<Word32, u32>>::new(1),
                                        ),
                                        BranchHint::None,
                                    ),
                                    state.p(),
                                )
                            {
                                goto_2!(
                                    self,
                                    done,
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word64_sub(
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::from_v(lsd)
                                    ),
                                    AssemblerOpInterfaceMachineLoweringReducer
                                );
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        goto_2!(self, done, lsd, AssemblerOpInterfaceMachineLoweringReducer);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Word>::from_v_word64_word_with_bits(result)
            }
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object) {
                    // Perform Smi check.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .object_is_smi_2(V::<Object>::from_v_js_primitive(object)),
                                    BranchHint::False,
                                ),
                                state.p(),
                            )
                        {
                            goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::<MaybeObject>::from_v_js_primitive(object), V::<MaybeObject>::from_v_smi(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tag_smi(<ConstOrV<Word32, u32>>::new(0))))), <ConstOrV<Word32, u32>>::new(0)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    // Otherwise fall through into HeapObject case.
                    // DCHECK_EQ(input_assumptions, TruncateJSPrimitiveToUntaggedOp::InputAssumptions::kHeapObject);
                }
                // Check if {object} is a falsey root or the true value.
                // Undefined is the first root, so it's the smallest possible pointer
                // value, which means we don't have to subtract it for the range check.
                let object_as_word32 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .truncate_word_ptr_to_word32(ConstOrV::from_v(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .bitcast_heap_object_to_word_ptr_2(V::cast(object)),
                        ));
                let true_as_word32 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_constant(crate::static_roots::TrueValue);
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than(ConstOrV::from_v(object_as_word32), ConstOrV::from_v(true_as_word32)),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(ConstOrV::from_v(object_as_word32), ConstOrV::from_v(true_as_word32)),
                        BranchHint::None
                    ),
                    done,
                    1,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                // Load the map of {object}.
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(V::from_v_js_primitive(object), SharedFlag::new(false));
                if !self.depend_on_no_undetectable_objects_protector() {
                    // Check if the {object} is undetectable and immediately return false.
                    let bitfield =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .load_field::<Word32>(V::from_v_map(map), Ptr::to(&mut AccessBuilder::for_map_bit_field()));
                    goto_if_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_bitwise_and(
                                    ConstOrV::from_v(bitfield),
                                    <ConstOrV<Word32, u32>>::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32)
                                ),
                            BranchHint::None
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                }
                // Check if {object} is a HeapNumber.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tagged_equal(
                                        V::<MaybeObject>::from_v_map(map),
                                        V::<MaybeObject>::from_v_map(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant::<Map, Handle_2<Map>>(self.factory.heap_number_map()),
                                        ),
                                    ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        // For HeapNumber {object}, just check that its value is not 0.0, -0.0
                        // or NaN.
                        let number_value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_heap_number_value(V::cast(object));
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than(<ConstOrV<Float64, f64>>::new(0.0), <ConstOrV<Float64, f64>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_abs(<ConstOrV<Float64, f64>>::from_v(number_value)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                // Check if {object} is a BigInt.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tagged_equal(
                                        V::<MaybeObject>::from_v_map(map),
                                        V::<MaybeObject>::from_v_map(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant::<Map, Handle_2<Map>>(self.factory.bigint_map()),
                                        ),
                                    ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        let bitfield =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_field::<Word32>(
                                V::from_v_js_primitive(object),
                                Ptr::to(&mut AccessBuilder::for_bigint_bitfield()),
                            );
                        goto!(self, done, self.is_non_zero::<AssemblerMachineLoweringReducer, List1>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_bitwise_and(<ConstOrV<Word32, u32>>::from_v(bitfield), <ConstOrV<Word32, u32>>::new(BIT_FIELD_MASK_8))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                // All other values that reach here are true.
                goto_4!(self, done, 1, AssemblerOpInterfaceMachineLoweringReducer);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<Word>::from_v_word32_word_with_bits(result)
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        &self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Word> {
        rt::object!(
            done = Label::<LabelBase<false, Word32>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // In the Smi case, just convert to int32.
        goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(V::<Object>::from_v_js_primitive(input)), BranchHint::True), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::<Smi>::cast(input)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
        // Otherwise, check that it's a heap number or oddball and truncate the
        // value to int32.
        let number_value = self.convert_heap_object_to_float64_or_deopt::<AssemblerMachineLoweringReducer, List1>(
            V::from_v_js_primitive(input),
            frame_state,
            input_requirement,
            feedback,
            OptionalV::nullopt(),
        );
        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).js_truncate_float64_to_word32(<ConstOrV<Float64, f64>>::from_v(number_value)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        V::from_v_word32_word_with_bits(result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_object(
        &self,
        value: V<JSPrimitive>,
        native_context: V<Context>,
        global_proxy: V<JSGlobalProxy>,
        mode: ConvertReceiverMode,
    ) -> V<Object> {
        match mode {
            ConvertReceiverMode::NullOrUndefined => V::<Object>::from_v_js_global_proxy(global_proxy),
            ConvertReceiverMode::NotNullOrUndefined | ConvertReceiverMode::Any => {
                rt::object!(
                    done = Label::<LabelBase<false, Object>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // Check if {value} is already a JSReceiver (or null/undefined).
                rt::object!(
                    convert_to_object = Label::<LabelBase_2<false>>::construct_stack_bottom(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .object_is_smi_2(V::<Object>::from_v_js_primitive(value)),
                        BranchHint::False
                    ),
                    convert_to_object,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_if_not!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, Self)
                            .js_any_is_not_primitive_heap_object::<AssemblerMachineLoweringReducer, List1>(
                                V::<Object>::from_v_js_primitive(value),
                                V::<Map>::invalid()
                            ),
                        BranchHint::True
                    ),
                    convert_to_object,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, JSPrimitive>(value)),
                    );
                // Wrap the primitive {value} into a JSPrimitiveWrapper.
                let is_bound_1940 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_label(convert_to_object, SourceLocation::current_if_debug())
                        .parts()
                        .0;
                if is_bound_1940 {
                    if !matches!(mode, ConvertReceiverMode::NotNullOrUndefined) {
                        // Replace the {value} with the {global_proxy}.
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_goto_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .tagged_equal(
                                        V::<MaybeObject>::from_v_js_primitive(value),
                                        V::<MaybeObject>::from_v_undefined(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant::<Undefined, Handle_2<Undefined>>(
                                                self.factory.undefined_value(),
                                            ),
                                        ),
                                    ),
                                    BranchHint::False,
                                ),
                                done,
                                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, JSGlobalProxy>(global_proxy)),
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_goto_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .tagged_equal(
                                        V::<MaybeObject>::from_v_js_primitive(value),
                                        V::<MaybeObject>::from_v_null(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant::<Null, Handle_2<Null>>(self.factory.null_value()),
                                        ),
                                    ),
                                    BranchHint::False,
                                ),
                                done,
                                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, JSGlobalProxy>(global_proxy)),
                            );
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_goto(done, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, JSReceiver>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin_context::<BuiltinToObject, ToObjectArguments, JSReceiver, { BuiltinToObject::FUNCTION }, { BuiltinToObject::CAN_TRIGGER_LAZY_DEOPT }>(native_context, Ptr::to(&mut ToObjectArguments { input: V::from_v_js_primitive(value) })))));
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
        }
    }

    #[inline]
    pub unsafe fn get_string_encoding(&self, string: V<String>) -> MachineLoweringReducerStringEncoding {
        let constant = self.asm().get(string.base).try_cast_op_mask_t::<ConstantOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 34359738451>::VALUE }>();
        if constant.is_null() {
            return MachineLoweringReducerStringEncoding::Unknown;
        }
        rt::object!(unpark = UnparkedScopeIfNeeded::construct(self.broker, true));
        let ref_ = make_ref_handle_heap_object(self.broker, constant.handle());
        if !ref_.is_string() {
            // This can only happen in unreachable code.
            return MachineLoweringReducerStringEncoding::Unknown;
        }
        if ref_.as_string().is_one_byte_representation() {
            MachineLoweringReducerStringEncoding::OneByte
        } else {
            MachineLoweringReducerStringEncoding::TwoByte
        }
    }

    #[inline]
    pub unsafe fn reduce_new_cons_string(
        &self,
        length: V<Word32>,
        first: V<String>,
        second: V<String>,
    ) -> V<ConsString> {
        rt::scoped!(ScopedVar<Map, AssemblerMachineLoweringReducer>, map = ScopedVar::<Map, AssemblerMachineLoweringReducer>::new::<_, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(self.p()));
        // Determine the instance types of {first} and {second}.
        let first_encoding = self.get_string_encoding(first);
        let second_encoding = self.get_string_encoding(second);
        // Determine the proper map for the resulting ConsString.
        // If either of {first} or {second} is a 2-byte string, then we create a
        // 2-byte string. If both {first} and {second} are one-byte strings, we
        // create a new 1-byte string.
        if matches!(first_encoding, MachineLoweringReducerStringEncoding::TwoByte)
            || matches!(second_encoding, MachineLoweringReducerStringEncoding::TwoByte)
        {
            map.assign::<V<Map>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(self.factory.cons_two_byte_string_map()));
        } else if matches!(first_encoding, MachineLoweringReducerStringEncoding::OneByte)
            && matches!(second_encoding, MachineLoweringReducerStringEncoding::OneByte)
        {
            map.assign::<V<Map>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(self.factory.cons_one_byte_string_map()));
        } else {
            let all_ones_mask: i32 = -1;
            let first_type: V<Word32> = if matches!(first_encoding, MachineLoweringReducerStringEncoding::Unknown) {
                let first_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(V::from_v_string(first), SharedFlag::new(false));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_instance_type_field(first_map)
            } else {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word32_constant_i32(all_ones_mask)
            };
            let second_type: V<Word32> = if matches!(second_encoding, MachineLoweringReducerStringEncoding::Unknown) {
                let second_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(V::from_v_string(second), SharedFlag::new(false));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_instance_type_field(second_map)
            } else {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word32_constant_i32(all_ones_mask)
            };
            let instance_type = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .word32_bitwise_and(ConstOrV::from_v(first_type), ConstOrV::from_v(second_type));
            let encoding = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .word32_bitwise_and(
                    ConstOrV::from_v(instance_type),
                    <ConstOrV<Word32, u32>>::new(STRING_ENCODING_MASK),
                );
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                <ConstOrV<Word32, u32>>::from_v(encoding),
                                <ConstOrV<Word32, u32>>::new(kTwoByteStringTag),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                map.assign::<V<Map>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(self.factory.cons_two_byte_string_map()));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                map.assign::<V<Map>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(self.factory.cons_one_byte_string_map()));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        // Allocate the resulting ConsString.
        let mut string = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .allocate::<ConsString>(
            ConstOrV::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .int_ptr_constant(size_of::<ConsString>() as isize),
            ),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).initialize_field_field_access(string.p(), Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))), map.to_v_2::<Any, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .initialize_field_field_access(
                string.p(),
                Ptr::to(&mut AccessBuilder::for_name_raw_hash_field()),
                V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_constant_i32(Name::EMPTY_HASH_FIELD),
                ),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .initialize_field_field_access(
                string.p(),
                Ptr::to(&mut AccessBuilder::for_string_length()),
                V::from_v_word32_word_with_bits(length),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .initialize_field_field_access(
                string.p(),
                Ptr::to(&mut AccessBuilder::for_cons_string_first()),
                V::from_v_string(first),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .initialize_field_field_access(
                string.p(),
                Ptr::to(&mut AccessBuilder::for_cons_string_second()),
                V::from_v_string(second),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .finish_initialization(string.p())
    }

    #[inline]
    pub unsafe fn reduce_new_array(
        &self,
        mut length: V<Word64>,
        kind: NewArrayOpKind,
        allocation_type: AllocationType,
    ) -> V<Union<FixedArray, FixedDoubleArray>> {
        rt::object!(
            done =
                LabelFixedArray::construct(self.p(), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word_ptr_equal(ConstOrV::from_v(length), ConstOrV::<Word64, usize, optional_2<usize>>::new(0)),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleV::<V<Union<FixedArray, FixedDoubleArray>>>::from_value_2::<_, FixedArray>(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .heap_constant::<FixedArray, Handle_2<FixedArray>>(self.factory.empty_fixed_array()),
                )),
            );
        // Compute the effective size of the backing store.
        // TODO(nicohartmann@): Replace ElementAccess by a Turboshaft replacement.
        let size_log2: isize;
        let array_map: Handle_2<Map>;
        let access: ElementAccess;
        let the_hole_value: V<Any>;
        match kind {
            NewArrayOpKind::Double => {
                size_log2 = DOUBLE_SIZE_LOG2 as isize;
                array_map = self.factory.fixed_double_array_map();
                access = ElementAccess::new(
                    BaseTaggedness::TaggedBase,
                    FixedDoubleArray::offset_of_data_start(),
                    Type::number_or_hole(),
                    MachineType::Float64(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                the_hole_value = V::<Any>::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .float64_constant(boxed_float::Float64::from_bits(HOLE_NAN_INT64)),
                );
            }
            NewArrayOpKind::Object => {
                size_log2 = TAGGED_SIZE_LOG2 as isize;
                array_map = self.factory.fixed_array_map();
                access = ElementAccess::new(
                    BaseTaggedness::TaggedBase,
                    FixedArray::offset_of_data_start_fixed_array(),
                    Type::any(),
                    MachineType::AnyTagged(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                the_hole_value = V::<Any>::from_v_the_hole(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .heap_constant(self.factory.the_hole_value()),
                );
            }
        }
        let size = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(
            ConstOrV::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word_ptr_shift_left(ConstOrV::from_v(length), <ConstOrV<Word32, u32>>::new(size_log2 as u32)),
            ),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(access.header_size as usize),
        );
        // Allocate the result and initialize the header.
        let mut uninitialized_array =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).allocate::<Union<
                FixedArray,
                FixedDoubleArray,
            >>(
                ConstOrV::from_v(size),
                allocation_type,
                AllocationAlignment::TaggedAligned,
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .initialize_field_field_access(
                uninitialized_array.p(),
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                V::from_v_map(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .heap_constant(array_map),
                ),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .initialize_field_field_access(
                uninitialized_array.p(),
                Ptr::to(&mut AccessBuilder::for_fixed_array_length()),
                V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .truncate_word_ptr_to_word32(ConstOrV::from_v(length)),
                ),
            );
        rt::object!(ScopedVar<Word64, AssemblerMachineLoweringReducer>, index = ScopedVar::<Word64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.p(), ConstOrV::<Word64, usize, optional_2<usize>>::new(0)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_3<V<Word32>>);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_while(parts, {
                        t.p().construct(ReduceNewArrayClosure::<
                            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            AssemblerMachineLoweringReducer,
                        > {
                            this_: self.p(),
                            index,
                            length: length.p(),
                        });
                        t.live()
                    });
            }
            let _parts = rt::guard(parts);
            let run_loop_2093 = parts.__base.__value.p();
            let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
            let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
            if *run_loop_2093 {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).initialize_non_array_buffer_element(uninitialized_array.p(), access.p(), index.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), the_hole_value);
                // Advance the {index}.
                index.assign::<ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(index.to_const_or_v::<usize, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), ConstOrV::<Word64, usize, optional_2<usize>>::new(1))));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
            }
        }
        goto!(
            self,
            done,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .finish_initialization::<Union<FixedArray, FixedDoubleArray>>(uninitialized_array.p()),
            AssemblerOpInterfaceMachineLoweringReducer
        );
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_double_array_min_max(&self, array: V<JSArray>, kind: DoubleArrayMinMaxOpKind) -> V<Number> {
        // DCHECK(kind == DoubleArrayMinMaxOp::Kind::Min || kind == DoubleArrayMinMaxOp::Kind::Max);
        let is_max = matches!(kind, DoubleArrayMinMaxOpKind::Max);
        // Iterate the elements and find the result.
        let mut array_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .change_int32_to_int_ptr(ConstOrV::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<Smi>(
                            V::from_v_js_array(array),
                            Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(
                                ElementsKind::PACKED_DOUBLE_ELEMENTS,
                            )),
                        ),
                ),
            ));
        let elements = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<Object>(V::from_v_js_array(array), Ptr::to(&mut AccessBuilder::for_js_object_elements()));
        rt::object!(ScopedVar<Float64, AssemblerMachineLoweringReducer>, result = ScopedVar::<Float64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Float64, f64>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.p(), <ConstOrV<Float64, f64>>::new(if is_max { -f64::INFINITY } else { f64::INFINITY })));
        rt::object!(ScopedVar<Word64, AssemblerMachineLoweringReducer>, index = ScopedVar::<Word64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.p(), ConstOrV::<Word64, usize, optional_2<usize>>::new(0)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_3<V<Word32>>);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_while(parts, {
                        t.p().construct(ReduceDoubleArrayMinMaxClosure::<
                            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            AssemblerMachineLoweringReducer,
                        > {
                            this_: self.p(),
                            index,
                            array_length: array_length.p(),
                        });
                        t.live()
                    });
            }
            let _parts = rt::guard(parts);
            let run_loop_2123 = parts.__base.__value.p();
            let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
            let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
            if *run_loop_2123 {
                let element = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_non_array_buffer_element::<Float64, _>(elements, Ptr::to(&mut AccessBuilder::for_fixed_double_array_element()), index.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>());
                result.assign::<ConstOrV<Float64, f64>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(<ConstOrV<Float64, f64>>::from_v(if is_max { rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_max(result.to_const_or_v::<f64, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), ConstOrV::from_v(element)) } else { rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_min(result.to_const_or_v::<f64, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), ConstOrV::from_v(element)) }));
                index.assign::<ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(index.to_const_or_v::<usize, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), ConstOrV::<Word64, usize, optional_2<usize>>::new(1))));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .convert_float64_to_number(
                result
                    .to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(
                    ),
                CheckForMinusZeroMode::CheckForMinusZero,
            )
    }

    #[inline]
    pub unsafe fn reduce_load_field_by_index(&self, object: V<Object>, field_index: V<Word32>) -> V<Object> {
        // Index encoding (see `src/objects/field-index-inl.h`):
        // For efficiency, the LoadByFieldIndex instruction takes an index that is
        // optimized for quick access. If the property is inline, the index is
        // positive. If it's out-of-line, the encoded index is -raw_index - 1 to
        // disambiguate the zero out-of-line index from the zero inobject case.
        // The index itself is shifted up by one bit, the lower-most bit
        // signifying if the field is a mutable double box (1) or not (0).
        let index = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .change_int32_to_int_ptr(ConstOrV::from_v(field_index));
        rt::object!(
            double_field = Label::<LabelBase_2<false>>::construct_stack_bottom(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Check if field is a mutable double field.
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(
                    <ConstOrV<Word32, u32>>::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_bitwise_and(
                                <ConstOrV<Word32, u32>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .truncate_word_ptr_to_word32(ConstOrV::<
                                        Word64,
                                        usize,
                                        optional_2<usize>,
                                    >::from_v(
                                        index
                                    ))
                                ),
                                <ConstOrV<Word32, u32>>::new(1)
                            )
                    ),
                    <ConstOrV<Word32, u32>>::new(1)
                ),
                BranchHint::False
            ),
            double_field,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        {
            // The field is a proper Tagged field on {object}. The {index} is
            // shifted to the left by one in the code below.

            // Check if field is in-object or out-of-object.
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int_ptr_less_than(
                                ConstOrV::<Word64, usize, optional_2<usize>>::from_v(index),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                // The field is located in the properties backing store of {object}.
                // The {index} is equal to the negated out of property index plus 1.
                let properties = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_field::<Object>(
                        object,
                        Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                    );
                let out_of_object_index =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word_ptr_sub(ConstOrV::<Word64, usize, optional_2<usize>>::new(0), ConstOrV::from_v(index));
                let result = V::<Object>::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_optional_op_index(
                            properties.base,
                            OptionalOpIndex::from_op_index(out_of_object_index.base),
                            LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                            MemoryRepresentation::any_tagged(),
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                            (TAGGED_SIZE_LOG2 - 1) as u8,
                        ),
                );
                goto!(self, done, result, AssemblerOpInterfaceMachineLoweringReducer);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                // This field is located in the {object} itself.
                let result = V::<Object>::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_optional_op_index(
                            object.base,
                            OptionalOpIndex::from_op_index(index.base),
                            LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                            MemoryRepresentation::any_tagged(),
                            JSObject::HEADER_SIZE,
                            (TAGGED_SIZE_LOG2 - 1) as u8,
                        ),
                );
                goto!(self, done, result, AssemblerOpInterfaceMachineLoweringReducer);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        let is_bound_2184 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_label(double_field, SourceLocation::current_if_debug())
            .parts()
            .0;
        if is_bound_2184 {
            // If field is a Double field, either unboxed in the object on 64 bit
            // architectures, or a mutable HeapNumber.
            let double_index = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .word_ptr_shift_right_arithmetic(ConstOrV::from_v(index), <ConstOrV<Word32, u32>>::new(1));
            rt::object!(
                loaded_field = Label::<LabelBase<false, Object>>::construct(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            // Check if field is in-object or out-of-object.
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_if(
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .int_ptr_less_than(
                                    ConstOrV::<Word64, usize, optional_2<usize>>::from_v(double_index),
                                    ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                                ),
                            BranchHint::None,
                        ),
                        state.p(),
                    )
                {
                    let properties =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .load_field::<Object>(
                                object,
                                Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                            );
                    let out_of_object_index =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word_ptr_sub(
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                                ConstOrV::from_v(double_index),
                            );
                    let result = V::<Object>::from_op_index(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .load_optional_op_index(
                                properties.base,
                                OptionalOpIndex::from_op_index(out_of_object_index.base),
                                LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                                MemoryRepresentation::any_tagged(),
                                FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                                TAGGED_SIZE_LOG2 as u8,
                            ),
                    );
                    goto!(self, loaded_field, result, AssemblerOpInterfaceMachineLoweringReducer);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_else(state.p())
                {
                    // The field is located in the {object} itself.
                    let result = V::<Object>::from_op_index(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .load_optional_op_index(
                                object.base,
                                OptionalOpIndex::from_op_index(double_index.base),
                                LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                                MemoryRepresentation::any_tagged(),
                                JSObject::HEADER_SIZE,
                                TAGGED_SIZE_LOG2 as u8,
                            ),
                    );
                    goto!(self, loaded_field, result, AssemblerOpInterfaceMachineLoweringReducer);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_if(state.p());
            }
            let (is_bound_2212, field) =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(loaded_field, SourceLocation::current_if_debug())
                    .parts();
            if is_bound_2212 {
                // We may have transitioned in-place away from double, so check that
                // this is a HeapNumber -- otherwise the load is fine and we don't need
                // to copy anything anyway.
                goto_if_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .object_is_smi_2(field),
                        BranchHint::None
                    ),
                    done,
                    field,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(field, SharedFlag::new(false));
                goto_if_not_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(
                                V::from_v_map(map),
                                V::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .heap_constant(self.factory.heap_number_map())
                                )
                            ),
                        BranchHint::None
                    ),
                    done,
                    field,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                let value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_heap_number_value(V::cast(field));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, HeapNumber>(
                            self.allocate_heap_number::<AssemblerMachineLoweringReducer, List1>(value),
                        )),
                    );
            }
        }
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_load_dictionary_field(
        &self,
        object: V<JSReceiver>,
        receiver: V<Object>,
        context: V<Context>,
        frame_state: V<LazyFrameState>,
        raw_index: usize,
        name: NameRef,
        feedback: Ptr<FeedbackSource>,
        is_super: bool,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Object> {
        let index = InternalIndex::new(raw_index);
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let properties = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<HeapObject>(
            V::<Object>::from_v_js_receiver(object),
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
        );
        let entry_index = HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX
            .wrapping_add(index.as_int().wrapping_mul(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE));
        let max_index =
            entry_index.wrapping_add(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE).wrapping_sub(1);
        let length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<Word32>(
                V::from_v_heap_object(properties),
                Ptr::to(&mut AccessBuilder::for_fixed_array_length()),
            );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than(
                                <ConstOrV<Word32, u32>>::new(max_index as u32),
                                <ConstOrV<Word32, u32>>::from_v(length),
                            ),
                        BranchHint::True,
                    ),
                    state.p(),
                )
            {
                {
                    let key_offset =
                        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(entry_index + ENTRY_KEY_INDEX);
                    let key = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_tagged_field::<Object>(V::from_v_heap_object(properties), key_offset);
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tagged_equal(
                                        V::<MaybeObject>::from_v_object(key),
                                        V::<MaybeObject>::from_v_name(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant::<Name, Handle_2<Name>>(name.object()),
                                        ),
                                    ),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        {
                            let details_offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                                entry_index.wrapping_add(NameDictionary::ENTRY_DETAILS_INDEX),
                            );
                            let details =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .load_tagged_field::<Smi>(V::from_v_heap_object(properties), details_offset);
                            let details_int =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .untag_smi_smi(details);
                            let kind =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(details_int),
                                        <ConstOrV<Word32, u32>>::new(
                                            <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND,
                                        ),
                                    );
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word32_equal(
                                            <ConstOrV<Word32, u32>>::from_v(kind),
                                            <ConstOrV<Word32, u32>>::new(<BitField<PropertyKind, 0, 1>>::encode(
                                                PropertyKind::Data,
                                            )),
                                        ),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                )
                            {
                                let value_offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                                    entry_index.wrapping_add(NameDictionary::ENTRY_VALUE_INDEX),
                                );
                                let value = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineLoweringReducer
                                )
                                .load_tagged_field::<Object>(V::from_v_heap_object(properties), value_offset);
                                goto!(self, done, value, AssemblerOpInterfaceMachineLoweringReducer);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        let fallback_result: V<JSAny> = if is_super {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin_lazy_frame_state_context::<LoadSuperIC, LoadSuperICArguments, JSAny, { LoadSuperIC::FUNCTION }, { LoadSuperIC::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut LoadSuperICArguments { receiver, lookup_start_object: V::<Object>::from_v_js_receiver(object), name: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(name.object()), slot: V::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_index_constant(feedback.index())), vector: V::<HeapObject>::from_v_feedback_vector(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(feedback.vector)) }), lazy_deopt_on_throw)
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin_lazy_frame_state_context::<BuiltinLoadIC, LoadICArguments, JSAny, { BuiltinLoadIC::FUNCTION }, { BuiltinLoadIC::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut LoadICArguments { object: V::<Object>::from_v_js_receiver(object), name: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(name.object()), slot: V::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_index_constant(feedback.index())), vector: V::<HeapObject>::from_v_feedback_vector(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(feedback.vector)) }), lazy_deopt_on_throw)
        };
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_goto(
                done,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, JSAny>(fallback_result)),
            );
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        &self,
        left: V<Word>,
        right: V<Word>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOpKind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<Word> {
        match kind {
            WordBinopDeoptOnOverflowOpKind::SignedAdd => {
                // DCHECK_EQ(mode, CheckForMinusZeroMode::DontCheckForMinusZero);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .int_add_check_overflow(left, right, rep);
                let overflow = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .projection::<1, _, 32>(result);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(overflow, frame_state, DeoptimizeReason::Overflow, feedback.p());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .projection_tuple::<0, _, _, Word>(result, rep.base)
            }
            WordBinopDeoptOnOverflowOpKind::SignedSub => {
                // DCHECK_EQ(mode, CheckForMinusZeroMode::DontCheckForMinusZero);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .int_sub_check_overflow(left, right, rep);
                let overflow = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .projection::<1, _, 32>(result);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(overflow, frame_state, DeoptimizeReason::Overflow, feedback.p());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .projection_tuple::<0, _, _, Word>(result, rep.base)
            }
            WordBinopDeoptOnOverflowOpKind::SignedMul => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast(left);
                    let right_w32 = V::<Word32>::cast(right);
                    let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .int32_mul_check_overflow(ConstOrV::from_v(left_w32), ConstOrV::from_v(right_w32));
                    let overflow =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .projection::<1, _, 32>(result);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .deoptimize_if_deoptimize_reason(
                            overflow,
                            frame_state,
                            DeoptimizeReason::Overflow,
                            feedback.p(),
                        );
                    let value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .projection::<0, _, 32>(result);
                    if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(value),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                state.p(),
                            )
                        {
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .deoptimize_if_deoptimize_reason(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .int32_less_than(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .word32_bitwise_or(ConstOrV::from_v(left_w32), ConstOrV::from_v(right_w32)),
                                        ),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                    frame_state,
                                    DeoptimizeReason::MinusZero,
                                    feedback.p(),
                                );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    V::<Word>::from_v_word32_word_with_bits(value)
                } else {
                    // DCHECK_EQ(rep, WordRepresentation::word64());
                    // DCHECK_EQ(mode, CheckForMinusZeroMode::DontCheckForMinusZero);
                    let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .int64_mul_check_overflow(
                            ConstOrV::from_v(V::<Word64>::cast(left)),
                            ConstOrV::from_v(V::<Word64>::cast(right)),
                        );
                    let overflow =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .projection::<1, _, 32>(result);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .deoptimize_if_deoptimize_reason(
                            overflow,
                            frame_state,
                            DeoptimizeReason::Overflow,
                            feedback.p(),
                        );
                    V::<Word>::from_v_word64_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .projection::<0, _, 64>(result),
                    )
                }
            }
            WordBinopDeoptOnOverflowOpKind::SignedDiv => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast(left);
                    let right_w32 = V::<Word32>::cast(right);
                    // Check if the {rhs} is a known power of two.
                    let mut divisor: i32 = 0;
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .matcher()
                        .match_power_of_two_word32_constant(V::from_v_word32_word_with_bits(right_w32), divisor.p())
                    {
                        // Since we know that {rhs} is a power of two, we can perform a fast
                        // check to see if the relevant least significant bits of the {lhs}
                        // are all zero, and if so we know that we can perform a division
                        // safely (and fast by doing an arithmetic - aka sign preserving -
                        // right shift on {lhs}).
                        let check =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_equal(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word32_bitwise_and(
                                            ConstOrV::from_v(left_w32),
                                            <ConstOrV<Word32, u32>>::new(divisor.wrapping_sub(1) as u32),
                                        ),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(0),
                                );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_not_deoptimize_reason(
                                check,
                                frame_state,
                                DeoptimizeReason::LostPrecision,
                                feedback.p(),
                            );
                        V::<Word>::from_v_word32_word_with_bits(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_shift_right_arithmetic_shift_out_zeros(
                                    ConstOrV::from_v(left_w32),
                                    <ConstOrV<Word32, u32>>::new(which_power_of_two_i32(divisor) as u32),
                                ),
                        )
                    } else {
                        rt::object!(
                            done = Label::<LabelBase<false, Word32>>::construct(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        // Check if {rhs} is positive (and not zero).
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .int32_less_than(
                                            <ConstOrV<Word32, u32>>::new(0),
                                            <ConstOrV<Word32, u32>>::from_v(right_w32),
                                        ),
                                        BranchHint::None,
                                    ),
                                    state.p(),
                                )
                            {
                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).int32_div(<ConstOrV<Word32, u32>>::from_v(left_w32), <ConstOrV<Word32, u32>>::from_v(right_w32)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                // Check if {rhs} is zero.
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .deoptimize_if_deoptimize_reason(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word32_equal(ConstOrV::from_v(right_w32), <ConstOrV<Word32, u32>>::new(0)),
                                        frame_state,
                                        DeoptimizeReason::DivisionByZero,
                                        feedback.p(),
                                    );
                                // Check if {lhs} is zero, as that would produce minus zero.
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .deoptimize_if_deoptimize_reason(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word32_equal(ConstOrV::from_v(left_w32), <ConstOrV<Word32, u32>>::new(0)),
                                        frame_state,
                                        DeoptimizeReason::MinusZero,
                                        feedback.p(),
                                    );
                                // Check if {lhs} is MIN_INT and {rhs} is -1, in which case we'd
                                // have to return -kMinInt, which is not representable as Word32.
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_bind_if(
                                        ConditionWithHint::new(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .word32_equal(
                                                <ConstOrV<Word32, u32>>::from_v(left_w32),
                                                <ConstOrV<Word32, u32>>::new(MIN_INT as u32),
                                            ),
                                            BranchHint::False,
                                        ),
                                        state.p(),
                                    ) {
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .deoptimize_if_deoptimize_reason(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .word32_equal(
                                                ConstOrV::from_v(right_w32),
                                                <ConstOrV<Word32, u32>>::new(u32::MAX),
                                            ),
                                            frame_state,
                                            DeoptimizeReason::Overflow,
                                            feedback.p(),
                                        );
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_end_if(state.p());
                                }
                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).int32_div(<ConstOrV<Word32, u32>>::from_v(left_w32), <ConstOrV<Word32, u32>>::from_v(right_w32)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        let value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        let lossless =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_equal(
                                    ConstOrV::from_v(left_w32),
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word32_mul(ConstOrV::from_v(value), ConstOrV::from_v(right_w32)),
                                    ),
                                );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .deoptimize_if_not_deoptimize_reason(
                                lossless,
                                frame_state,
                                DeoptimizeReason::LostPrecision,
                                feedback.p(),
                            );
                        V::<Word>::from_v_word32_word_with_bits(value)
                    }
                } else {
                    // DCHECK_EQ(rep, WordRepresentation::word64());
                    // DCHECK(Is64());
                    let left_w64 = V::<Word64>::cast(left);
                    let right_w64 = V::<Word64>::cast(right);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .deoptimize_if_deoptimize_reason(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word64_equal(
                                    ConstOrV::from_v(right_w64),
                                    ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                                ),
                            frame_state,
                            DeoptimizeReason::DivisionByZero,
                            feedback.p(),
                        );
                    // Check if {lhs} is kMinInt64 and {rhs} is -1, in which case we'd
                    // have to return -kMinInt64, which is not representable as Word64.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word64_equal(
                                        ConstOrV::<Word64, usize, optional_2<usize>>::from_v(left_w64),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(isize::MIN as usize),
                                    ),
                                    BranchHint::False,
                                ),
                                state.p(),
                            )
                        {
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .deoptimize_if_deoptimize_reason(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word64_equal(
                                        ConstOrV::from_v(right_w64),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(usize::MAX),
                                    ),
                                    frame_state,
                                    DeoptimizeReason::Overflow,
                                    feedback.p(),
                                );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    V::<Word>::from_v_word64_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int64_div(ConstOrV::from_v(left_w64), ConstOrV::from_v(right_w64)),
                    )
                }
            }
            WordBinopDeoptOnOverflowOpKind::SignedMod => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast(left);
                    let right_w32 = V::<Word32>::cast(right);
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
                    rt::object!(
                        rhs_checked = Label::<LabelBase<false, Word32>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        done = Label::<LabelBase<false, Word32>>::construct(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    // Check if {rhs} is not strictly positive.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .int32_less_than_or_equal(
                                        <ConstOrV<Word32, u32>>::from_v(right_w32),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                state.p(),
                            )
                        {
                            // Negate {rhs}, might still produce a negative result in case of
                            // -2^31, but that is handled safely below.
                            let temp =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_sub(<ConstOrV<Word32, u32>>::new(0), ConstOrV::from_v(right_w32));
                            // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .deoptimize_if_not_deoptimize_reason(
                                    temp,
                                    frame_state,
                                    DeoptimizeReason::DivisionByZero,
                                    feedback.p(),
                                );
                            goto!(self, rhs_checked, temp, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            goto!(self, rhs_checked, right_w32, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    let rhs_value =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind(rhs_checked, SourceLocation::current_if_debug())
                            .parts()
                            .1;
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .int32_less_than(
                                        <ConstOrV<Word32, u32>>::from_v(left_w32),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                state.p(),
                            )
                        {
                            // The {lhs} is a negative integer. This is very unlikely and
                            // we intentionally don't use the build_uint32_mod() here, which
                            // would try to figure out whether {rhs} is a power of two,
                            // since this is intended to be a slow-path.
                            let temp =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .uint32_mod(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .word32_sub(<ConstOrV<Word32, u32>>::new(0), ConstOrV::from_v(left_w32)),
                                        ),
                                        ConstOrV::from_v(rhs_value),
                                    );
                            // Check if we would have to return -0.
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .deoptimize_if_deoptimize_reason(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_equal(ConstOrV::from_v(temp), <ConstOrV<Word32, u32>>::new(0)),
                                    frame_state,
                                    DeoptimizeReason::MinusZero,
                                    feedback.p(),
                                );
                            goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_sub(<ConstOrV<Word32, u32>>::new(0), <ConstOrV<Word32, u32>>::from_v(temp)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            // The {lhs} is a non-negative integer.
                            goto!(self, done, self.build_uint32_mod::<AssemblerMachineLoweringReducer, List1>(left_w32, rhs_value), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                        .parts()
                        .1;
                    V::<Word>::from_v_word32_word_with_bits(result)
                } else {
                    // DCHECK_EQ(rep, WordRepresentation::word64());
                    // DCHECK(Is64());
                    let left_w64 = V::<Word64>::cast(left);
                    let right_w64 = V::<Word64>::cast(right);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .deoptimize_if_deoptimize_reason(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word64_equal(
                                    ConstOrV::from_v(right_w64),
                                    ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                                ),
                            frame_state,
                            DeoptimizeReason::DivisionByZero,
                            feedback.p(),
                        );
                    // While the mod-result cannot overflow, the underlying instruction is
                    // `idiv` and will trap when the accompanying div-result overflows.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word64_equal(
                                        ConstOrV::<Word64, usize, optional_2<usize>>::from_v(left_w64),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(isize::MIN as usize),
                                    ),
                                    BranchHint::False,
                                ),
                                state.p(),
                            )
                        {
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .deoptimize_if_deoptimize_reason(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word64_equal(
                                        ConstOrV::from_v(right_w64),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(usize::MAX),
                                    ),
                                    frame_state,
                                    DeoptimizeReason::Overflow,
                                    feedback.p(),
                                );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    V::<Word>::from_v_word64_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int64_mod(ConstOrV::from_v(left_w64), ConstOrV::from_v(right_w64)),
                    )
                }
            }
            WordBinopDeoptOnOverflowOpKind::UnsignedDiv => {
                // DCHECK_EQ(rep, WordRepresentation::word32());
                let left_w32 = V::<Word32>::cast(left);
                let right_w32 = V::<Word32>::cast(right);
                // Check if the {rhs} is a known power of two.
                let mut divisor: i32 = 0;
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .matcher()
                    .match_power_of_two_word32_constant(V::from_v_word32_word_with_bits(right_w32), divisor.p())
                {
                    // Since we know that {rhs} is a power of two, we can perform a fast
                    // check to see if the relevant least significant bits of the {lhs}
                    // are all zero, and if so we know that we can perform a division
                    // safely (and fast by doing a logical - aka zero extending - right
                    // shift on {lhs}).
                    let check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_equal(
                            ConstOrV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(left_w32),
                                        <ConstOrV<Word32, u32>>::new(divisor.wrapping_sub(1) as u32),
                                    ),
                            ),
                            <ConstOrV<Word32, u32>>::new(0),
                        );
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .deoptimize_if_not_deoptimize_reason(
                            check,
                            frame_state,
                            DeoptimizeReason::LostPrecision,
                            feedback.p(),
                        );
                    V::<Word>::from_v_word32_word_with_bits(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_shift_right_logical(
                                ConstOrV::from_v(left_w32),
                                <ConstOrV<Word32, u32>>::new(which_power_of_two_i32(divisor) as u32),
                            ),
                    )
                } else {
                    // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .deoptimize_if_deoptimize_reason(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_equal(ConstOrV::from_v(right_w32), <ConstOrV<Word32, u32>>::new(0)),
                            frame_state,
                            DeoptimizeReason::DivisionByZero,
                            feedback.p(),
                        );
                    // Perform the actual unsigned integer division.
                    let value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .uint32_div(ConstOrV::from_v(left_w32), ConstOrV::from_v(right_w32));
                    // Check if the remainder is non-zero.
                    let lossless =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                ConstOrV::from_v(left_w32),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_mul(ConstOrV::from_v(right_w32), ConstOrV::from_v(value)),
                                ),
                            );
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .deoptimize_if_not_deoptimize_reason(
                            lossless,
                            frame_state,
                            DeoptimizeReason::LostPrecision,
                            feedback.p(),
                        );
                    V::<Word>::from_v_word32_word_with_bits(value)
                }
            }
            WordBinopDeoptOnOverflowOpKind::UnsignedMod => {
                // DCHECK_EQ(rep, WordRepresentation::word32());
                let left_w32 = V::<Word32>::cast(left);
                let right_w32 = V::<Word32>::cast(right);
                // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(ConstOrV::from_v(right_w32), <ConstOrV<Word32, u32>>::new(0)),
                        frame_state,
                        DeoptimizeReason::DivisionByZero,
                        feedback.p(),
                    );
                V::<Word>::from_v_word32_word_with_bits(
                    self.build_uint32_mod::<AssemblerMachineLoweringReducer, List1>(left_w32, right_w32),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_bigint_binop(
        &self,
        left: V<BigInt>,
        right: V<BigInt>,
        frame_state: V<EagerFrameState>,
        kind: BigIntBinopOpKind,
    ) -> V<BigInt> {
        let builtin = self.get_builtin_for_bigint_binop(kind);
        match kind {
            BigIntBinopOpKind::Add
            | BigIntBinopOpKind::Sub
            | BigIntBinopOpKind::BitwiseAnd
            | BigIntBinopOpKind::BitwiseXor
            | BigIntBinopOpKind::ShiftLeft
            | BigIntBinopOpKind::ShiftRightArithmetic => {
                let result = V::<Numeric>::from_op_index(
                    self.call_builtin_for_bigint_op(builtin, initializer_list::of(&[left.base, right.base])),
                );
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .object_is_smi_2(V::from_v_numeric(result)),
                        frame_state,
                        DeoptimizeReason::BigIntTooBig,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                V::<BigInt>::cast(result)
            }
            BigIntBinopOpKind::Mul | BigIntBinopOpKind::Div | BigIntBinopOpKind::Mod => {
                let result = V::<Numeric>::from_op_index(
                    self.call_builtin_for_bigint_op(builtin, initializer_list::of(&[left.base, right.base])),
                );
                // Check for exception sentinel: Smi 1 is returned to signal
                // TerminationRequested.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tagged_equal(
                                        V::<MaybeObject>::from_v_numeric(result),
                                        V::<MaybeObject>::from_v_smi(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .tag_smi(<ConstOrV<Word32, u32>>::new(1)),
                                        ),
                                    ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .call_runtime_machine_lowering_reducer(
                                V::from_v_native_context(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .heap_constant(self.broker.target_native_context().object()),
                                ),
                                Ptr::to(&mut NoArguments { _empty: 0 }),
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .unreachable();
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig or DivisionByZero.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .object_is_smi_2(V::from_v_numeric(result)),
                        frame_state,
                        if matches!(kind, BigIntBinopOpKind::Mul) {
                            DeoptimizeReason::BigIntTooBig
                        } else {
                            DeoptimizeReason::DivisionByZero
                        },
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                V::<BigInt>::cast(result)
            }
            BigIntBinopOpKind::BitwiseOr => V::<BigInt>::from_op_index(
                self.call_builtin_for_bigint_op(builtin, initializer_list::of(&[left.base, right.base])),
            ),
        }
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison(
        &self,
        left: V<BigInt>,
        right: V<BigInt>,
        kind: BigIntComparisonOpKind,
    ) -> V<Boolean> {
        match kind {
            BigIntComparisonOpKind::Equal => V::<Boolean>::from_op_index(
                self.call_builtin_for_bigint_op(builtin::BigIntEqual, initializer_list::of(&[left.base, right.base])),
            ),
            BigIntComparisonOpKind::LessThan => {
                V::<Boolean>::from_op_index(self.call_builtin_for_bigint_op(
                    builtin::BigIntLessThan,
                    initializer_list::of(&[left.base, right.base]),
                ))
            }
            BigIntComparisonOpKind::LessThanOrEqual => V::<Boolean>::from_op_index(self.call_builtin_for_bigint_op(
                builtin::BigIntLessThanOrEqual,
                initializer_list::of(&[left.base, right.base]),
            )),
        }
    }

    #[inline]
    // DCHECK_EQ(kind, BigIntUnaryOp::Kind::Negate);
    pub unsafe fn reduce_bigint_unary(&self, input: V<BigInt>, kind: BigIntUnaryOpKind) -> V<BigInt> {
        V::from_op_index(
            self.call_builtin_for_bigint_op(builtin::BigIntUnaryMinus, initializer_list::of(&[input.base])),
        )
    }

    #[inline]
    pub unsafe fn reduce_string_at(&self, string: V<String>, pos: V<Word64>, kind: StringAtOpKind) -> V<Word32> {
        if matches!(kind, StringAtOpKind::CharCode) {
            rt::object!(
                done = Label::<LabelBase<false, Word32>>::construct(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            let cst = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .matcher()
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_v_string(string));
            if !cst.is_null() && matches!(cst.kind, ConstantOpKind::HeapObject) {
                // For constant SeqString, we have a fast-path that doesn't run through
                // the loop. It requires fewer loads (we only load the map once, but not
                // the instance type), uses static 1/2-byte, and only uses a single
                // comparison to check that the string has indeed the correct SeqString
                // map.
                rt::object!(unpark = UnparkedScopeIfNeeded::construct(self.broker, true));
                let ref_ = make_ref_handle_heap_object(self.broker, cst.handle());
                if ref_.is_string() {
                    let str_ = ref_.as_string();
                    let map = str_.map(self.broker);
                    if map.is_seq_string_map() {
                        let dynamic_map =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_map_field(V::from_v_string(string), SharedFlag::new(false));
                        let expected_map = map.object();
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .tagged_equal(
                                        V::<MaybeObject>::from_v_map(dynamic_map),
                                        V::<MaybeObject>::from_v_map(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant::<Map, Handle_2<Map>>(expected_map),
                                        ),
                                    ),
                                    BranchHint::None,
                                ),
                                state.p(),
                            )
                        {
                            let one_byte = map.is_one_byte_string_map();
                            goto!(self, done, self.load_from_seq_string::<AssemblerMachineLoweringReducer, List1>(V::from_v_string(string), pos, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_constant_i32(one_byte as i32)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                }
            }
            rt::object!(
                seq_string = Label::<LabelBase_2<false>>::construct_stack_bottom(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            rt::object!(
                external_string = Label::<LabelBase_2<false>>::construct_stack_bottom(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            rt::object!(
                cons_string = Label::<LabelBase_2<false>>::construct_stack_bottom(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            rt::object!(
                sliced_string = Label::<LabelBase_2<false>>::construct_stack_bottom(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            rt::object!(
                thin_string = Label::<LabelBase_2<false>>::construct_stack_bottom(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            // TODO(dmercadier): the runtime label should be deferred, and because
            // Labels/Blocks don't have deferred annotation, we achieve this by
            // marking all branches to this Label as UNLIKELY, but 1) it's easy to
            // forget one, and 2) it makes the code less clear: `if(x) {} else
            // if(likely(y)) {} else {}` looks like `y` is more likely than `x`, but
            // it just means that `y` is more likely than `!y`.
            rt::object!(
                runtime = Label::<LabelBase_2<false>>::construct_stack_bottom(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            // We need a loop here to properly deal with indirect strings
            // (SlicedString, ConsString and ThinString).
            rt::object!(loop_ = LoopLabel_2::construct_stack_bottom(self.p(), SourceLocation::current_if_debug()));
            rt::object!(ScopedVar<String, AssemblerMachineLoweringReducer>, receiver = ScopedVar::<String, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, V<String>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.p(), string));
            rt::object!(ScopedVar<Word64, AssemblerMachineLoweringReducer>, position = ScopedVar::<Word64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.p(), ConstOrV::<Word64, usize, optional_2<usize>>::from_v(pos)));
            goto_6!(self, loop_, AssemblerOpInterfaceMachineLoweringReducer);
            let run_loop_2666 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_loop::<_, _, _, TupleBool>(loop_, SourceLocation::current_if_debug())
                .parts()
                .0;
            if run_loop_2666 {
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_map_field(receiver.to_v_2::<Object, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), SharedFlag::new(false));
                let map_bits = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .truncate_word_ptr_to_word32(ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .bitcast_tagged_to_word_ptr(V::from_v_map(map)),
                    ));
                // Check the string map ranges in dense increasing order, to avoid
                // needing to subtract away the lower bound.
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than_or_equal(
                                ConstOrV::from_v(map_bits),
                                <ConstOrV<Word32, u32>>::new(UniqueMapRangeOfStringType::SEQ_STRING.second)
                            ),
                        BranchHint::None
                    ),
                    seq_string,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than_or_equal(
                                ConstOrV::from_v(map_bits),
                                <ConstOrV<Word32, u32>>::new(UniqueMapRangeOfStringType::EXTERNAL_STRING.second)
                            ),
                        BranchHint::None
                    ),
                    external_string,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than_or_equal(
                                ConstOrV::from_v(map_bits),
                                <ConstOrV<Word32, u32>>::new(UniqueMapRangeOfStringType::CONS_STRING.second)
                            ),
                        BranchHint::None
                    ),
                    cons_string,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than_or_equal(
                                ConstOrV::from_v(map_bits),
                                <ConstOrV<Word32, u32>>::new(UniqueMapRangeOfStringType::SLICED_STRING.second)
                            ),
                        BranchHint::None
                    ),
                    sliced_string,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than_or_equal(
                                ConstOrV::from_v(map_bits),
                                <ConstOrV<Word32, u32>>::new(UniqueMapRangeOfStringType::THIN_STRING.second)
                            ),
                        BranchHint::None
                    ),
                    thin_string,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).unreachable();
                let is_bound_2720 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_label(seq_string, SourceLocation::current_if_debug())
                        .parts()
                        .0;
                if is_bound_2720 {
                    let is_one_byte =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(map_bits),
                                        <ConstOrV<Word32, u32>>::new(STRING_MAP_ENCODING_MASK),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(ONE_BYTE_STRING_MAP_BIT),
                            );
                    goto!(self, done, self.load_from_seq_string::<AssemblerMachineLoweringReducer, List1>(receiver.to_v_2::<Object, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), position.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), is_one_byte), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                }
                let is_bound_2734 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_label(external_string, SourceLocation::current_if_debug())
                        .parts()
                        .0;
                if is_bound_2734 {
                    // We need to bailout to the runtime for uncached external
                    // strings.

                    let is_uncached_external_string =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than_or_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_sub(
                                        ConstOrV::from_v(map_bits),
                                        <ConstOrV<Word32, u32>>::new(
                                            UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING.first,
                                        ),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(
                                    UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING
                                        .second
                                        .wrapping_sub(UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING.first),
                                ),
                            );
                    goto_if!(
                        self,
                        ConditionWithHint::new(is_uncached_external_string, BranchHint::False),
                        runtime,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                    let data = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<Any>(
                            receiver.to_v_2::<Object, MachineLoweringReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            >>(),
                            Ptr::to(&mut AccessBuilder::for_external_string_resource_data()),
                        )
                        .base;
                    let is_two_byte =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(map_bits),
                                        <ConstOrV<Word32, u32>>::new(STRING_MAP_ENCODING_MASK),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(TWO_BYTE_STRING_MAP_BIT),
                            );
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if(ConditionWithHint::new(is_two_byte, BranchHint::None), state.p())
                    {
                        let twobyte_size_log2: u8 = 1;
                        let value = V::<Word32>::from_op_index(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_optional_op_index(
                                    data,
                                    position.to_optional_op_index::<MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >>(),
                                    LoadOpKind::aligned(BaseTaggedness::UntaggedBase),
                                    MemoryRepresentation::uint16(),
                                    0,
                                    twobyte_size_log2,
                                ),
                        );
                        goto!(self, done, value, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        let onebyte_size_log2: u8 = 0;
                        let value = V::<Word32>::from_op_index(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .load_optional_op_index(
                                    data,
                                    position.to_optional_op_index::<MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >>(),
                                    LoadOpKind::aligned(BaseTaggedness::UntaggedBase),
                                    MemoryRepresentation::uint8(),
                                    0,
                                    onebyte_size_log2,
                                ),
                        );
                        goto!(self, done, value, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let is_bound_2779 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_label(cons_string, SourceLocation::current_if_debug())
                        .parts()
                        .0;
                if is_bound_2779 {
                    let second = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<String>(
                            receiver.to_v_2::<Object, MachineLoweringReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            >>(),
                            Ptr::to(&mut AccessBuilder::for_cons_string_second()),
                        );
                    goto_if_not!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .tagged_equal(
                                    V::<MaybeObject>::from_v_string(second),
                                    V::<MaybeObject>::from_v_internalized_string(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .heap_constant::<InternalizedString, Handle_2<InternalizedString>>(
                                            self.factory.empty_string()
                                        )
                                    )
                                ),
                            BranchHint::True
                        ),
                        runtime,
                        AssemblerOpInterfaceMachineLoweringReducer
                    );
                    receiver.assign::<V<String>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_field::<String>(receiver.to_v_2::<Object, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), Ptr::to(&mut AccessBuilder::for_cons_string_first())));
                    goto_6!(self, loop_, AssemblerOpInterfaceMachineLoweringReducer);
                }
                let is_bound_2790 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_label(sliced_string, SourceLocation::current_if_debug())
                        .parts()
                        .0;
                if is_bound_2790 {
                    let offset = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<Smi>(
                            receiver.to_v_2::<Object, MachineLoweringReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            >>(),
                            Ptr::to(&mut AccessBuilder::for_sliced_string_offset()),
                        );
                    receiver.assign::<V<String>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_field::<String>(receiver.to_v_2::<Object, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), Ptr::to(&mut AccessBuilder::for_sliced_string_parent())));
                    // Clamp accumulated offsets using 32-bit wrapping arithmetic to
                    // prevent out-of-sandbox reads under memory corruption (see
                    // b/519768343).
                    let position_32 =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .truncate_word_ptr_to_word32(position.to_const_or_v::<usize, MachineLoweringReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            >>());
                    let new_position_32 =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_add(
                                ConstOrV::from_v(position_32),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .untag_smi_smi(offset),
                                ),
                            );
                    position.assign::<ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_uint32_to_uint_ptr(new_position_32)));
                    goto_6!(self, loop_, AssemblerOpInterfaceMachineLoweringReducer);
                }
                let is_bound_2805 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_label(thin_string, SourceLocation::current_if_debug())
                        .parts()
                        .0;
                if is_bound_2805 {
                    receiver.assign::<V<String>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_field::<String>(receiver.to_v_2::<Object, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), Ptr::to(&mut AccessBuilder::for_thin_string_actual())));
                    goto_6!(self, loop_, AssemblerOpInterfaceMachineLoweringReducer);
                }
                let is_bound_2811 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_label(runtime, SourceLocation::current_if_debug())
                        .parts()
                        .0;
                if is_bound_2811 {
                    let value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_runtime::<StringCharCodeAt, _, Smi, { StringCharCodeAt::FUNCTION as i32 }, { StringCharCodeAt::CAN_TRIGGER_LAZY_DEOPT }, ()>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).no_context_constant(), Ptr::to(&mut StringCharCodeAtArguments { string: receiver.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), index: V::from_v_smi(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tag_smi(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).truncate_word_ptr_to_word32(position.to_const_or_v::<usize, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>())))) })));
                    goto!(self, done, value, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_loop(loop_);
            }
            let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                .parts()
                .1;
            result
        } else {
            self.load_surrogate_pair_at::<AssemblerMachineLoweringReducer, List1>(
                string,
                OptionalV::new(),
                pos,
                UnicodeEncoding::UTF32,
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_string_length(&self, string: V<String>) -> V<Word32> {
        // TODO(dmercadier): Somewhere (maybe not here but instead in a new
        // SimplifiedOptimizationReducer?), constant fold StringLength(Constant).
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<Word32>(V::from_v_string(string), Ptr::to(&mut AccessBuilder::for_string_length()))
    }

    #[inline]
    pub unsafe fn reduce_typed_array_length(
        &self,
        typed_array: V<JSTypedArray>,
        elements_kind: ElementsKind,
    ) -> V<Word64> {
        // TODO(dmercadier): Somewhere (maybe not here but instead in a new
        // SimplifiedOptimizationReducer?), constant fold
        // typed_array_length(Constant).
        let byte_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<Word64>(
                V::<Object>::from_v_js_typed_array(typed_array),
                Ptr::to(&mut AccessBuilder::for_js_typed_array_byte_length()),
            );
        check!(
            !is_rab_gsab_typed_array_elements_kind(elements_kind),
            c"!IsRabGsabTypedArrayElementsKind(elements_kind)"
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .word_ptr_shift_right_logical(
                ConstOrV::from_v(byte_length),
                <ConstOrV<Word32, u32>>::new(elements_kind_to_shift_size(elements_kind) as u32),
            )
    }

    #[inline]
    pub unsafe fn reduce_string_index_of(&self, string: V<String>, search: V<String>, position: V<Smi>) -> V<Smi> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<BuiltinStringIndexOf, _, Smi, { BuiltinStringIndexOf::FUNCTION }, { BuiltinStringIndexOf::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut StringIndexOfArguments { s: string, search_string: search, start: position }))
    }

    #[inline]
    pub unsafe fn reduce_string_from_code_point_at(&self, string: V<String>, index: V<Word64>) -> V<String> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<StringFromCodePointAt, _, String, { StringFromCodePointAt::FUNCTION }, { StringFromCodePointAt::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut StringFromCodePointAtArguments { receiver: string, position: index }))
    }

    #[inline]
    pub unsafe fn reduce_string_to_case_intl(
        &self,
        string: V<String>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: StringToCaseIntlOpKind,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<String> {
        if matches!(kind, StringToCaseIntlOpKind::Lower) {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin_lazy_frame_state_context::<StringToLowerCaseIntl, _, String, { StringToLowerCaseIntl::FUNCTION }, { StringToLowerCaseIntl::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut StringToLowerCaseIntlArguments { string }), lazy_deopt_on_throw)
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_runtime_lazy_frame_state::<StringToUpperCaseIntl, _, String, { StringToUpperCaseIntl::FUNCTION as i32 }, { StringToUpperCaseIntl::CAN_TRIGGER_LAZY_DEOPT }, ()>(OptionalV::from_v(frame_state), context, Ptr::to(&mut StringToUpperCaseIntlArguments { string }), lazy_deopt_on_throw)
        }
    }

    #[inline]
    pub unsafe fn create_substring(&self, string: V<String>, start: V<Word32>, end: V<Word32>) -> V<String> {
        rt::object!(
            done = Label::<LabelBase<false, String>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            right_type = Label::<LabelBase_2<false>>::construct_stack_bottom(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            single_char = Label::<LabelBase_2<false>>::construct_stack_bottom(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            slow = Label::<LabelBase_2<false>>::construct_stack_bottom(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_map_field(V::from_v_string(string), SharedFlag::new(false));
        let instance_type = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_instance_type_field(map);
        // Fast path for INTERNALIZED_ONE_BYTE_STRING_TYPE /
        // SEQ_ONE_BYTE_STRING_TYPE and length < Substring::MIN_LENGTH.
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(
                    ConstOrV::from_v(instance_type),
                    <ConstOrV<Word32, u32>>::new(instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as u32)
                ),
                BranchHint::None
            ),
            right_type,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(
                    ConstOrV::from_v(instance_type),
                    <ConstOrV<Word32, u32>>::new(instance_types::SEQ_ONE_BYTE_STRING_TYPE as u32)
                ),
                BranchHint::None
            ),
            right_type,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        goto_3!(self, slow, AssemblerOpInterfaceMachineLoweringReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_label(right_type, SourceLocation::current_if_debug())
            .parts();
        {
            let length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .word32_sub(ConstOrV::from_v(end), ConstOrV::from_v(start));
            let mut length_ptr = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .change_int32_to_int_ptr(ConstOrV::from_v(length));
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .int_ptr_less_than(
                            ConstOrV::from_v(length_ptr),
                            ConstOrV::<Word64, usize, optional_2<usize>>::new(SlicedString::MIN_LENGTH as usize)
                        ),
                    BranchHint::None
                ),
                slow,
                AssemblerOpInterfaceMachineLoweringReducer
            );
            goto_if!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word_ptr_equal(
                            ConstOrV::from_v(length_ptr),
                            ConstOrV::<Word64, usize, optional_2<usize>>::new(1)
                        ),
                    BranchHint::None
                ),
                single_char,
                AssemblerOpInterfaceMachineLoweringReducer
            );
            // Calculate the allocation size: Header + Length * 1 (ONE_BYTE_SIZE),
            // aligned to OBJECT_ALIGNMENT.
            let mut size = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .word_ptr_add(
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int_ptr_constant(ObjectTraitsSeqOneByteString::HEADER_SIZE as isize),
                    ),
                    ConstOrV::from_v(length_ptr),
                );
            // Align: (size + OBJECT_ALIGNMENT_MASK) & ~OBJECT_ALIGNMENT_MASK
            size = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .word_ptr_bitwise_and(
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word_ptr_add(
                                ConstOrV::from_v(size),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .int_ptr_constant(OBJECT_ALIGNMENT - 1),
                                ),
                            ),
                    ),
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int_ptr_constant(!(OBJECT_ALIGNMENT - 1)),
                    ),
                );
            let mut new_string = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .allocate::<SeqOneByteString>(
                    ConstOrV::from_v(size),
                    AllocationType::Young,
                    AllocationAlignment::TaggedAligned,
                );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .initialize_field_object(
                    new_string.p(),
                    Ptr::to(&mut AccessBuilderTS::for_map(WriteBarrierKind::MapWriteBarrier)),
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .seq_one_byte_string_map_constant(),
                );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).initialize_field(
                new_string.p(),
                Ptr::to(&mut AccessBuilderTS::for_name_raw_hash_field()),
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_constant_i32(Name::EMPTY_HASH_FIELD),
                ),
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).initialize_field(
                new_string.p(),
                Ptr::to(&mut AccessBuilderTS::for_string_length()),
                ConstOrV::from_v(length),
            );
            let access = AccessBuilderTS::for_seq_one_byte_string_character();
            let start_ptr = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .change_int32_to_int_ptr(ConstOrV::from_v(start));
            rt::object!(ScopedVar<Word64, AssemblerMachineLoweringReducer>, index = ScopedVar::<Word64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.p(), ConstOrV::<Word64, usize, optional_2<usize>>::new(0)));
            // TODO(marja): Loop 4 bytes at once.
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_3<V<Word32>>);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_while(parts, {
                            t.p().construct(MachineLoweringReducerCreateSubstringClosure::<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                AssemblerMachineLoweringReducer,
                            > {
                                this_: self.p(),
                                index,
                                length_ptr: length_ptr.p(),
                            });
                            t.live()
                        });
                }
                let _parts = rt::guard(parts);
                let run_loop_2926 = parts.__base.__value.p();
                let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
                let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
                if *run_loop_2926 {
                    let char_code =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .load_non_array_buffer_element::<Word32, _>(
                                string,
                                Ptr::to(&mut AccessBuilder::for_seq_one_byte_string_character()),
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .word_ptr_add(
                                        index.to_const_or_v::<usize, MachineLoweringReducer<
                                            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                        >>(),
                                        ConstOrV::from_v(start_ptr),
                                    ),
                            );
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).initialize_element(new_string.p(), access.p(), index.to_const_or_v::<usize, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), char_code);
                    index.assign::<ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(index.to_const_or_v::<usize, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), ConstOrV::<Word64, usize, optional_2<usize>>::new(1))));
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
                }
            }
            // Padding must be zeroed.
            let mut payload_size =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_sub(
                    ConstOrV::from_v(size),
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int_ptr_constant(access.header_size as isize),
                    ),
                );
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_3<V<Word32>>);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_while(parts, {
                            t.p().construct(MachineLoweringReducerCreateSubstringClosure_2::<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                AssemblerMachineLoweringReducer,
                            > {
                                this_: self.p(),
                                index,
                                payload_size: payload_size.p(),
                            });
                            t.live()
                        });
                }
                let _parts = rt::guard(parts);
                let run_loop_2937 = parts.__base.__value.p();
                let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
                let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
                if *run_loop_2937 {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).initialize_element(new_string.p(), access.p(), index.to_const_or_v::<usize, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_constant_i32(0));
                    index.assign::<ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(index.to_const_or_v::<usize, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), ConstOrV::<Word64, usize, optional_2<usize>>::new(1))));
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
                }
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_goto(
                    done,
                    Ptr::to(&mut TupleV::<V<String>>::from_value_2::<_, SeqOneByteString>(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .finish_initialization::<SeqOneByteString>(new_string.p()),
                    )),
                );
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_label(single_char, SourceLocation::current_if_debug())
            .parts();
        let start_ptr = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .change_int32_to_int_ptr(ConstOrV::from_v(start));
        let char_code = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_non_array_buffer_element::<Word32, _>(
                string,
                Ptr::to(&mut AccessBuilder::for_seq_one_byte_string_character()),
                start_ptr,
            );
        goto!(
            self,
            done,
            self.string_from_single_char_code::<AssemblerMachineLoweringReducer, List1>(char_code),
            AssemblerOpInterfaceMachineLoweringReducer
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_label(slow, SourceLocation::current_if_debug())
            .parts();
        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<BuiltinStringSubstring, StringSubstringArguments, String, { BuiltinStringSubstring::FUNCTION }, { BuiltinStringSubstring::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut StringSubstringArguments { string, from: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_int_ptr(<ConstOrV<Word32, u32>>::from_v(start)), to: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_int_ptr(<ConstOrV<Word32, u32>>::from_v(end)) })), AssemblerOpInterfaceMachineLoweringReducer);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_string_substring(&self, string: V<String>, start: V<Word32>, end: V<Word32>) -> V<String> {
        let s = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .change_int32_to_int_ptr(ConstOrV::from_v(start));
        let e = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .change_int32_to_int_ptr(ConstOrV::from_v(end));
        // TODO(marja): This can be replaced with create_substring too, but we need
        // bounds checking outside.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<BuiltinStringSubstring, _, String, { BuiltinStringSubstring::FUNCTION }, { BuiltinStringSubstring::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut StringSubstringArguments { string, from: s, to: e }))
    }

    #[inline]
    pub unsafe fn reduce_string_slice(&self, string: V<String>, start: V<Word32>, end: V<Word32>) -> V<String> {
        let length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .string_length(string);
        // Avoid negating `start` and `end`, so that INT32_MIN is handled correctly.

        rt::scoped!(ScopedVar<Word32, AssemblerMachineLoweringReducer>, relative_start = ScopedVar::<Word32, AssemblerMachineLoweringReducer>::new::<_, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(self.p()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int32_less_than(<ConstOrV<Word32, u32>>::from_v(start), <ConstOrV<Word32, u32>>::new(0)),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                relative_start.assign::<ConstOrV<Word32, u32>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_add(ConstOrV::from_v(length), ConstOrV::from_v(start))));
                relative_start.assign::<ConstOrV<Word32, u32>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_select_2(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).int32_less_than(relative_start.to_const_or_v::<u32, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), <ConstOrV<Word32, u32>>::new(0))), <ConstOrV<Word32, u32>>::new(0), relative_start.to_const_or_v::<u32, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>())));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                relative_start.assign::<ConstOrV<Word32, u32>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_select_2(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).int32_less_than(ConstOrV::from_v(start), ConstOrV::from_v(length))), ConstOrV::from_v(start), ConstOrV::from_v(length))));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        rt::scoped!(ScopedVar<Word32, AssemblerMachineLoweringReducer>, relative_end = ScopedVar::<Word32, AssemblerMachineLoweringReducer>::new::<_, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(self.p()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .int32_less_than(<ConstOrV<Word32, u32>>::from_v(end), <ConstOrV<Word32, u32>>::new(0)),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                relative_end.assign::<ConstOrV<Word32, u32>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_add(ConstOrV::from_v(length), ConstOrV::from_v(end))));
                relative_end.assign::<ConstOrV<Word32, u32>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_select_2(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).int32_less_than(relative_end.to_const_or_v::<u32, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), <ConstOrV<Word32, u32>>::new(0))), <ConstOrV<Word32, u32>>::new(0), relative_end.to_const_or_v::<u32, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>())));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                relative_end.assign::<ConstOrV<Word32, u32>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_select_2(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).int32_less_than_or_equal(ConstOrV::from_v(end), ConstOrV::from_v(length))), ConstOrV::from_v(end), ConstOrV::from_v(length))));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        // substring() and slice() handle end < start differently; return empty here
        // if end <= start.
        rt::scoped!(ScopedVar<String, AssemblerMachineLoweringReducer>, result = ScopedVar::<String, AssemblerMachineLoweringReducer>::new::<_, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(self.p()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).int32_less_than_or_equal(relative_end.to_const_or_v::<u32, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), relative_start.to_const_or_v::<u32, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>()), BranchHint::None), state.p()) {
                result.assign::<V<String>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(V::<String>::from_v_internalized_string(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(self.factory.empty_string())));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                result.assign::<V<String>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.create_substring(string, relative_start.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), relative_end.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>()));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        result.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>()
    }

    #[inline]
    pub unsafe fn reduce_string_concat(&self, length: V<Smi>, left: V<String>, right: V<String>) -> V<String> {
        // TODO(nicohartmann@): Port StringBuilder once it is stable.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin_context::<StringAddNoMapCheck, _, String, { StringAddNoMapCheck::FUNCTION }, { StringAddNoMapCheck::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).no_context_constant(), Ptr::to(&mut StringAddNoMapCheckArguments { left, right }))
    }

    #[inline]
    pub unsafe fn reduce_string_comparison(
        &self,
        left: V<String>,
        right: V<String>,
        kind: StringComparisonOpKind,
    ) -> V<Boolean> {
        match kind {
            StringComparisonOpKind::Equal => {
                rt::object!(done = Label::<LabelBase<false, Boolean>>::construct(self.p(), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_goto_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::from_v_string(left), V::from_v_string(right)), BranchHint::None), done, Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, True>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant::<True, Handle_2<True>>(self.factory.true_value()))));
                self.generate_string_equal_builtin_call(left, right, done);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind(done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            StringComparisonOpKind::LessThan => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<BuiltinStringComparison<{ builtin::StringLessThan }>, _, Boolean, { BuiltinStringComparison::<{ builtin::StringLessThan }>::FUNCTION_STRING_LESS_THAN }, { STRING_COMPARISON_CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut StringComparisonArguments::<{ builtin::StringLessThan }> { left, right })),
            StringComparisonOpKind::LessThanOrEqual => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<BuiltinStringComparison<{ builtin::StringLessThanOrEqual }>, _, Boolean, { BuiltinStringComparison::<{ builtin::StringLessThanOrEqual }>::FUNCTION_STRING_LESS_THAN_OR_EQUAL }, { STRING_COMPARISON_CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut StringComparisonArguments::<{ builtin::StringLessThanOrEqual }> { left, right })),
        }
    }

    #[inline]
    pub unsafe fn reduce_string_or_oddball_strict_equal(
        &self,
        left: V<HeapObject>,
        right: V<HeapObject>,
    ) -> V<Boolean> {
        rt::object!(
            done = Label::<LabelBase<false, Boolean>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .tagged_equal(V::from_v_heap_object(left), V::from_v_heap_object(right)),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, True>(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .heap_constant::<True, Handle_2<True>>(self.factory.true_value()),
                )),
            );
        // This code is only used for strict equality. If either left or right
        // is not a string, then they must be non-equal (they cannot be the
        // same oddball, since that was checked above).

        let left_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_map_field(V::from_v_heap_object(left), SharedFlag::new(false));
        let left_instance_type = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_instance_type_field(left_map);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_equal(
                            ConstOrV::from_v(left_instance_type),
                            <ConstOrV<Word32, u32>>::new(instance_types::ODDBALL_TYPE as u32),
                        ),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, False>(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .heap_constant::<False, Handle_2<False>>(self.factory.false_value()),
                )),
            );
        let right_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_map_field(V::from_v_heap_object(right), SharedFlag::new(false));
        let right_instance_type =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .load_instance_type_field(right_map);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_equal(
                            ConstOrV::from_v(right_instance_type),
                            <ConstOrV<Word32, u32>>::new(instance_types::ODDBALL_TYPE as u32),
                        ),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, False>(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .heap_constant::<False, Handle_2<False>>(self.factory.false_value()),
                )),
            );
        self.generate_string_equal_builtin_call(V::cast(left), V::cast(right), done);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn try_generate_short_constant_string_equal(
        &self,
        mut left: V<String>,
        mut right: V<String>,
        done: Ptr<Label<LabelBase<false, Boolean>>>,
    ) {
        let max_inline_length = V8_FLAGS.turboshaft_max_inline_string_equal_length.to_value();
        if max_inline_length == 0 {
            return;
        }
        let left_cst = self.asm().get(left.base).try_cast_op_mask_t::<ConstantOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 34359738451>::VALUE }>();
        let right_cst = self.asm().get(right.base).try_cast_op_mask_t::<ConstantOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 34359738451>::VALUE }>();
        if !left_cst.is_null() == !right_cst.is_null() {
            return;
        }
        let cst: Ptr<ConstantOp> = if !left_cst.is_null() { left_cst } else { right_cst };
        let other = *if !left_cst.is_null() { right.p() } else { left.p() };
        rt::object!(unpark = UnparkedScopeIfNeeded::construct(self.broker, true));
        let ref_ = make_ref_handle_heap_object(self.broker, cst.handle());
        // Only InternalizedStrings are safe to read on a background thread:
        // non-internalized strings can be converted in-place to ThinStrings or
        // externalized on the main thread without holding
        // internalized_string_access.
        if !ref_.is_internalized_string() {
            return;
        }
        let str_ = ref_.as_string();
        if !str_.is_one_byte_representation() {
            return;
        }
        let length = str_.length();
        if length == 0 || length > max_inline_length {
            return;
        }
        // If {other} is not a SeqOneByteString, fall through to the StringEqual
        // builtin call in the caller.
        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    self.is_seq_one_byte_string_map::<AssemblerMachineLoweringReducer, List1>(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .load_map_field(V::<Object>::from_v_string(other), SharedFlag::new(false)),
                    ),
                    BranchHint::True,
                ),
                state.p(),
            )
        {
            {
                let chunk_size = (SYSTEM_POINTER_SIZE as u32).min(bit_floor(length));
                let mem_rep: MemoryRepresentation = match chunk_size {
                    1 => MemoryRepresentation::uint8(),
                    2 => MemoryRepresentation::uint16(),
                    4 => MemoryRepresentation::uint32(),
                    8 => MemoryRepresentation::uint64(),
                    _ => unreachable!(),
                };
                let word_rep = WordRepresentation::with_rep(mem_rep.to_register_representation());
                let header_size: i32 = 12;
                let no_gc = DisallowGarbageCollection::new();
                rt::object!(
                    access_guard = SharedStringAccessGuardIfNeeded::construct_with_str(
                        str_.object().deref(),
                        self.broker.local_isolate()
                    )
                );
                let chars: Vector<u8> = {
                    rt::local!(FlatContent, mut t = str_.object().get_flat_content_with_access_guard(no_gc.p(), access_guard));
                    t.to_one_byte_vector()
                };
                let mem_rep = mem_rep.p();
                let load_chunk = move |offset: u32| {
                    V::<Word>::from_op_index(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load(
                            other.base,
                            LoadOpKind::tagged_base(),
                            *mem_rep,
                            header_size.wrapping_add(offset as i32),
                        ),
                    )
                };
                let expected_chunk = move |offset: u32| -> V<Word> {
                    let val: usize = match chunk_size {
                        1 => *chars.index(offset as usize) as usize,
                        2 => read_unaligned_value_str::<u16>(chars.index(offset as usize)) as usize,
                        4 => read_unaligned_value_str::<u32>(chars.index(offset as usize)) as usize,
                        8 => read_unaligned_value_str::<usize>(chars.index(offset as usize)),
                        _ => unreachable!(),
                    };
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word_constant(val, word_rep)
                };
                let difference = move |offset: u32| {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word_bitwise_xor(load_chunk(offset), expected_chunk(offset), word_rep)
                };
                let is_equal: V<Word32> = if length == chunk_size {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).equal(
                        V::from_v(load_chunk(0)),
                        V::from_v(expected_chunk(0)),
                        word_rep.base,
                    )
                } else {
                    // The final load overlaps the previous one when length is not a
                    // multiple of chunk_size.
                    let mut diff: V<Word> = difference(0);
                    let mut offset = chunk_size;
                    while offset.wrapping_add(chunk_size) < length {
                        diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word_bitwise_or(diff, difference(offset), word_rep);
                        offset = offset.wrapping_add(chunk_size);
                    }
                    diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word_bitwise_or(diff, difference(length.wrapping_sub(chunk_size)), word_rep);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).equal(
                        V::from_v(diff),
                        V::from_v(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word_constant(0, word_rep),
                        ),
                        word_rep.base,
                    )
                };
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_if(ConditionWithHint::new(is_equal, BranchHint::None), state.p())
                {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_goto(
                            done,
                            Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, True>(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .heap_constant::<True, Handle_2<True>>(self.factory.true_value()),
                            )),
                        );
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_else(state.p())
                {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_goto(
                            done,
                            Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, False>(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .heap_constant::<False, Handle_2<False>>(self.factory.false_value()),
                            )),
                        );
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_if(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_end_if(state.p());
    }

    #[inline]
    pub unsafe fn generate_string_equal_builtin_call(
        &self,
        left: V<String>,
        right: V<String>,
        done: Ptr<Label<LabelBase<false, Boolean>>>,
    ) {
        let left_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<Word32>(V::from_v_string(left), Ptr::to(&mut AccessBuilder::for_string_length()));
        let right_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<Word32>(V::from_v_string(right), Ptr::to(&mut AccessBuilder::for_string_length()));
        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_equal(
                            <ConstOrV<Word32, u32>>::from_v(left_length),
                            <ConstOrV<Word32, u32>>::from_v(right_length),
                        ),
                    BranchHint::None,
                ),
                state.p(),
            )
        {
            self.try_generate_short_constant_string_equal(left, right, done);
            goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<BuiltinStringEqual, StringEqualArguments, Boolean, { BuiltinStringEqual::FUNCTION }, { BuiltinStringEqual::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut StringEqualArguments { left, right, length: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_int_ptr(<ConstOrV<Word32, u32>>::from_v(left_length)) })), AssemblerOpInterfaceMachineLoweringReducer);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_else(state.p())
        {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_goto(
                    done,
                    Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, False>(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .heap_constant::<False, Handle_2<False>>(self.factory.false_value()),
                    )),
                );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_end_if(state.p());
    }

    /// Inlines the ASCII fast path of String.prototype.localeCompare:
    ///   1. Bail unless both inputs are SeqOneByteString.
    ///   2. Pointer-eq receiver/arg -> 0 (after the type guards, so
    ///      localeCompare.call(null, null) still throws type_error).
    ///   3. Byte-equality prefix loop, restricted to ASCII (<128); min length
    ///      capped at Intl::INLINE_LOCALE_COMPARE_MAX_MIN_LENGTH.
    ///   4. At first differing byte: lookup L1 collation weight; bail if
    ///      either weight is 0 or weights tie; else return sign(left - right).
    ///   5. Equal prefix with equal lengths -> 0; with unequal lengths -> bail.
    #[inline]
    pub unsafe fn reduce_string_locale_compare_intl(
        &self,
        locale_compare_fn: V<JSFunction>,
        receiver: V<Object>,
        compare_str: V<Object>,
        locales: V<Union<String, Undefined>>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Smi> {
        // A constant operand whose map is outside the SeqOneByteString map set can
        // never reach the fast path: no string transition enters that set, so the
        // check below is statically false and the whole inline is dead.
        let can_be_seq_one_byte = move |value: V<Object>| -> bool {
            let c = self.asm().get(value.base).try_cast_op_mask_t::<ConstantOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 34359738451>::VALUE }>();
            if c.is_null() {
                return true;
            }
            rt::object!(scope = UnparkedScopeIfNeeded::construct(self.broker, true));
            let map = make_ref_handle_heap_object(self.broker, c.handle()).map_direct_read(self.broker);
            !map.has_value() || Ptr::to(&mut map.arrow()).arrow().is_seq_one_byte_string_map()
        };
        let always_bail = !can_be_seq_one_byte(receiver) || !can_be_seq_one_byte(compare_str);
        rt::object!(
            done = Label::<LabelBase<false, Smi>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            bailout = Label::<LabelBase_2<false>>::construct_stack_bottom(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            weight_compare = Label::<LabelBaseWord32>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let emit_bailout = move || {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin_lazy_frame_state_context::<StringFastLocaleCompare, _, Smi, { StringFastLocaleCompare::FUNCTION }, { StringFastLocaleCompare::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut StringFastLocaleCompareArguments { locale_compare_fn, left: receiver, right: compare_str, locales }), lazy_deopt_on_throw)
        };
        if always_bail {
            return emit_bailout();
        }
        // Both inputs must be SeqOneByteString. This has to be re-checked at
        // runtime even for constants: a string can be thinned, externalized,
        // internalized or shared in place after this code is compiled, and the
        // first two shrink the object while String::length keeps its old value.
        let check_seq_1byte = move |value: V<Object>| {
            goto_if!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .object_is_smi_2(value),
                    BranchHint::None
                ),
                bailout,
                AssemblerOpInterfaceMachineLoweringReducer
            );
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    self.is_seq_one_byte_string_map::<AssemblerMachineLoweringReducer, List1>(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .load_map_field(value, SharedFlag::new(false))
                    ),
                    BranchHint::None
                ),
                bailout,
                AssemblerOpInterfaceMachineLoweringReducer
            );
        };
        check_seq_1byte(receiver);
        check_seq_1byte(compare_str);
        // Pointer-eq receiver/arg -> 0. Done after the type guards so a
        // non-string receiver passed via .call falls through to the bailout
        // (which lets the builtin invoke the original localeCompare and surface
        // the right type_error).
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .tagged_equal(V::from_v_object(receiver), V::from_v_object(compare_str)),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleSmiConstOrV::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .smi_constant(Smi::from_int(0)),
                )),
            );
        let left = V::<String>::cast(receiver);
        let right = V::<String>::cast(compare_str);
        let left_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<Word32>(V::from_v_string(left), Ptr::to(&mut AccessBuilder::for_string_length()));
        let right_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<Word32>(V::from_v_string(right), Ptr::to(&mut AccessBuilder::for_string_length()));
        // The prefix loop runs to min(left_length, right_length). It still has
        // value for unequal-length strings: when a byte in the common prefix
        // differs we return via L1 weights without a stub call.
        let min_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .word32_select_2(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .int32_less_than(ConstOrV::from_v(right_length), ConstOrV::from_v(left_length)),
                ),
                ConstOrV::from_v(right_length),
                ConstOrV::from_v(left_length),
            );
        // Cap the inlined prefix to bound the cost of fast-path-then-bail (the
        // builtin restarts from index 0).
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).int32_less_than(
                    <ConstOrV<Word32, u32>>::new(Intl::INLINE_LOCALE_COMPARE_MAX_MIN_LENGTH as u32),
                    ConstOrV::from_v(min_length)
                ),
                BranchHint::None
            ),
            bailout,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        let mut min_length_ptr = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .change_int32_to_int_ptr(ConstOrV::from_v(min_length));
        {
            rt::object!(ScopedVar<Word64, AssemblerMachineLoweringReducer>, i = ScopedVar::<Word64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.p(), ConstOrV::<Word64, usize, optional_2<usize>>::new(0)));
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_3<V<Word32>>);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_while(parts, {
                        t.p().construct(ReduceStringLocaleCompareIntlClosure::<
                            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                            AssemblerMachineLoweringReducer,
                        > {
                            this_: self.p(),
                            i,
                            min_length_ptr: min_length_ptr.p(),
                        });
                        t.live()
                    });
            }
            let _parts = rt::guard(parts);
            let run_loop_3281 = parts.__base.__value.p();
            let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
            let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
            if *run_loop_3281 {
                let lc = self.load_from_seq_one_byte_string::<AssemblerMachineLoweringReducer, List1>(V::from_v_string(left), i.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>());
                let rc = self.load_from_seq_one_byte_string::<AssemblerMachineLoweringReducer, List1>(V::from_v_string(right), i.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>());
                // If bytes differ, lookup L1 weights.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_goto_if_not_word32(
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_equal(ConstOrV::from_v(lc), ConstOrV::from_v(rc)),
                            BranchHint::None,
                        ),
                        weight_compare,
                        Ptr::to(&mut TupleWord32ConstOrV::new(lc, rc)),
                    );
                // Bytes equal but >=128: contraction with the next char is possible,
                // so bail. Sound because COLLATION_WEIGHTS_L1[i] == 0 for i >= 128
                // (see static_assert in src/objects/intl-objects.cc).
                goto_if!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than(<ConstOrV<Word32, u32>>::new(127), ConstOrV::from_v(lc)),
                        BranchHint::None
                    ),
                    bailout,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                i.assign::<ConstOrV<Word64, usize, optional_2<usize>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(i.to_const_or_v::<usize, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(), ConstOrV::<Word64, usize, optional_2<usize>>::new(1))));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
            }
        }
        // Equal prefix. Equal lengths -> 0; else bail so the builtin can check
        // ignorable trailing chars (combining marks etc).
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_equal(ConstOrV::from_v(left_length), ConstOrV::from_v(right_length)),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleSmiConstOrV::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .smi_constant(Smi::from_int(0)),
                )),
            );
        goto_3!(self, bailout, AssemblerOpInterfaceMachineLoweringReducer);
        let (_, lc, rc) = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_word32(weight_compare, SourceLocation::current_if_debug())
            .parts();
        let l1_base = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .external_constant(ExternalReference::intl_ascii_collation_weights_l1()),
        );
        let lw = V::<Word32>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .load_optional_op_index(
                    l1_base.base,
                    OptionalOpIndex::from_op_index(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .change_int32_to_int_ptr(ConstOrV::from_v(lc))
                            .base,
                    ),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::uint8(),
                    0,
                    0,
                ),
        );
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word32_equal(ConstOrV::from_v(lw), <ConstOrV<Word32, u32>>::new(0)),
                BranchHint::None
            ),
            bailout,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        let rw = V::<Word32>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .load_optional_op_index(
                    l1_base.base,
                    OptionalOpIndex::from_op_index(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .change_int32_to_int_ptr(ConstOrV::from_v(rc))
                            .base,
                    ),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::uint8(),
                    0,
                    0,
                ),
        );
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word32_equal(ConstOrV::from_v(rw), <ConstOrV<Word32, u32>>::new(0)),
                BranchHint::None
            ),
            bailout,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        // In case of L1 tie (e.g. 'a' vs 'A'): bail so the builtin breaks
        // the tie via L3.
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word32_equal(ConstOrV::from_v(lw), ConstOrV::from_v(rw)),
                BranchHint::None
            ),
            bailout,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        let sign = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .word32_select_2(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .uint32_less_than(ConstOrV::from_v(lw), ConstOrV::from_v(rw)),
                ),
                <ConstOrV<Word32, u32>>::new(u32::MAX),
                <ConstOrV<Word32, u32>>::new(1),
            );
        goto_5!(
            self,
            done,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tag_smi(<ConstOrV<
                Word32,
                u32,
            >>::from_v(
                sign
            )),
            AssemblerOpInterfaceMachineLoweringReducer
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_label(bailout, SourceLocation::current_if_debug())
            .parts();
        goto_5!(self, done, emit_bailout(), AssemblerOpInterfaceMachineLoweringReducer);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_arguments_length(&self, kind: ArgumentsLengthOpKind, formal_parameter_count: i32) -> V<Smi> {
        let count = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_off_heap_i32(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .frame_pointer()
                    .base,
                StandardFrameConstants::ARG_C_OFFSET,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let arguments_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .word_ptr_sub(
                ConstOrV::from_v(count),
                ConstOrV::<Word64, usize, optional_2<usize>>::new(kJSArgcReceiverSlots as usize),
            );
        if matches!(kind, ArgumentsLengthOpKind::Arguments) {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tag_smi(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .truncate_word_ptr_to_word32(ConstOrV::from_v(arguments_length)),
                ),
            )
        } else {
            // DCHECK_EQ(kind, ArgumentsLengthOp::Kind::Rest);
            let rest_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .word_ptr_sub(
                    ConstOrV::from_v(arguments_length),
                    ConstOrV::<Word64, usize, optional_2<usize>>::new(formal_parameter_count as usize),
                );
            rt::object!(
                done = Label::<LabelBase<false, Word64>>::construct(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_if(
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .int_ptr_less_than(
                                    ConstOrV::<Word64, usize, optional_2<usize>>::from_v(rest_length),
                                    ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                                ),
                            BranchHint::None,
                        ),
                        state.p(),
                    )
                {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_goto(done, Ptr::to(&mut TupleWord64::from_i32(0)));
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_else(state.p())
                {
                    goto_2!(self, done, rest_length, AssemblerOpInterfaceMachineLoweringReducer);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_if(state.p());
            }
            let value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                .parts()
                .1;
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tag_smi(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .truncate_word_ptr_to_word32(ConstOrV::from_v(value)),
                ),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_new_arguments_elements(
        &self,
        arguments_count: V<Smi>,
        type_: CreateArgumentsType,
        formal_parameter_count: i32,
    ) -> V<Object> {
        let frame =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).frame_pointer();
        let p_count = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .int_ptr_constant(formal_parameter_count as isize);
        match type_ {
            CreateArgumentsType::MappedArguments => V::<Object>::from_v_fixed_array(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<NewArgumentsElements<{ builtin::NewSloppyArgumentsElements }>, _, FixedArray, { NewArgumentsElements::<{ builtin::NewSloppyArgumentsElements }>::FUNCTION_NEW_SLOPPY_ARGUMENTS_ELEMENTS }, { NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut NewArgumentsElementsArguments::<{ builtin::NewSloppyArgumentsElements }> { frame, formal_parameter_count: p_count, arguments_count }))),
            CreateArgumentsType::UnmappedArguments => V::<Object>::from_v_fixed_array(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<NewArgumentsElements<{ builtin::NewStrictArgumentsElements }>, _, FixedArray, { NewArgumentsElements::<{ builtin::NewStrictArgumentsElements }>::FUNCTION_NEW_STRICT_ARGUMENTS_ELEMENTS }, { NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut NewArgumentsElementsArguments::<{ builtin::NewStrictArgumentsElements }> { frame, formal_parameter_count: p_count, arguments_count }))),
            CreateArgumentsType::RestParameter => V::<Object>::from_v_fixed_array(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<NewArgumentsElements<{ builtin::NewRestArgumentsElements }>, _, FixedArray, { NewArgumentsElements::<{ builtin::NewRestArgumentsElements }>::FUNCTION_NEW_REST_ARGUMENTS_ELEMENTS }, { NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut NewArgumentsElementsArguments::<{ builtin::NewRestArgumentsElements }> { frame, formal_parameter_count: p_count, arguments_count }))),
        }
    }

    #[inline]
    pub unsafe fn reduce_load_typed_element(
        &self,
        buffer: OpIndex,
        base: V<Object>,
        external: V<Word64>,
        index: V<Word64>,
        array_type: ExternalArrayType,
    ) -> V<Any> {
        let data_ptr = self.build_typed_array_data_pointer::<AssemblerMachineLoweringReducer, List1>(base, external);
        // Perform the actual typed element access.
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_array_buffer_element(
                data_ptr,
                Ptr::to(&mut AccessBuilder::for_typed_array_element(array_type, true)),
                index,
            );
        // We need to keep the {buffer} alive so that the GC will not release the
        // ArrayBuffer (if there's any) as long as we are still operating on it.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .retain(V::from_op_index(buffer));
        result
    }

    #[inline]
    pub unsafe fn reduce_load_stack_argument(&self, base: V<Word64>, index: V<Word64>) -> V<Object> {
        let offset = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP - SYSTEM_POINTER_SIZE;
        V::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .load_optional_op_index(
                    base.base,
                    OptionalOpIndex::from_op_index(index.base),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::any_tagged(),
                    offset,
                    SYSTEM_POINTER_SIZE_LOG2 as u8,
                ),
        )
    }

    #[inline]
    pub unsafe fn reduce_store_typed_element(
        &self,
        buffer: OpIndex,
        base: V<Object>,
        external: V<Word64>,
        index: V<Word64>,
        value: V<Any>,
        array_type: ExternalArrayType,
    ) -> V<None_> {
        let data_ptr = self.build_typed_array_data_pointer::<AssemblerMachineLoweringReducer, List1>(base, external);
        // Perform the actual typed element access.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .store_array_buffer_element(
                data_ptr,
                Ptr::to(&mut AccessBuilder::for_typed_array_element(array_type, true)),
                index,
                value,
            );
        // We need to keep the {buffer} alive so that the GC will not release the
        // ArrayBuffer (if there's any) as long as we are still operating on it.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .retain(V::from_op_index(buffer));
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_transition_and_store_array_element(
        &self,
        array: V<JSArray>,
        index: V<Word64>,
        value: OpIndex,
        kind: TransitionAndStoreArrayElementOpKind,
        fast_map: MaybeHandle<Map>,
        double_map: MaybeHandle<Map>,
    ) -> V<None_> {
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_map_field(V::from_v_js_array(array), SharedFlag::new(false));
        let bitfield2 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<Word32>(V::from_v_map(map), Ptr::to(&mut AccessBuilder::for_map_bit_field2()));
        let elements_kind = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .word32_shift_right_logical(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_bitwise_and(
                            ConstOrV::from_v(bitfield2),
                            <ConstOrV<Word32, u32>>::new(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32),
                        ),
                ),
                <ConstOrV<Word32, u32>>::new(BIT_FIELD_SHIFT_2 as u32),
            );
        match kind {
            TransitionAndStoreArrayElementOpKind::Element => {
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
                rt::object!(
                    do_store = Label::<LabelBase<false, Word32>>::construct(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // We can store a smi anywhere.
                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(V::from_op_index(value)), BranchHint::None), do_store, elements_kind, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                // {value} is a HeapObject.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if_not(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .int32_less_than(
                                        <ConstOrV<Word32, u32>>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32),
                                        <ConstOrV<Word32, u32>>::from_v(elements_kind),
                                    ),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_DOUBLE_ELEMENTS
                            // or to HOLEY_ELEMENTS.
                            let value_map =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .load_map_field(V::from_op_index(value), SharedFlag::new(false));
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .tagged_equal(
                                            V::<MaybeObject>::from_v_map(value_map),
                                            V::<MaybeObject>::from_v_map(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .heap_constant::<Map, Handle_2<Map>>(self.factory.heap_number_map()),
                                            ),
                                        ),
                                        BranchHint::None,
                                    ),
                                    state.p(),
                                )
                            {
                                // {value} is a HeapNumber.
                                self.transition_elements_to::<AssemblerMachineLoweringReducer, List1, _>(
                                    array,
                                    ElementsKind::HOLEY_SMI_ELEMENTS,
                                    ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                    double_map.to_handle_checked(),
                                );
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_goto(
                                        do_store,
                                        Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(
                                            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                        )),
                                    );
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                self.transition_elements_to::<AssemblerMachineLoweringReducer, List1, _>(
                                    array,
                                    ElementsKind::HOLEY_SMI_ELEMENTS,
                                    ElementsKind::HOLEY_ELEMENTS,
                                    fast_map.to_handle_checked(),
                                );
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_goto(
                                        do_store,
                                        Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(
                                            ElementsKind::HOLEY_ELEMENTS,
                                        )),
                                    );
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                goto_if_not_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).int32_less_than(<ConstOrV<Word32, u32>>::new(ElementsKind::HOLEY_ELEMENTS as u32), <ConstOrV<Word32, u32>>::from_v(elements_kind)), BranchHint::True), do_store, elements_kind, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                // We have double elements kind. Only a HeapNumber can be stored
                // without effecting a transition.
                let value_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(V::from_op_index(value), SharedFlag::new(false));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if_not(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tagged_equal(
                                        V::<MaybeObject>::from_v_map(value_map),
                                        V::<MaybeObject>::from_v_map(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .heap_constant::<Map, Handle_2<Map>>(self.factory.heap_number_map()),
                                        ),
                                    ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        self.transition_elements_to::<AssemblerMachineLoweringReducer, List1, _>(
                            array,
                            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                            ElementsKind::HOLEY_ELEMENTS,
                            fast_map.to_handle_checked(),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_goto(
                                do_store,
                                Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(
                                    ElementsKind::HOLEY_ELEMENTS,
                                )),
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                goto!(self, do_store, elements_kind, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                let store_kind = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind(do_store, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                let elements = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_field::<Object>(
                    V::from_v_js_array(array),
                    Ptr::to(&mut AccessBuilder::for_js_object_elements()),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_if(
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .int32_less_than(
                                    <ConstOrV<Word32, u32>>::new(ElementsKind::HOLEY_ELEMENTS as u32),
                                    <ConstOrV<Word32, u32>>::from_v(store_kind),
                                ),
                            BranchHint::None,
                        ),
                        state.p(),
                    )
                {
                    {
                        // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .object_is_smi_2(V::<Object>::from_op_index(value)),
                                    BranchHint::None,
                                ),
                                state.p(),
                            )
                        {
                            let float_value =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .change_int32_to_float64(ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .untag_smi_smi(V::from_op_index(value)),
                                    ));
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .store_non_array_buffer_element(
                                    elements,
                                    Ptr::to(&mut AccessBuilder::for_fixed_double_array_element()),
                                    index,
                                    V::from_v_float64(float_value),
                                    false,
                                );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_bind_else(state.p())
                        {
                            let float_value =
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .load_heap_number_value(V::cast_op_index(value));
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .store_non_array_buffer_element(
                                    elements,
                                    Ptr::to(&mut AccessBuilder::for_fixed_double_array_element()),
                                    index,
                                    V::from_v_float64(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_silence_nan(ConstOrV::from_v(float_value)),
                                    ),
                                    false,
                                );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_else(state.p())
                {
                    // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .store_non_array_buffer_element(
                            elements,
                            Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(
                                ElementsKind::HOLEY_ELEMENTS,
                            )),
                            index,
                            V::from_op_index(value),
                            false,
                        );
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_if(state.p());
            }
            TransitionAndStoreArrayElementOpKind::NumberElement => {
                rt::object!(
                    done = Label::<LabelBase_2<false>>::construct_stack_bottom(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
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
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if_not(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .int32_less_than(
                                        <ConstOrV<Word32, u32>>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32),
                                        <ConstOrV<Word32, u32>>::from_v(elements_kind),
                                    ),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        // Transition {array} from HOLEY_SMI_ELEMENTS to
                        // HOLEY_DOUBLE_ELEMENTS.
                        self.transition_elements_to::<AssemblerMachineLoweringReducer, List1, _>(
                            array,
                            ElementsKind::HOLEY_SMI_ELEMENTS,
                            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                            double_map.to_handle_checked(),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        {
                            // We expect that our input array started at HOLEY_SMI_ELEMENTS, and
                            // climbs the lattice up to HOLEY_DOUBLE_ELEMENTS. However, loop
                            // peeling can break this assumption, because in the peeled iteration,
                            // the array might have transitioned to HOLEY_ELEMENTS kind, so we
                            // handle this as well.
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if_not(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .word32_equal(
                                            <ConstOrV<Word32, u32>>::from_v(elements_kind),
                                            <ConstOrV<Word32, u32>>::new(ElementsKind::HOLEY_DOUBLE_ELEMENTS as u32),
                                        ),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                )
                            {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_bind_if(
                                        ConditionWithHint::new(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .word32_equal(
                                                <ConstOrV<Word32, u32>>::from_v(elements_kind),
                                                <ConstOrV<Word32, u32>>::new(ElementsKind::HOLEY_ELEMENTS as u32),
                                            ),
                                            BranchHint::None,
                                        ),
                                        state.p(),
                                    ) {
                                        let elements = rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .load_field::<Object>(
                                            V::from_v_js_array(array),
                                            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
                                        );
                                        // Our ElementsKind is HOLEY_ELEMENTS.
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .store_non_array_buffer_element(
                                            elements,
                                            Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(
                                                ElementsKind::HOLEY_ELEMENTS,
                                            )),
                                            index,
                                            V::from_v_heap_number(
                                                self.allocate_heap_number::<AssemblerMachineLoweringReducer, List1>(
                                                    V::from_op_index(value),
                                                ),
                                            ),
                                            false,
                                        );
                                        goto_3!(self, done, AssemblerOpInterfaceMachineLoweringReducer);
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_end_if(state.p());
                                }
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .unreachable();
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let elements = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_field::<Object>(
                    V::from_v_js_array(array),
                    Ptr::to(&mut AccessBuilder::for_js_object_elements()),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .store_non_array_buffer_element(
                        elements,
                        Ptr::to(&mut AccessBuilder::for_fixed_double_array_element()),
                        index,
                        V::from_v_float64(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .float64_silence_nan(ConstOrV::from_op_index(value)),
                        ),
                        false,
                    );
                goto_3!(self, done, AssemblerOpInterfaceMachineLoweringReducer);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_label(done, SourceLocation::current_if_debug())
                    .parts();
            }
            TransitionAndStoreArrayElementOpKind::OddballElement
            | TransitionAndStoreArrayElementOpKind::NonNumberElement => {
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
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_if_not(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .int32_less_than(
                                        <ConstOrV<Word32, u32>>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32),
                                        <ConstOrV<Word32, u32>>::from_v(elements_kind),
                                    ),
                                BranchHint::True,
                            ),
                            state.p(),
                        )
                    {
                        // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_ELEMENTS.
                        self.transition_elements_to::<AssemblerMachineLoweringReducer, List1, _>(
                            array,
                            ElementsKind::HOLEY_SMI_ELEMENTS,
                            ElementsKind::HOLEY_ELEMENTS,
                            fast_map.to_handle_checked(),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .int32_less_than(
                                            <ConstOrV<Word32, u32>>::new(ElementsKind::HOLEY_ELEMENTS as u32),
                                            <ConstOrV<Word32, u32>>::from_v(elements_kind),
                                        ),
                                        BranchHint::False,
                                    ),
                                    state.p(),
                                )
                            {
                                self.transition_elements_to::<AssemblerMachineLoweringReducer, List1, _>(
                                    array,
                                    ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                    ElementsKind::HOLEY_ELEMENTS,
                                    fast_map.to_handle_checked(),
                                );
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let elements = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_field::<Object>(
                    V::from_v_js_array(array),
                    Ptr::to(&mut AccessBuilder::for_js_object_elements()),
                );
                let mut access = AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS);
                if matches!(kind, TransitionAndStoreArrayElementOpKind::OddballElement) {
                    access.type_ = Type::boolean_or_null_or_undefined();
                    access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .store_non_array_buffer_element(elements, access.p(), index, V::from_op_index(value), false);
            }
            TransitionAndStoreArrayElementOpKind::SignedSmallElement => {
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
                let elements = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_field::<Object>(
                    V::from_v_js_array(array),
                    Ptr::to(&mut AccessBuilder::for_js_object_elements()),
                );
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_if(
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .int32_less_than(
                                    <ConstOrV<Word32, u32>>::new(ElementsKind::HOLEY_ELEMENTS as u32),
                                    <ConstOrV<Word32, u32>>::from_v(elements_kind),
                                ),
                            BranchHint::None,
                        ),
                        state.p(),
                    )
                {
                    // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                    let f64_ = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .change_int32_to_float64(ConstOrV::from_op_index(value));
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .store_non_array_buffer_element(
                            elements,
                            Ptr::to(&mut AccessBuilder::for_fixed_double_array_element()),
                            index,
                            V::from_v_float64(f64_),
                            false,
                        );
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_else(state.p())
                {
                    // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                    // In this case, we know our value is a signed small, and we can
                    // optimize the ElementAccess information.
                    let mut access = AccessBuilder::for_fixed_array_element();
                    access.type_ = Type::signed_small();
                    access.machine_type = MachineType::TaggedSigned();
                    access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .store_non_array_buffer_element(
                            elements,
                            access.p(),
                            index,
                            V::from_v_smi(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .tag_smi(ConstOrV::from_op_index(value)),
                            ),
                            false,
                        );
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_if(state.p());
            }
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_compare_maps(
        &self,
        heap_object: V<HeapObject>,
        mut map: OptionalV<Map>,
        maps: Ptr<ZoneCompactSet<MapRef>>,
    ) -> V<Word32> {
        if !map.has_value() {
            map = OptionalV::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(V::from_v_heap_object(heap_object), SharedFlag::new(false)),
            );
        }
        self.compare_map_against_multiple_maps::<AssemblerMachineLoweringReducer, List1>(map.value(), maps)
    }

    #[inline]
    pub unsafe fn reduce_check_maps(
        &self,
        heap_object: V<HeapObject>,
        frame_state: V<EagerFrameState>,
        map: OptionalV<Map>,
        maps: Ptr<ZoneCompactSet<MapRef>>,
        flags: CheckMapsFlags,
        feedback: Ptr<FeedbackSource>,
    ) -> V<None_> {
        if maps.is_empty() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .deoptimize_deoptimize_reason(frame_state, DeoptimizeReason::WrongMap, feedback);
            return V::new();
        }
        let mut heap_object_map: V<Map> = if map.has_value() {
            map.value()
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .load_map_field(V::from_v_heap_object(heap_object), SharedFlag::new(false))
        };
        if bitand_4(flags, CheckMapsFlag::TryMigrateInstance).to_mask_type() != 0 {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        self.compare_map_against_multiple_maps::<AssemblerMachineLoweringReducer, List1>(
                            heap_object_map,
                            maps,
                        ),
                        BranchHint::True,
                    ),
                    state.p(),
                )
            {
                // Reloading the map slightly reduces register pressure, and we are on a
                // slow path here anyway.
                self.migrate_instance_or_deopt::<AssemblerMachineLoweringReducer, List1, _>(
                    heap_object,
                    heap_object_map,
                    frame_state,
                    feedback,
                );
                heap_object_map =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_map_field(V::from_v_heap_object(heap_object), SharedFlag::new(false));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .compare_maps(heap_object, OptionalV::from_v(heap_object_map), *maps),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        } else if bitand_4(flags, CheckMapsFlag::TryMigrateInstanceAndDeopt).to_mask_type() != 0 {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        self.compare_map_against_multiple_maps::<AssemblerMachineLoweringReducer, List1>(
                            heap_object_map,
                            maps,
                        ),
                        BranchHint::True,
                    ),
                    state.p(),
                )
            {
                self.try_migrate_instance_and_mark_map_as_migration_target::<AssemblerMachineLoweringReducer, List1, _>(heap_object, heap_object_map, frame_state, feedback);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_deoptimize_reason(frame_state, DeoptimizeReason::WrongMap, feedback);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .deoptimize_if_not_deoptimize_reason(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .compare_maps(heap_object, OptionalV::from_v(heap_object_map), *maps),
                    frame_state,
                    DeoptimizeReason::WrongMap,
                    feedback,
                );
        }
        // Inserting a AssumeMap so that subsequent optimizations know the map of
        // this object.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .assume_map(heap_object, *maps);
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_check_homomorphic(
        &self,
        heap_object: V<Object>,
        frame_state: V<EagerFrameState>,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler_value: i32,
        check_heap_object: bool,
        feedback: Ptr<FeedbackSource>,
    ) -> V<None_> {
        rt::object!(
            done = Label::<LabelBase<false, Map>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if check_heap_object {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .is_smi(heap_object),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                goto!(
                    self,
                    done,
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_map_field(heap_object, SharedFlag::new(false)),
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                goto!(
                    self,
                    done,
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .heap_constant::<Map, Handle_2<Map>>(self.factory.heap_number_map()),
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        } else {
            // TODO(leszeks): Assert that the object is not a Smi.
            goto!(
                self,
                done,
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_map_field(heap_object, SharedFlag::new(false)),
                AssemblerOpInterfaceMachineLoweringReducer
            );
        }
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        let handler = handler_value;
        let descriptor_index = BitField::<u32, 19, 11, u32>::decode::<
            { BitField::<u32, 19, 11, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_19 },
        >(handler as u32) as i32;
        let map_word = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .bitcast_tagged_to_word_ptr(V::from_v_map(map));
        let cache_index = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .word_ptr_bitwise_and(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word_ptr_shift_right_logical(
                            ConstOrV::from_v(map_word),
                            <ConstOrV<Word32, u32>>::new(TAGGED_SIZE_LOG2 as u32),
                        ),
                ),
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word_ptr_constant(V8_FLAGS.homomorphic_ic_count.to_value().wrapping_sub(1) as usize),
                ),
            );
        let array = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .heap_constant_heap_object(HeapObjectRef::object(&homomorphic_array));
        let weak_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .word_ptr_bitwise_or(
                ConstOrV::from_v(map_word),
                ConstOrV::<Word64, usize, optional_2<usize>>::new(WEAK_HEAP_OBJECT_MASK),
            );
        let array_entry = V::<Object>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .load_optional_op_index(
                    array.base,
                    OptionalOpIndex::from_op_index(cache_index.base),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
                    TAGGED_SIZE_LOG2 as u8,
                ),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word_ptr_equal(
                                ConstOrV::<Word64, usize, optional_2<usize>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .bitcast_tagged_to_word_ptr(array_entry),
                                ),
                                ConstOrV::<Word64, usize, optional_2<usize>>::from_v(weak_map),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                // 0. Special receivers must deopt. Access checks and named interceptors
                // imply special receiver.
                let instance_type =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_instance_type_field(map);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than_or_equal(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(instance_types::LAST_SPECIAL_RECEIVER_TYPE as u32),
                            ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                // 1. Check descriptor count.
                let bitfield3 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<Word32>(V::from_v_map(map), Ptr::to(&mut AccessBuilder::for_map_bit_field3()));
                let nof_desc = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .word32_bitwise_and(
                        ConstOrV::from_v(bitfield3),
                        <ConstOrV<Word32, u32>>::new(<BitField<i32, 10, 10>>::MASK_I32),
                    );
                let encoded_descriptor_index = <BitField<i32, 10, 10>>::encode::<
                    { <BitField<i32, 10, 10>>::MAX },
                    { BIT_FIELD_SHIFT_10 },
                >(descriptor_index);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .uint32_less_than_or_equal(
                                ConstOrV::from_v(nof_desc),
                                <ConstOrV<Word32, u32>>::new(encoded_descriptor_index),
                            ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                // 2. Load descriptor array.
                let descriptors =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<DescriptorArray>(
                        V::from_v_map(map),
                        Ptr::to(&mut AccessBuilder::for_map_descriptors()),
                    );
                // 3. Check key.
                let key_offset =
                    DescriptorArray::offset_of_descriptor_at(descriptor_index) + DescriptorArray::ENTRY_KEY_OFFSET;
                let key = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .load_tagged_field::<Object>(V::<Object>::from_v_descriptor_array(descriptors), key_offset);
                let name_node = V::<Object>::from_v_name(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .heap_constant(name.object()),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(V::from_v_object(key), V::from_v_object(name_node)),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                // 4. Check details.
                let details_offset = DescriptorArray::offset_of_descriptor_at(descriptor_index)
                    .wrapping_add(DescriptorArray::ENTRY_DETAILS_OFFSET);
                let details_smi = V::<Smi>::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load(
                        descriptors.base,
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::tagged_signed(),
                        details_offset,
                    ),
                );
                let details = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .untag_smi_smi(details_smi);
                // 4a. Check kind, location, and in-object.
                let storage_offset = BitField::<u32, 6, 11, u32>::decode::<
                    { BitField::<u32, 6, 11, u32>::MASK_U32 },
                    { BIT_FIELD_SHIFT_6 },
                >(handler as u32) as u16;
                let is_inobject =
                    <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(handler as u32);
                let is_double =
                    <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(handler as u32);
                let mut expected_details_mask = <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND
                    | <BitField<PropertyLocation, 5, 1>>::MASK_PROPERTY_LOCATION
                    | <BitField<u16, 19, 11>>::MASK_U16
                    | <BitField<bool, 30, 1>>::MASK_BOOL;
                let mut expected_details = <BitField<PropertyKind, 0, 1>>::encode(PropertyKind::Data)
                    | <BitField<PropertyLocation, 5, 1>>::encode(PropertyLocation::Field)
                    | <BitField<u16, 19, 11>>::encode_u16(storage_offset)
                    | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>(is_inobject);
                if is_double {
                    // 4b. Check Representation is exactly double, if needed.
                    expected_details_mask |= BitField::<u32, 6, 3, u32>::MASK_U32;
                    expected_details |= BitField::<u32, 6, 3, u32>::encode::<
                        { BitField::<u32, 6, 3, u32>::MAX },
                        { BIT_FIELD_SHIFT_6 },
                    >(PropertyDetails::encode_representation(
                        Representation::double(),
                    ) as u32);
                }
                let masked_details =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_bitwise_and(
                            ConstOrV::from_v(details),
                            <ConstOrV<Word32, u32>>::new(expected_details_mask),
                        );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                ConstOrV::from_v(masked_details),
                                <ConstOrV<Word32, u32>>::new(expected_details),
                            ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                if !is_double {
                    // 4b. Check Representation is NOT double. If we wanted a double
                    // representation, we would have checked it already as part of the
                    // expected details check.
                    let repr_mask = BitField::<u32, 6, 3, u32>::MASK_U32;
                    let expected_repr = BitField::<u32, 6, 3, u32>::encode::<
                        { BitField::<u32, 6, 3, u32>::MAX },
                        { BIT_FIELD_SHIFT_6 },
                    >(PropertyDetails::encode_representation(
                        Representation::double(),
                    ) as u32);
                    let masked_repr =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_bitwise_and(ConstOrV::from_v(details), <ConstOrV<Word32, u32>>::new(repr_mask));
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .deoptimize_if_deoptimize_reason(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .word32_equal(
                                    ConstOrV::from_v(masked_repr),
                                    <ConstOrV<Word32, u32>>::new(expected_repr),
                                ),
                            frame_state,
                            DeoptimizeReason::WrongMap,
                            feedback,
                        );
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .store_optional_op_index(
                        array.base,
                        OptionalOpIndex::from_op_index(cache_index.base),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .bitcast_word_ptr_to_tagged::<Object>(ConstOrV::from_v(weak_map))
                            .base,
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::any_tagged(),
                        WriteBarrierKind::FullWriteBarrier,
                        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
                        TAGGED_SIZE_LOG2 as u8,
                        false,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        &self,
        input: V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        'no_change: {
            match kind {
                FloatUnaryOpKind::RoundUp
                | FloatUnaryOpKind::RoundDown
                | FloatUnaryOpKind::RoundTiesEven
                | FloatUnaryOpKind::RoundToZero => {
                    // TODO(14108): Implement for Float32.
                    if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                        break 'no_change;
                    }
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let input_f64 = V::<Float64>::cast(input);
                    if FloatUnaryOp::is_supported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .float64_constant_f64(4503599627370496.0E0);
                    let minus_two_52 =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_constant_f64(-4503599627370496.0E0);
                    if matches!(kind, FloatUnaryOpKind::RoundUp) {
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

                        rt::object!(
                            done = Label::<LabelBase<false, Float64>>::construct(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_less_than(
                                            <ConstOrV<Float64, f64>>::new(0.0),
                                            <ConstOrV<Float64, f64>>::from_v(input_f64),
                                        ),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                )
                            {
                                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than_or_equal(<ConstOrV<Float64, f64>>::from_v(two_52), <ConstOrV<Float64, f64>>::from_v(input_f64)), BranchHint::False), done, input_f64, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                let temp1 = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineLoweringReducer
                                )
                                .float64_sub(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(input_f64)),
                                    ),
                                    ConstOrV::from_v(two_52),
                                );
                                goto_if_not_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than(ConstOrV::from_v(temp1), ConstOrV::from_v(input_f64)), BranchHint::None), done, temp1, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_add(<ConstOrV<Float64, f64>>::from_v(temp1), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_bind_if(
                                        ConditionWithHint::new(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .float64_equal(
                                                <ConstOrV<Float64, f64>>::from_v(input_f64),
                                                <ConstOrV<Float64, f64>>::new(0.0),
                                            ),
                                            BranchHint::False,
                                        ),
                                        state.p(),
                                    ) {
                                        goto!(self, done, input_f64, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_bind_else(state.p())
                                    {
                                        {
                                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                            if rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .control_flow_helper_bind_if(
                                                ConditionWithHint::new(
                                                    rt::base_after!(
                                                        self.asm(),
                                                        AssemblerData,
                                                        AssemblerOpInterfaceMachineLoweringReducer
                                                    )
                                                    .float64_less_than_or_equal(
                                                        <ConstOrV<Float64, f64>>::from_v(input_f64),
                                                        <ConstOrV<Float64, f64>>::from_v(minus_two_52),
                                                    ),
                                                    BranchHint::False,
                                                ),
                                                state.p(),
                                            ) {
                                                goto!(self, done, input_f64, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .control_flow_helper_finish_if_block(state.p());
                                            }
                                            if rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .control_flow_helper_bind_else(state.p())
                                            {
                                                let temp1 = rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .float64_sub(
                                                    <ConstOrV<Float64, f64>>::new(-0.0),
                                                    ConstOrV::from_v(input_f64),
                                                );
                                                let temp2 = rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .float64_sub(
                                                    ConstOrV::from_v(
                                                        rt::base_after!(
                                                            self.asm(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceMachineLoweringReducer
                                                        )
                                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(temp1)),
                                                    ),
                                                    ConstOrV::from_v(two_52),
                                                );
                                                goto_if_not_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than(ConstOrV::from_v(temp1), ConstOrV::from_v(temp2)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(temp2)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::from_v(temp2), <ConstOrV<Float64, f64>>::new(1.0)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .control_flow_helper_finish_if_block(state.p());
                                            }
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .control_flow_helper_end_if(state.p());
                                        }
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_end_if(state.p());
                                }
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        return V::from_v_float64(result);
                    } else if matches!(kind, FloatUnaryOpKind::RoundDown) {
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

                        rt::object!(
                            done = Label::<LabelBase<false, Float64>>::construct(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_less_than(
                                            <ConstOrV<Float64, f64>>::new(0.0),
                                            <ConstOrV<Float64, f64>>::from_v(input_f64),
                                        ),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                )
                            {
                                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than_or_equal(<ConstOrV<Float64, f64>>::from_v(two_52), <ConstOrV<Float64, f64>>::from_v(input_f64)), BranchHint::False), done, input_f64, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                let temp1 = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineLoweringReducer
                                )
                                .float64_sub(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(input_f64)),
                                    ),
                                    ConstOrV::from_v(two_52),
                                );
                                goto_if_not_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than(ConstOrV::from_v(input_f64), ConstOrV::from_v(temp1)), BranchHint::None), done, temp1, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::from_v(temp1), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_bind_if(
                                        ConditionWithHint::new(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .float64_equal(
                                                <ConstOrV<Float64, f64>>::from_v(input_f64),
                                                <ConstOrV<Float64, f64>>::new(0.0),
                                            ),
                                            BranchHint::False,
                                        ),
                                        state.p(),
                                    ) {
                                        goto!(self, done, input_f64, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_bind_else(state.p())
                                    {
                                        {
                                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                            if rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .control_flow_helper_bind_if(
                                                ConditionWithHint::new(
                                                    rt::base_after!(
                                                        self.asm(),
                                                        AssemblerData,
                                                        AssemblerOpInterfaceMachineLoweringReducer
                                                    )
                                                    .float64_less_than_or_equal(
                                                        <ConstOrV<Float64, f64>>::from_v(input_f64),
                                                        <ConstOrV<Float64, f64>>::from_v(minus_two_52),
                                                    ),
                                                    BranchHint::False,
                                                ),
                                                state.p(),
                                            ) {
                                                goto!(self, done, input_f64, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .control_flow_helper_finish_if_block(state.p());
                                            }
                                            if rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .control_flow_helper_bind_else(state.p())
                                            {
                                                let temp1 = rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .float64_sub(
                                                    <ConstOrV<Float64, f64>>::new(-0.0),
                                                    ConstOrV::from_v(input_f64),
                                                );
                                                let temp2 = rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .float64_sub(
                                                    ConstOrV::from_v(
                                                        rt::base_after!(
                                                            self.asm(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceMachineLoweringReducer
                                                        )
                                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(temp1)),
                                                    ),
                                                    ConstOrV::from_v(two_52),
                                                );
                                                goto_if_not_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than(ConstOrV::from_v(temp2), ConstOrV::from_v(temp1)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(temp2)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-1.0), <ConstOrV<Float64, f64>>::from_v(temp2)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineLoweringReducer
                                                )
                                                .control_flow_helper_finish_if_block(state.p());
                                            }
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .control_flow_helper_end_if(state.p());
                                        }
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_end_if(state.p());
                                }
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        return V::from_v_float64(result);
                    } else if matches!(kind, FloatUnaryOpKind::RoundTiesEven) {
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

                        rt::object!(
                            done = Label::<LabelBase<false, Float64>>::construct(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        let value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .float64_round_down(ConstOrV::from_v(input_f64));
                        let temp1 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .float64_sub(ConstOrV::from_v(input_f64), ConstOrV::from_v(value));
                        goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than(ConstOrV::from_v(temp1), <ConstOrV<Float64, f64>>::new(0.5)), BranchHint::None), done, value, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than(<ConstOrV<Float64, f64>>::new(0.5), ConstOrV::from_v(temp1)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_add(<ConstOrV<Float64, f64>>::from_v(value), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        let temp2 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .float64_mod(ConstOrV::from_v(value), <ConstOrV<Float64, f64>>::new(2.0));
                        goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_equal(ConstOrV::from_v(temp2), <ConstOrV<Float64, f64>>::new(0.0)), BranchHint::None), done, value, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_add(<ConstOrV<Float64, f64>>::from_v(value), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        return V::from_v_float64(result);
                    } else if matches!(kind, FloatUnaryOpKind::RoundToZero) {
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

                        rt::object!(
                            done = Label::<LabelBase<false, Float64>>::construct(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_less_than(
                                            <ConstOrV<Float64, f64>>::new(0.0),
                                            <ConstOrV<Float64, f64>>::from_v(input_f64),
                                        ),
                                        BranchHint::None,
                                    ),
                                    state.p(),
                                )
                            {
                                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than_or_equal(<ConstOrV<Float64, f64>>::from_v(two_52), <ConstOrV<Float64, f64>>::from_v(input_f64)), BranchHint::False), done, input_f64, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                let temp1 = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineLoweringReducer
                                )
                                .float64_sub(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(input_f64)),
                                    ),
                                    ConstOrV::from_v(two_52),
                                );
                                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than(ConstOrV::from_v(input_f64), ConstOrV::from_v(temp1)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::from_v(temp1), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                goto!(self, done, temp1, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                {
                                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_equal(<ConstOrV<Float64, f64>>::from_v(input_f64), <ConstOrV<Float64, f64>>::new(0.0)), BranchHint::False), done, input_f64, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_less_than_or_equal(<ConstOrV<Float64, f64>>::from_v(input_f64), <ConstOrV<Float64, f64>>::from_v(minus_two_52)), BranchHint::False), done, input_f64, AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                    let temp1 = rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), ConstOrV::from_v(input_f64));
                                    let temp2 = rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .float64_sub(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(temp1)),
                                        ),
                                        ConstOrV::from_v(two_52),
                                    );
                                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_bind_if(
                                        ConditionWithHint::new(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineLoweringReducer
                                            )
                                            .float64_less_than(
                                                <ConstOrV<Float64, f64>>::from_v(temp1),
                                                <ConstOrV<Float64, f64>>::from_v(temp2),
                                            ),
                                            BranchHint::None,
                                        ),
                                        state.p(),
                                    ) {
                                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::from_v(temp2), <ConstOrV<Float64, f64>>::new(1.0)))), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_bind_else(state.p())
                                    {
                                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(temp2)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Float64, f64>);
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .control_flow_helper_end_if(state.p());
                                }
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        return V::from_v_float64(result);
                    }
                    unreachable!();
                }
                // DCHECK(FloatUnaryOp::is_supported(kind, rep));
                _ => {}
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineLoweringReducer>::reduce_float_unary_2::<
            V<Float>,
        >(self, input, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_checked_closure(
        &self,
        input: V<Object>,
        frame_state: V<EagerFrameState>,
        feedback_cell: Handle_2<FeedbackCell>,
    ) -> V<Object> {
        // Check that {input} is actually a JSFunction.
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_map_field(input, SharedFlag::new(false));
        let instance_type = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_instance_type_field(map);
        let is_function_type = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .uint32_less_than_or_equal(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_sub(
                        ConstOrV::from_v(instance_type),
                        <ConstOrV<Word32, u32>>::new(instance_types::FIRST_JS_FUNCTION_TYPE as u32),
                    ),
                ),
                <ConstOrV<Word32, u32>>::new(
                    (instance_types::LAST_JS_FUNCTION_TYPE as u32)
                        .wrapping_sub(instance_types::FIRST_JS_FUNCTION_TYPE as u32),
                ),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                is_function_type,
                frame_state,
                DeoptimizeReason::WrongCallTarget,
                Ptr::to(&mut FeedbackSource::new()),
            );
        // Check that the {input}s feedback vector cell matches the one
        // we recorded before.
        let cell = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<HeapObject>(input, Ptr::to(&mut AccessBuilder::for_js_function_feedback_cell()));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(
                    V::from_v_heap_object(cell),
                    V::from_v_feedback_cell(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .heap_constant(feedback_cell),
                    ),
                ),
                frame_state,
                DeoptimizeReason::WrongFeedbackCell,
                Ptr::to(&mut FeedbackSource::new()),
            );
        input
    }

    #[inline]
    pub unsafe fn reduce_check_equals_internalized_string(
        &self,
        expected: V<Object>,
        value: V<Object>,
        frame_state: V<EagerFrameState>,
    ) -> V<None_> {
        rt::object!(
            done = Label::<LabelBase_2<false>>::construct_stack_bottom(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Check if {expected} and {value} are the same, which is the likely case.
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .tagged_equal(V::<MaybeObject>::from_v_object(expected), V::<MaybeObject>::from_v_object(value)),
                BranchHint::True
            ),
            done,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        // Now {value} could still be a non-internalized String that matches
        // {expected}.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .object_is_smi_2(value),
                frame_state,
                DeoptimizeReason::WrongName,
                Ptr::to(&mut FeedbackSource::new()),
            );
        let value_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_map_field(value, SharedFlag::new(false));
        let value_instance_type =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .load_instance_type_field(value_map);
        let value_representation =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_bitwise_and(
                ConstOrV::from_v(value_instance_type),
                <ConstOrV<Word32, u32>>::new(STRING_REPRESENTATION_MASK),
            );
        // ThinString
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                <ConstOrV<Word32, u32>>::from_v(value_representation),
                                <ConstOrV<Word32, u32>>::new(kThinStringTag),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                // The {value} is a ThinString, let's check the actual value.
                let value_actual =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .load_field::<String>(value, Ptr::to(&mut AccessBuilder::for_thin_string_actual()));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(V::from_v_object(expected), V::from_v_string(value_actual)),
                        frame_state,
                        DeoptimizeReason::WrongName,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                // Check that the {value} is a non-internalized String, if it's anything
                // else it cannot match the recorded feedback {expected} anyways.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(value_instance_type),
                                        <ConstOrV<Word32, u32>>::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(STRING_TAG | kNotInternalizedTag),
                            ),
                        frame_state,
                        DeoptimizeReason::WrongName,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                // Try to find the {value} in the string table.
                let builder = SignatureBuilder::<MachineSignature, MachineType>::new(self.asm().graph_zone(), 1, 2);
                builder.add_return(MachineType::AnyTagged());
                builder.add_param(MachineType::Pointer());
                builder.add_param(MachineType::AnyTagged());
                let try_string_to_index_or_lookup_existing =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .external_constant(ExternalReference::try_string_to_index_or_lookup_existing());
                let isolate_ptr =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .external_constant(ExternalReference::isolate_address());
                let value_internalized = V::<String>::cast(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call(
                        V::from_op_index(try_string_to_index_or_lookup_existing),
                        initializer_list::of(&[isolate_ptr, value.base]),
                        TSCallDescriptor::create(
                            Linkage::get_simplified_c_descriptor(
                                self.asm().graph_zone(),
                                builder.get(),
                                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                                    CallDescriptorFlag::NoFlags,
                                ),
                                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                            ),
                            CanThrow::new(false),
                            LazyDeoptOnThrow::new(false),
                            self.asm().graph_zone(),
                            Ptr::null(),
                        ),
                        OpEffects::new().can_call_anything(),
                    ),
                );
                // Now see if the results match.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(V::from_v_object(expected), V::from_v_string(value_internalized)),
                        frame_state,
                        DeoptimizeReason::WrongName,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        goto_3!(self, done, AssemblerOpInterfaceMachineLoweringReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_label(done, SourceLocation::current_if_debug())
            .parts();
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_load_message(&self, addr: V<Word64>) -> V<Object> {
        V::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .load_off_heap(addr.base, MemoryRepresentation::uncompressed_tagged_pointer()),
        )
    }

    #[inline]
    pub unsafe fn reduce_store_message(&self, offset: V<Word64>, object: V<Object>) -> V<None_> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).store_field(
            offset,
            Ptr::to(&mut AccessBuilder::for_external_int_ptr()),
            V::from_v_word64_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .bitcast_tagged_to_word_ptr(object),
            ),
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_same_value(&self, left: V<Object>, right: V<Object>, mode: SameValueOpMode) -> V<Boolean> {
        match mode {
            SameValueOpMode::SameValue => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<SameValue, _, Boolean, { SameValue::FUNCTION }, { SameValue::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut SameValueArguments { left, right })),
            SameValueOpMode::SameValueNumbersOnly => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<SameValueNumbersOnly, _, Boolean, { SameValueNumbersOnly::FUNCTION }, { SameValueNumbersOnly::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut SameValueNumbersOnlyArguments { left, right })),
        }
    }

    #[inline]
    pub unsafe fn reduce_float64_same_value(&self, left: V<Float64>, right: V<Float64>) -> V<Word32> {
        rt::object!(
            done = Label::<LabelBase<false, Word32>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // TODO(dmercadier): Optimize if one of the sides is a constant.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(
                                <ConstOrV<Float64, f64>>::from_v(left),
                                <ConstOrV<Float64, f64>>::from_v(right),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                // Even if the values are float64-equal, we still need to distinguish
                // zero and minus zero.
                let left_hi = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_extract_high_word32(ConstOrV::from_v(left));
                let right_hi = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .float64_extract_high_word32(ConstOrV::from_v(right));
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(left_hi), <ConstOrV<Word32, u32>>::from_v(right_hi)), AssemblerOpInterfaceMachineLoweringReducer, ConstOrV<Word32, u32>);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                // Return true iff both {lhs} and {rhs} are NaN.
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(ConstOrV::from_v(left), ConstOrV::from_v(left)),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .float64_equal(ConstOrV::from_v(right), ConstOrV::from_v(right)),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceMachineLoweringReducer
                );
                goto_4!(self, done, 1, AssemblerOpInterfaceMachineLoweringReducer);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_runtime_abort(&self, reason: AbortReason) -> V<None_> {
        if !FlagValues::TRAP_ON_ABORT.to_value() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_runtime::<RuntimeAbort, _, Object, { RuntimeAbort::FUNCTION as i32 }, { RuntimeAbort::CAN_TRIGGER_LAZY_DEOPT }, ()>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).no_context_constant(), Ptr::to(&mut AbortArguments { message_or_message_id: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).smi_constant(Smi::from_enum_abort_reason(reason)) }));
        }
        // runtime_abort exits the function and should thus be a block terminator,
        // but we currently don't allow Simplified operations to be block
        // terminators. We thus manually add an Unreachable after it.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).unreachable();
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_ensure_writable_fast_elements(&self, object: V<Object>, elements: V<Object>) -> V<Object> {
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Load the current map of {elements}.
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_map_field(elements, SharedFlag::new(false));
        // Check if {elements} is not a copy-on-write FixedArray.
        // Nothing to do if the {elements} are not copy-on-write.
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(
                    V::<MaybeObject>::from_v_map(map),
                    V::<MaybeObject>::from_v_map(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .heap_constant::<Map, Handle_2<Map>>(self.factory.fixed_array_map())
                    )
                ),
                BranchHint::True
            ),
            done,
            elements,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        // We need to take a copy of the {elements} and set them up for {object}.
        let copy = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<CopyFastSmiOrObjectElements, _, Object, { CopyFastSmiOrObjectElements::FUNCTION }, { CopyFastSmiOrObjectElements::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut CopyFastSmiOrObjectElementsArguments { object }));
        goto!(self, done, copy, AssemblerOpInterfaceMachineLoweringReducer);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_maybe_grow_fast_elements(
        &self,
        object: V<Object>,
        elements: V<Object>,
        index: V<Word32>,
        elements_length: V<Word32>,
        frame_state: V<EagerFrameState>,
        mode: GrowFastElementsMode,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Object> {
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Check if we need to grow the {elements} backing store.
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .uint32_less_than(
                        <ConstOrV<Word32, u32>>::from_v(index),
                        <ConstOrV<Word32, u32>>::from_v(elements_length)
                    ),
                BranchHint::True
            ),
            done,
            elements,
            AssemblerOpInterfaceMachineLoweringReducer
        );
        // We need to grow the {elements} for {object}.
        let new_elements: V<Object> = match mode {
            GrowFastElementsMode::DoubleElements => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<GrowFastElements<{ builtin::GrowFastDoubleElements }>, _, Object, { GrowFastElements::<{ builtin::GrowFastDoubleElements }>::FUNCTION_GROW_FAST_DOUBLE_ELEMENTS }, { GROW_FAST_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut GrowFastElementsArguments::<{ builtin::GrowFastDoubleElements }> { object, size: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tag_smi(ConstOrV::from_v(index)) })),
            GrowFastElementsMode::SmiOrObjectElements => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin::<GrowFastElements<{ builtin::GrowFastSmiOrObjectElements }>, _, Object, { GrowFastElements::<{ builtin::GrowFastSmiOrObjectElements }>::FUNCTION_GROW_FAST_SMI_OR_OBJECT_ELEMENTS }, { GROW_FAST_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut GrowFastElementsArguments::<{ builtin::GrowFastSmiOrObjectElements }> { object, size: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tag_smi(ConstOrV::from_v(index)) })),
        };
        // Ensure that we were able to grow the {elements}.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .object_is_smi_2(new_elements),
                frame_state,
                DeoptimizeReason::CouldNotGrowElements,
                feedback,
            );
        goto!(self, done, new_elements, AssemblerOpInterfaceMachineLoweringReducer);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind(
        &self,
        object: V<HeapObject>,
        transition: Ptr<ElementsTransition>,
    ) -> V<None_> {
        let source_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .heap_constant(transition.source().object());
        let target_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .heap_constant(transition.target().object());
        // Load the current map of {object}.
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_map_field(V::from_v_heap_object(object), SharedFlag::new(false));
        // Check if {map} is the same as {source_map}.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(V::<MaybeObject>::from_v_map(map), V::<MaybeObject>::from_v_map(source_map)),
                        BranchHint::False,
                    ),
                    state.p(),
                )
            {
                match transition.mode() {
                    ElementsTransitionMode::FastTransition => {
                        // In-place migration of {object}, just store the {target_map}.
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .store_field(
                                object,
                                Ptr::to(&mut AccessBuilder::for_map(
                                    WriteBarrierKind::MapWriteBarrier,
                                    SharedFlag::new(false),
                                )),
                                V::from_v_map(target_map),
                            );
                    }
                    ElementsTransitionMode::SlowTransition => {
                        // Instance migration, call out to the runtime for {object}.
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_runtime::<RuntimeTransitionElementsKind, _, Object, { RuntimeTransitionElementsKind::FUNCTION as i32 }, { RuntimeTransitionElementsKind::CAN_TRIGGER_LAZY_DEOPT }, ()>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).no_context_constant(), Ptr::to(&mut TransitionElementsKindArguments { object, target_map }));
                    }
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_or_check_map(
        &self,
        object: V<HeapObject>,
        map: V<Map>,
        frame_state: V<EagerFrameState>,
        transition: Ptr<ElementsTransitionWithMultipleSources>,
    ) -> V<None_> {
        rt::object!(
            done = Label::<LabelBase_2<false>>::construct_stack_bottom(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let target = transition.target();
        let target_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .heap_constant(target.object());
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(V::<MaybeObject>::from_v_map(map), V::<MaybeObject>::from_v_map(target_map)),
                        BranchHint::True,
                    ),
                    state.p(),
                )
            {
                goto_3!(self, done, AssemblerOpInterfaceMachineLoweringReducer);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        let transition_sources = transition.sources();
        let begin = transition_sources.begin();
        let end = transition_sources.end();
        while begin.ne(end) {
            {
                let transition_source = begin.deref();
                let is_simple =
                    is_simple_map_change_transition(transition_source.elements_kind(), target.elements_kind());
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_bind_if(
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                                .tagged_equal(
                                    V::<MaybeObject>::from_v_map(map),
                                    V::<MaybeObject>::from_v_map(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineLoweringReducer
                                        )
                                        .heap_constant::<Map, Handle_2<Map>>(transition_source.object()),
                                    ),
                                ),
                            BranchHint::None,
                        ),
                        state.p(),
                    )
                {
                    if is_simple {
                        // In-place migration of {object}, just store the {target_map}.
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .store_field(
                                object,
                                Ptr::to(&mut AccessBuilder::for_map(
                                    WriteBarrierKind::MapWriteBarrier,
                                    SharedFlag::new(false),
                                )),
                                V::from_v_map(target_map),
                            );
                    } else {
                        // Instance migration, call out to the runtime for {object}.
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_runtime::<RuntimeTransitionElementsKind, _, Object, { RuntimeTransitionElementsKind::FUNCTION as i32 }, { RuntimeTransitionElementsKind::CAN_TRIGGER_LAZY_DEOPT }, ()>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).no_context_constant(), Ptr::to(&mut TransitionElementsKindArguments { object, target_map }));
                    }
                    goto_3!(self, done, AssemblerOpInterfaceMachineLoweringReducer);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_end_if(state.p());
            }
            begin.inc();
        }
        // Successful transitions jumped to `done`. If we didn't jump, we know the
        // map is not the target map.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .deoptimize_deoptimize_reason(frame_state, DeoptimizeReason::WrongMap, transition.feedback());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .control_flow_helper_bind_label(done, SourceLocation::current_if_debug())
            .parts();
        // Inserting a AssumeMap so that subsequent optimizations know the map of
        // this object.
        let maps = ZoneCompactSet::<MapRef>::with_handles(initializer_list::of(&[target]), self.asm().graph_zone());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).assume_map(object, maps);
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry(
        &self,
        data_structure: V<Object>,
        key: OpIndex,
        kind: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        match kind {
            FindOrderedHashEntryOpKind::FindOrderedHashMapEntry => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin_context::<FindOrderedHashEntry<{ builtin::FindOrderedHashMapEntry }>, _, Smi, { FindOrderedHashEntry::<{ builtin::FindOrderedHashMapEntry }>::FUNCTION_FIND_ORDERED_HASH_MAP_ENTRY }, { CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).no_context_constant(), Ptr::to(&mut FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashMapEntry }> { table: data_structure, key: V::<Object>::from_op_index(key) })).base,
            FindOrderedHashEntryOpKind::FindOrderedHashMapEntryForInt32Key => {
                // Compute the integer hash code.
                let mut hash = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_uint32_to_uint_ptr(self.compute_unseeded_hash::<AssemblerMachineLoweringReducer, List1>(V::from_op_index(key)));
                let number_of_buckets = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_int_ptr(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_field::<Smi>(data_structure, Ptr::to(&mut AccessBuilder::for_ordered_hash_map_or_set_number_of_buckets())))));
                hash = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_bitwise_and(ConstOrV::from_v(hash), ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_sub(ConstOrV::from_v(number_of_buckets), ConstOrV::<Word64, usize, optional_2<usize>>::new(1))));
                let first_entry = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_int_ptr(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_optional_op_index(data_structure.base, OptionalOpIndex::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_shift_left(ConstOrV::from_v(hash), <ConstOrV<Word32, u32>>::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::<Word64, usize, optional_2<usize>>::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset() as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::tagged_signed(), 0, 0)))));
                rt::object!(done = Label::<LabelBase<false, Word64>>::construct(self.p(), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                rt::object!(loop_ = LoopLabelWord64::construct_word64_assembler(self.p(), SourceLocation::current_if_debug()));
                goto_2!(self, loop_, first_entry, AssemblerOpInterfaceMachineLoweringReducer, List1);
                let (run_loop_4354, entry) = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind_loop::<_, _, _, TupleBoolV<V<Word64>>>(loop_, SourceLocation::current_if_debug()).parts();
                if run_loop_4354 {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_goto_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_equal(ConstOrV::from_v(entry), ConstOrV::<Word64, usize, optional_2<usize>>::new(NOT_FOUND as usize)), BranchHint::None), done, Ptr::to(&mut TupleWord64::new(entry)));
                    let candidate = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_mul(ConstOrV::from_v(entry), ConstOrV::<Word64, usize, optional_2<usize>>::new(OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE as usize))), ConstOrV::from_v(number_of_buckets));
                    let candidate_key = V::<Object>::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_optional_op_index(data_structure.base, OptionalOpIndex::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_shift_left(ConstOrV::from_v(candidate), <ConstOrV<Word32, u32>>::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::<Word64, usize, optional_2<usize>>::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset() as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), 0, 0));
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).object_is_smi_2(candidate_key), BranchHint::True), state.p()) {
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_goto_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word32_equal(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::cast(candidate_key))), ConstOrV::from_op_index(key)), BranchHint::None), done, Ptr::to(&mut TupleWord64::new(candidate)));
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind_else(state.p()) {
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::<MaybeObject>::from_v_object(candidate_key), V::<MaybeObject>::from_v_hash_table_hole(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant::<HashTableHole, Handle_2<HashTableHole>>(self.factory.hash_table_hole_value()))), BranchHint::None), state.p()) {
                                    // Deleted entry, continue to the next one.
                                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_finish_if_block(state.p());
                                }
                                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind_else(state.p()) {
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).tagged_equal(V::<MaybeObject>::from_v_map(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_map_field(candidate_key, SharedFlag::new(false))), V::<MaybeObject>::from_v_map(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant::<Map, Handle_2<Map>>(self.factory.heap_number_map()))), BranchHint::None), state.p()) {
                                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_goto_if(ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).float64_equal(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_heap_number_value(V::cast(candidate_key))), ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_float64(ConstOrV::from_op_index(key)))), BranchHint::None), done, Ptr::to(&mut TupleWord64::new(candidate)));
                                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_finish_if_block(state.p());
                                        }
                                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_end_if(state.p());
                                    }
                                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_finish_if_block(state.p());
                                }
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_end_if(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_end_if(state.p());
                    }
                    let next_entry = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_int_ptr(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(V::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_optional_op_index(data_structure.base, OptionalOpIndex::from_op_index(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_add(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).word_ptr_shift_left(ConstOrV::from_v(candidate), <ConstOrV<Word32, u32>>::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::<Word64, usize, optional_2<usize>>::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset().wrapping_add(OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET * TAGGED_SIZE) as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::tagged_signed(), 0, 0)))));
                    goto_2!(self, loop_, next_entry, AssemblerOpInterfaceMachineLoweringReducer, List1);
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_end_loop(loop_);
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).control_flow_helper_bind(done, SourceLocation::current_if_debug()).parts().1;
                result.base
            }
            FindOrderedHashEntryOpKind::FindOrderedHashSetEntry => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin_context::<FindOrderedHashEntry<{ builtin::FindOrderedHashSetEntry }>, _, Smi, { FindOrderedHashEntry::<{ builtin::FindOrderedHashSetEntry }>::FUNCTION_FIND_ORDERED_HASH_SET_ENTRY }, { CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).no_context_constant(), Ptr::to(&mut FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashSetEntry }> { table: data_structure, key: V::<Object>::from_op_index(key) })).base,
        }
    }

    #[inline]
    pub unsafe fn reduce_weak_collection_get(&self, receiver: V<JSWeakCollection>, key: V<Object>) -> V<Object> {
        let table = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .load_field::<EphemeronHashTable>(
            V::<Object>::from_v_js_weak_collection(receiver),
            Ptr::to(&mut AccessBuilder::for_js_weak_collection_table()),
        );
        let index = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).call_builtin_context::<WeakMapLookupHashIndex, _, Smi, { WeakMapLookupHashIndex::FUNCTION }, { WeakMapLookupHashIndex::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).no_context_constant(), Ptr::to(&mut WeakMapLookupHashIndexArguments { table, key }));
        rt::object!(ScopedVar<Object, AssemblerMachineLoweringReducer>, result = ScopedVar::<Object, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, V<Object>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(self.p(), V::<Object>::from_v_undefined(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).heap_constant(self.factory.undefined_value()))));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                            .tagged_equal(
                                V::<MaybeObject>::from_v_smi(index),
                                V::<MaybeObject>::from_v_smi(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineLoweringReducer
                                    )
                                    .smi_constant(Smi::from_int(-1)),
                                ),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<V<Object>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_fixed_array_element_word64(V::<FixedArray>::from_v_ephemeron_hash_table(table), rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).change_int32_to_int_ptr(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).untag_smi_smi(index)))));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        result.to_v::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>()
    }

    #[inline]
    pub unsafe fn reduce_get_continuation_preserved_embedder_data(&self) -> V<Object> {
        V::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).load_off_heap(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .isolate_field(IsolateFieldId::ContinuationPreservedEmbedderData),
                MemoryRepresentation::uncompressed_tagged_pointer(),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_set_continuation_preserved_embedder_data(&self, data: V<Object>) -> V<None_> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer).store_off_heap(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .isolate_field(IsolateFieldId::ContinuationPreservedEmbedderData),
            data.base,
            MemoryRepresentation::uncompressed_tagged_pointer(),
            0,
        );
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_prepare_for_loop(
        &self,
        frame_state: V<EagerFrameState>,
        feedback: FeedbackSource,
    ) -> V<None_> {
        // This has no effect other than holding onto a FrameState for optimizations
        // earlier in the pipeline.
        V::invalid()
    }

    /// Pass {bitfield} = {digit} = OpIndex::invalid() to construct the canonical
    /// 0n BigInt.
    #[inline]
    pub unsafe fn allocate_bigint(&self, bitfield: V<Word32>, digit: V<Word64>) -> V<BigInt> {
        if self.asm().generating_unreachable_operations() {
            return V::invalid();
        }
        // DCHECK(Is64());
        // DCHECK_EQ(bitfield.valid(), digit.valid());
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .heap_constant(self.factory.bigint_map());
        let mut bigint = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .allocate::<FreshlyAllocatedBigInt>(
            ConstOrV::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                    .int_ptr_constant(BigInt::size_for(if digit.valid() { 1i32 } else { 0i32 } as u32) as isize),
            ),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .initialize_field_field_access(
                bigint.p(),
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                V::from_v_map(map),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .initialize_field_field_access(
                bigint.p(),
                Ptr::to(&mut AccessBuilder::for_bigint_bitfield()),
                V::from_v_word32_word_with_bits(if bitfield.valid() {
                    bitfield
                } else {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .word32_constant(ZERO_BITFIELD)
                }),
            );
        if digit.valid() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .initialize_field_field_access(
                    bigint.p(),
                    Ptr::to(&mut AccessBuilder::for_bigint_least_significant_digit64()),
                    V::from_v_word64_word_with_bits(digit),
                );
        }
        V::cast(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .finish_initialization(bigint.p()),
        )
    }

    /// TODO(nicohartmann@): Might use the CallBuiltinDescriptors here.
    #[inline]
    pub unsafe fn call_builtin_for_bigint_op(&self, builtin: Builtin, arguments: initializer_list<OpIndex>) -> OpIndex {
        // DCHECK_IMPLIES(builtin == Builtin::kBigIntUnaryMinus, arguments.size() == 1);
        // DCHECK_IMPLIES(builtin != Builtin::kBigIntUnaryMinus, arguments.size() == 2);
        rt::object!(SmallVector<OpIndex, 4>, args = <SmallVector<OpIndex, 4>>::construct_with_init::<{ INLINE_SIZE_4 }>(arguments, rt::zeroed!(allocator<OpIndex>)));
        args.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                .no_context_constant()
                .base,
        );
        let callable = Builtins::CallableFor(self.isolate, builtin);
        let descriptor = Linkage::get_stub_call_descriptor(
            self.asm().graph_zone(),
            Ptr::to(&mut callable.descriptor()),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            bitor(OperatorProperty::Foldable, OperatorProperty::NoThrow),
            StubCallMode::CallCodeObject,
        );
        let ts_descriptor = TSCallDescriptor::create(
            descriptor,
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            self.asm().graph_zone(),
            Ptr::null(),
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
            .call_lazy_frame_state::<AnyOrNone>(
                V::<CallTarget>::from_v_code(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineLoweringReducer)
                        .heap_constant(callable.code()),
                ),
                OptionalV::from_v(V::<LazyFrameState>::invalid()),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 4>>(args).to_vector(),
                ts_descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base
    }
}
